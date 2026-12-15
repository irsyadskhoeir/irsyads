//! Personal About/Profile pages (EN/ID/AR RTL/ZH) ported from pilot 3002.

pub(crate) use crate::portfolio::HomeLocale;

mod copy;

#[cfg(target_arch = "wasm32")]
pub(crate) mod browser;

pub(crate) struct AboutContent {
    pub title: &'static str,
    #[allow(dead_code)]
    pub description: &'static str,
    pub html: &'static str,
}

pub(crate) fn content(locale: HomeLocale) -> AboutContent {
    AboutContent {
        title: locale.select(copy::TITLE),
        description: locale.select(copy::DESCRIPTION),
        html: locale.select([
            portfolio_content!("about/en.html"),
            portfolio_content!("about/id.html"),
            portfolio_content!("about/ar.html"),
            portfolio_content!("about/zh.html"),
        ]),
    }
}
