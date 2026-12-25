#![no_std]

mod helper;
mod home;
mod parser;
mod settings;

use aidoku::{
    BaseUrlProvider, Chapter, FilterValue, ImageRequestProvider, Listing, ListingProvider, Manga,
    MangaPageResult, Page, PageContext, Result, Source,
    alloc::{String, Vec},
    imports::net::Request,
    prelude::*,
};
use helper::{API_FIELDS, query};
use serde_json::json;

const SORT_ORDERS: [&str; 3] = ["DATE_UPDATED", "VIEWS", "FAVORITE_COUNT"];

struct KomiicSource;

impl Source for KomiicSource {
    fn new() -> Self {
        Self
    }

    fn get_search_manga_list(
        &self,
        keyword: Option<String>,
        page: i32,
        filters: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        if let Some(keyword) = keyword.filter(|keyword| !keyword.is_empty()) {
            let data = query(
                "searchComicAndAuthorQuery",
                &format!(
                    "query searchComicAndAuthorQuery($keyword: String!) {{ searchComicsAndAuthors(keyword: $keyword) {{ comics {{ {API_FIELDS} }} }} }}"
                ),
                json!({ "keyword": keyword }),
            )?;
            return parser::manga_list(&data["searchComicsAndAuthors"]["comics"], false);
        }

        let mut category = None;
        let mut status = String::new();
        let mut order = SORT_ORDERS[0];
        for filter in filters {
            match filter {
                FilterValue::Select { id, value } if id == "category" && !value.is_empty() => {
                    category = Some(value);
                }
                FilterValue::Select { id, value } if id == "status" => status = value,
                FilterValue::Sort { id, index, .. } if id == "sort" => {
                    order = SORT_ORDERS.get(index as usize).copied().unwrap_or(order);
                }
                _ => {}
            }
        }
        let data = query(
            "comicByCategories",
            &format!(
                "query comicByCategories($categoryId: [ID!]!, $pagination: Pagination!) {{ comicByCategories(categoryId: $categoryId, pagination: $pagination) {{ {API_FIELDS} }} }}"
            ),
            json!({
                "categoryId": category.into_iter().collect::<Vec<_>>(),
                "pagination": helper::pagination(page, order, &status, false)
            }),
        )?;
        parser::manga_list(&data["comicByCategories"], true)
    }

    fn get_manga_update(
        &self,
        mut manga: Manga,
        needs_details: bool,
        needs_chapters: bool,
    ) -> Result<Manga> {
        if needs_details {
            let data = query(
                "comicById",
                &format!(
                    "query comicById($comicId: ID!) {{ comicById(comicId: $comicId) {{ {API_FIELDS} }} }}"
                ),
                json!({ "comicId": manga.key }),
            )?;
            manga.copy_from(parser::manga(&data["comicById"])?);
        }
        if needs_chapters {
            let data = query(
                "chapterByComicId",
                "query chapterByComicId($comicId: ID!) { chaptersByComicId(comicId: $comicId) { id serial type dateUpdated dateCreated } }",
                json!({ "comicId": manga.key }),
            )?;
            manga.chapters = Some(parser::chapters(&manga.key, &data["chaptersByComicId"])?);
        }
        Ok(manga)
    }

    fn get_page_list(&self, manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
        let data = query(
            "imagesByChapterId",
            "query imagesByChapterId($chapterId: ID!) { imagesByChapterId(chapterId: $chapterId) { kid } }",
            json!({ "chapterId": chapter.key }),
        )?;
        parser::pages(&manga.key, &chapter.key, &data["imagesByChapterId"])
    }
}

impl ListingProvider for KomiicSource {
    fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
        let (name, order, fields) = match listing.id.as_str() {
            "recent_update" => ("recentUpdate", "DATE_UPDATED", "id title status imageUrl"),
            "month_views" => ("hotComics", "MONTH_VIEWS", API_FIELDS),
            "all_views" => ("hotComics", "VIEWS", API_FIELDS),
            _ => return self.get_search_manga_list(None, page, Vec::new()),
        };
        let pagination = helper::pagination(page, order, "", true);
        let data = query(
            name,
            &format!(
                "query {name}($pagination: Pagination!) {{ {name}(pagination: $pagination) {{ {fields} }} }}"
            ),
            json!({ "pagination": pagination }),
        )?;
        parser::manga_list(&data[name], true)
    }
}

impl ImageRequestProvider for KomiicSource {
    fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
        let url = helper::image_url(&url);
        let mut request = Request::get(&url)?;
        request.set_header("Referer", &helper::image_referer(&url));
        if helper::site_path(&url).is_some_and(|path| path.starts_with("/api/image/")) {
            settings::authorize(&mut request);
        }
        Ok(request)
    }
}

impl BaseUrlProvider for KomiicSource {
    fn get_base_url(&self) -> Result<String> {
        Ok(String::from(helper::base_url()))
    }
}

register_source!(
    KomiicSource,
    BaseUrlProvider,
    Home,
    ListingProvider,
    ImageRequestProvider,
    BasicLoginHandler,
    NotificationHandler
);
