#![no_std]

use aidoku::{
    BaseUrlProvider, Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, Manga,
    MangaPageResult, MangaStatus, Page, PageContent, Result, Source,
    alloc::{String, Vec, string::ToString},
    imports::{defaults::defaults_get, net::Request},
    prelude::*,
};
use core::cell::RefCell;
use serde_json::Value;

const DEFAULT_URL: &str = "https://soraraw.com";

struct SoraRaw { cached_url: RefCell<Option<String>> }

fn value<'a>(data: &'a Value, key: &str) -> &'a Value { &data[key] }
fn string(data: &Value, key: &str) -> String { data[key].as_str().unwrap_or_default().into() }
fn page_data(url: &str) -> Result<Value> {
    let response = Request::get(url)?.send()?;
    if response.get_header("cf-mitigated").as_deref() == Some("challenge") {
        return Err(error!("SoraRaw 仍在等待 Cloudflare 验证"));
    }
    let status = response.status_code();
    if !(200..300).contains(&status) {
        return Err(error!("SoraRaw 请求失败（HTTP {}）", status));
    }
    let html = response.get_html()?;
    // Next.js stores JSON in a script data node, outside the visible page text.
    let json = html.select_first("script#__NEXT_DATA__")
        .and_then(|element| element.data())
        .filter(|json| !json.trim().is_empty())
        .ok_or_else(|| error!("SoraRaw 页面缺少 __NEXT_DATA__"))?;
    let data: Value = serde_json::from_str(&json)?;
    if data["props"]["pageProps"]["data"].is_null() {
        return Err(error!("SoraRaw 页面缺少作品数据"));
    }
    Ok(data)
}
fn url_join(base: &str, path: &str) -> String { format!("{}{}", base.trim_end_matches('/'), path) }

impl Source for SoraRaw {
    fn new() -> Self { Self { cached_url: RefCell::new(None) } }

    fn get_search_manga_list(&self, query: Option<String>, page: i32, _filters: Vec<aidoku::FilterValue>) -> Result<MangaPageResult> {
        // Only the initial list is embedded in the Next.js search page.
        if page > 1 {
            return Ok(MangaPageResult { entries: Vec::new(), has_next_page: false });
        }
        let base = self.get_base_url()?;
        let query = query.unwrap_or_default();
        let url = format!("{base}/search?q={}", aidoku::helpers::uri::encode_uri_component(&query));
        let data = page_data(&url)?;
        let entries = value(&data["props"]["pageProps"], "data").as_array().cloned().unwrap_or_default().into_iter().map(|item| {
            let slug = string(&item, "slug");
            Manga { key: slug.clone(), title: string(&item, "name"), cover: item["image"].as_str().map(|image| format!("https://i.mangaraw.lat/{image}")), url: Some(url_join(&base, &format!("/manga/{slug}"))), ..Default::default() }
        }).collect::<Vec<_>>();
        Ok(MangaPageResult { entries, has_next_page: false })
    }

    fn get_manga_update(&self, mut manga: Manga, needs_details: bool, needs_chapters: bool) -> Result<Manga> {
        let base = self.get_base_url()?;
        let data = page_data(&url_join(&base, &format!("/manga/{}", manga.key)))?;
        let series = &data["props"]["pageProps"]["data"]["manga"];
        if needs_details {
            manga.title = string(series, "name");
            manga.cover = Some(format!("https://i.mangaraw.lat/{}", string(series, "image")));
            manga.description = series["content"].as_str().and_then(|raw| serde_json::from_str::<Value>(raw).ok()).map(|content| {
                content["blocks"].as_array().map(|blocks| blocks.iter().map(|block| block["data"]["text"].as_str().unwrap_or("").to_string()).collect::<Vec<_>>().join("\n")).unwrap_or_default()
            });
            manga.tags = series["genres"].as_array().map(|genres| genres.iter().filter_map(|genre| genre["name"].as_str().map(ToString::to_string)).collect());
            manga.status = if series["type"].as_str() == Some("complete") { MangaStatus::Completed } else { MangaStatus::Ongoing };
            manga.content_rating = if series["is_adult"].as_str() == Some("yes") { ContentRating::NSFW } else { ContentRating::Safe };
            manga.url = Some(url_join(&base, &format!("/manga/{}", manga.key)));
        }
        if needs_chapters {
            manga.chapters = series["chapters"].as_array().map(|chapters| chapters.iter().map(|chapter| {
                let path = string(chapter, "path");
                let number = path.rsplit("-ch-").next().unwrap_or("");
                Chapter { key: format!("{}|{}", manga.key, number), title: chapter["title"].as_str().map(ToString::to_string), chapter_number: chapter["order"].as_f64().map(|n| n as f32), date_uploaded: None, url: Some(url_join(&base, &format!("/manga/{}/ch-{number}", manga.key))), ..Default::default() }
            }).collect());
        }
        Ok(manga)
    }

    fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
        let base = self.get_base_url()?;
        let (slug, number) = chapter.key.split_once('|').unwrap_or((&chapter.key, ""));
        let data = page_data(&url_join(&base, &format!("/manga/{slug}/ch-{number}")))?;
        let chapter_data = &data["props"]["pageProps"]["data"]["chapter"];
        let image_url = chapter_data["durl"].as_str().or_else(|| chapter_data["image_url"].as_str());
        let node = defaults_get::<String>("imageNode").unwrap_or_else(|| "B".into());
        let key = if node.eq_ignore_ascii_case("T") { "_d" } else { "_b" };
        let _node_base = data["props"]["pageProps"]["data"][key].as_str();
        let mut pages = Vec::new();
        if let Some(url) = image_url { pages.push(Page { content: PageContent::url(url), ..Default::default() }); }
        Ok(pages)
    }
}

impl BaseUrlProvider for SoraRaw {
    fn get_base_url(&self) -> Result<String> {
        if let Some(url) = defaults_get::<String>("baseUrl").filter(|url| !url.is_empty()) { return Ok(url.trim_end_matches('/').into()); }
        if let Some(url) = self.cached_url.borrow().as_ref() { return Ok(url.clone()); }
        *self.cached_url.borrow_mut() = Some(DEFAULT_URL.into());
        Ok(DEFAULT_URL.into())
    }
}

impl DeepLinkHandler for SoraRaw {
    fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
        let base = self.get_base_url()?;
        let Some(path) = url.strip_prefix(&base) else { return Ok(None); };
        let Some(rest) = path.strip_prefix("/manga/") else { return Ok(None); };
        if let Some((slug, chapter)) = rest.split_once("/ch-") {
            Ok(Some(DeepLinkResult::Chapter { manga_key: slug.into(), key: chapter.into() }))
        } else { Ok(Some(DeepLinkResult::Manga { key: rest.into() })) }
    }
}

register_source!(SoraRaw, BaseUrlProvider, DeepLinkHandler);
