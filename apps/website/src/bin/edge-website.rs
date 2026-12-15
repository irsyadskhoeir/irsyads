#[cfg(target_arch = "wasm32")]
use irsyads_website::{
    http::{request_target, RequestTarget},
    routes::registered_paths,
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

fn main() {}
