#[cfg(target_arch = "wasm32")]
use irsyads_website::{
    domain::{find_page, home_copy},
    http::{request_target, RequestTarget},
    routes::{canonical_institutional_path, home_permalink, institutional_permalink, locale_for_path, registered_paths},
};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub enum AssetDecision {
    Page,
    MissingPage,
    Asset,
    MissingAsset,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn plan_website_request(pathname: &str) -> AssetDecision {
    match request_target(pathname) {
        RequestTarget::Page => AssetDecision::Page,
        RequestTarget::MissingPage => AssetDecision::MissingPage,
        RequestTarget::Asset => AssetDecision::Asset,
        RequestTarget::MissingAsset => AssetDecision::MissingAsset,
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn website_document_paths() -> String {
    registered_paths().collect::<Vec<_>>().join("\n")
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn website_document_metadata(pathname: &str) -> js_sys::Array {
    let Some(locale) = locale_for_path(pathname) else {
        return js_sys::Array::new();
    };
    let (title, description, path) = if let Some(canonical) = canonical_institutional_path(pathname) {
        let Some(page) = find_page(canonical) else {
            return js_sys::Array::new();
        };
        (page.title(locale), page.summary(locale), institutional_permalink(canonical, locale))
    } else {
        let copy = home_copy(locale);
        (copy.title, copy.lead, home_permalink(locale).to_owned())
    };
    let title = format!("{title} · IRSYADS");
    let canonical = format!("https://irsyads.com{path}");
    let direction = if locale.is_rtl() { "rtl" } else { "ltr" };
    [locale.tag(), direction, &title, description, &canonical]
        .into_iter()
        .map(JsValue::from_str)
        .collect()
}

fn main() {}
