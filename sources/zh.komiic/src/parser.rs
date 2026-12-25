use aidoku::{
    Chapter, ContentRating, Manga, MangaPageResult, MangaStatus, Page, PageContent, Result, Viewer,
    alloc::{String, Vec},
    imports::std::parse_date,
    prelude::*,
};
use serde_json::Value;

use crate::helper;

fn names(value: &Value) -> Option<Vec<String>> {
    Some(
        value
            .as_array()?
            .iter()
            .filter_map(|item| item["name"].as_str().map(String::from))
            .collect(),
    )
}

pub fn manga(value: &Value) -> Result<Manga> {
    let id = value["id"]
        .as_str()
        .ok_or_else(|| error!("Komiic missing comic ID"))?;
    let title = value["title"]
        .as_str()
        .ok_or_else(|| error!("Komiic missing comic title"))?;
    let status = match value["status"].as_str() {
        Some("ONGOING") => MangaStatus::Ongoing,
        Some("END") => MangaStatus::Completed,
        _ => MangaStatus::Unknown,
    };
    Ok(Manga {
        key: String::from(id),
        title: String::from(title),
        cover: value["imageUrl"].as_str().map(helper::image_url),
        url: Some(helper::manga_url(id)),
        authors: names(&value["authors"]),
        tags: names(&value["categories"]),
        status,
        content_rating: ContentRating::Safe,
        viewer: Viewer::RightToLeft,
        ..Default::default()
    })
}

pub fn manga_list(value: &Value, paginated: bool) -> Result<MangaPageResult> {
    let entries = value
        .as_array()
        .ok_or_else(|| error!("Komiic missing comics"))?;
    Ok(MangaPageResult {
        has_next_page: paginated && entries.len() == helper::PAGE_SIZE,
        entries: entries.iter().map(manga).collect::<Result<_>>()?,
    })
}

pub fn chapters(manga_id: &str, value: &Value) -> Result<Vec<Chapter>> {
    let entries = value
        .as_array()
        .ok_or_else(|| error!("Komiic missing chapters"))?;
    let mut volumes = Vec::new();
    let mut chapters = Vec::new();
    for entry in entries {
        let id = entry["id"]
            .as_str()
            .ok_or_else(|| error!("Komiic missing chapter ID"))?;
        let serial = entry["serial"].as_str().unwrap_or_default();
        let kind = entry["type"].as_str().unwrap_or_default();
        let number = serial.parse::<f32>().unwrap_or(0.0);
        let is_book = kind == "book";
        let chapter = Chapter {
            key: String::from(id),
            title: Some(String::from(serial)),
            chapter_number: (!is_book).then_some(number),
            volume_number: is_book.then_some(number),
            date_uploaded: ["dateUpdated", "dateCreated"]
                .into_iter()
                .find_map(|field| {
                    let date = entry[field].as_str()?;
                    parse_date(date, "yyyy-MM-dd'T'HH:mm:ssXXXXX")
                        .or_else(|| parse_date(date, "yyyy-MM-dd'T'HH:mm:ss.SSSXXXXX"))
                }),
            scanlators: Some(aidoku::alloc::vec![String::from(kind)]),
            url: Some(helper::chapter_url(manga_id, id)),
            ..Default::default()
        };
        if is_book {
            volumes.push(chapter);
        } else {
            chapters.push(chapter);
        }
    }
    volumes.extend(chapters);
    volumes.reverse();
    Ok(volumes)
}

pub fn pages(manga_id: &str, chapter_id: &str, value: &Value) -> Result<Vec<Page>> {
    let entries = value
        .as_array()
        .ok_or_else(|| error!("Komiic missing images"))?;
    entries
        .iter()
        .map(|entry| {
            let kid = entry["kid"]
                .as_str()
                .ok_or_else(|| error!("Komiic missing image ID"))?;
            Ok(Page {
                content: PageContent::url(helper::page_url(manga_id, chapter_id, kid)),
                ..Default::default()
            })
        })
        .collect()
}
