use aidoku::{
    Home, HomeComponent, HomeComponentValue, HomeLayout, Link, Listing, ListingProvider, Manga,
    Result,
    alloc::{String, Vec},
};

use crate::KomiicSource;

impl KomiicSource {
    fn listing(id: &str, name: &str) -> Listing {
        Listing {
            id: String::from(id),
            name: String::from(name),
            ..Default::default()
        }
    }

    fn links(entries: Vec<Manga>) -> Vec<Link> {
        entries.into_iter().map(Link::from).collect()
    }

    fn push_big_scroller(components: &mut Vec<HomeComponent>, title: &str, entries: Vec<Manga>) {
        if entries.is_empty() {
            return;
        }
        components.push(HomeComponent {
            title: Some(String::from(title)),
            subtitle: None,
            value: HomeComponentValue::BigScroller {
                entries,
                auto_scroll_interval: Some(8.0),
            },
        });
    }

    fn push_manga_list(
        components: &mut Vec<HomeComponent>,
        title: &str,
        entries: Vec<Manga>,
        listing: Listing,
    ) {
        if entries.is_empty() {
            return;
        }
        components.push(HomeComponent {
            title: Some(String::from(title)),
            subtitle: None,
            value: HomeComponentValue::MangaList {
                ranking: true,
                page_size: Some(5),
                entries: Self::links(entries),
                listing: Some(listing),
            },
        });
    }

    fn push_scroller(
        components: &mut Vec<HomeComponent>,
        title: String,
        entries: Vec<Manga>,
        listing: Listing,
    ) {
        if entries.is_empty() {
            return;
        }
        components.push(HomeComponent {
            title: Some(title),
            subtitle: None,
            value: HomeComponentValue::Scroller {
                entries: Self::links(entries),
                listing: Some(listing),
            },
        });
    }
}

impl Home for KomiicSource {
    fn get_home(&self) -> Result<HomeLayout> {
        let mut components = Vec::new();

        let month_views = self.get_manga_list(Self::listing("month_views", "本月最热"), 1)?;
        Self::push_big_scroller(&mut components, "本月最热", month_views.entries);

        let views = self.get_manga_list(Self::listing("all_views", "总排行"), 1)?;
        Self::push_manga_list(
            &mut components,
            "总排行",
            views.entries,
            Self::listing("all_views", "总排行"),
        );

        let recent_update = self.get_manga_list(Self::listing("recent_update", "最近更新"), 1)?;
        Self::push_scroller(
            &mut components,
            String::from("最近更新"),
            recent_update.entries,
            Self::listing("recent_update", "最近更新"),
        );

        Ok(HomeLayout { components })
    }
}
