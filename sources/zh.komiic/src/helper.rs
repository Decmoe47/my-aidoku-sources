use aidoku::{
    Result,
    alloc::{String, format},
    imports::{defaults::defaults_get, net::Request},
    prelude::*,
};
use serde_json::{Value, json};

use crate::settings;

const CC: &str = "https://komiic.cc";
const COM: &str = "https://komiic.com";
pub const PAGE_SIZE: usize = 20;
pub const API_FIELDS: &str = "id title status imageUrl authors { name } categories { name }";

pub fn base_url() -> &'static str {
    match defaults_get::<String>("domain").as_deref() {
        Some("komiic.com") => COM,
        _ => CC,
    }
}

pub fn manga_url(id: &str) -> String {
    format!("{}/comic/{id}", base_url())
}

pub fn chapter_url(manga_id: &str, chapter_id: &str) -> String {
    format!(
        "{}/comic/{manga_id}/chapter/{chapter_id}/images/all",
        base_url()
    )
}

pub fn page_url(manga_id: &str, chapter_id: &str, page_id: &str) -> String {
    format!(
        "{}/api/image/{page_id}?mangaId={manga_id}&chapterId={chapter_id}",
        base_url()
    )
}

pub fn site_path(url: &str) -> Option<&str> {
    url.strip_prefix(CC)
        .or_else(|| url.strip_prefix(COM))
        .filter(|path| path.starts_with('/'))
}

pub fn image_url(url: &str) -> String {
    if let Some(path) = site_path(url) {
        return format!("{}{path}", base_url());
    }

    // Komiic's web client switches its first-party CDN hosts along with the site.
    for subdomain in ["img", "public", "download"] {
        for suffix in ["cc", "com"] {
            let prefix = format!("https://{subdomain}.komiic.{suffix}/");
            if let Some(path) = url.strip_prefix(&prefix) {
                let domain = base_url().trim_start_matches("https://");
                return format!("https://{subdomain}.{domain}/{path}");
            }
        }
    }
    String::from(url)
}

pub fn image_referer(url: &str) -> String {
    let ids = site_path(url)
        .filter(|path| path.starts_with("/api/image/"))
        .and_then(|path| path.split_once('?'))
        .and_then(|(_, query)| query.strip_prefix("mangaId="))
        .and_then(|query| query.split_once("&chapterId="));
    match ids {
        Some((manga_id, chapter_id)) => chapter_url(manga_id, chapter_id),
        None => format!("{}/", base_url()),
    }
}

pub fn post_json(path: &str, payload: Value, authenticated: bool) -> Result<Value> {
    let base = base_url();
    let mut request = Request::post(format!("{base}{path}"))?;
    request.set_header("Accept", "application/json");
    request.set_header("Content-Type", "application/json");
    request.set_header("Origin", base);
    request.set_header("Referer", format!("{base}/").as_str());
    if authenticated {
        settings::authorize(&mut request);
    }
    let response = request
        .body(serde_json::to_string(&payload)?.as_bytes())
        .send()?;
    let status = response.status_code();
    if path == "/api/login" && matches!(status, 400 | 401 | 403) {
        return Ok(Value::Null);
    }
    if status != 200 {
        bail!("Komiic HTTP {status}");
    }
    Ok(response.get_json_owned()?)
}

pub fn query(name: &str, document: &str, variables: Value) -> Result<Value> {
    let mut response = post_json(
        "/api/query",
        json!({ "operationName": name, "query": document, "variables": variables }),
        true,
    )?;
    if let Some(message) = response["errors"][0]["message"].as_str() {
        bail!("Komiic: {message}");
    }
    Ok(response["data"].take())
}

pub fn pagination(page: i32, order: &str, status: &str, ascending: bool) -> Value {
    json!({
        "asc": ascending,
        "limit": PAGE_SIZE,
        "offset": (page.max(1) - 1) * PAGE_SIZE as i32,
        "orderBy": order,
        "status": status
    })
}
