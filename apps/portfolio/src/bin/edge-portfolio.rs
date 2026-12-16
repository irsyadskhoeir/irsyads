#[cfg(all(feature = "staging", target_arch = "wasm32"))]
mod stage {
    use irsyads_portfolio::routes::{PUBLIC_DOCUMENT_PATHS, document_metadata, indexable_document_path};
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub enum AssetDecision {
        Page,
        Print,
        MissingPage,
        Asset,
        MissingAsset,
    }

    #[wasm_bindgen]
    pub fn portfolio_print_asset(pathname: &str) -> Option<String> {
        let (prefix, edition) = pathname.trim_end_matches('/').split_once("/cv/cetak/")?;
        let language = match prefix {
            "" => "en",
            "/id" => "id",
            "/ar" => "ar",
            "/zh" => "zh",
            _ => return None,
        };
        let format = match edition {
            "tanpa-qr" => "tanpa-qr",
            "minimalis" | "dengan-qr" => "dengan-qr",
            _ => return None,
        };
        Some(format!("/print/{language}-{format}.html"))
    }

    #[wasm_bindgen]
    pub fn plan_portfolio_request(pathname: &str) -> AssetDecision {
        let path = pathname.trim_end_matches('/');
        let lower = pathname.to_ascii_lowercase();
        if !pathname.starts_with('/')
            || pathname.contains(['\\', '\0'])
            || pathname.split('/').any(|segment| segment.starts_with('.'))
            || ["%2e", "%2f", "%5c", "%00"].iter().any(|part| lower.contains(part))
            || path == "/index.html"
            || matches!(path.split('/').nth(1), Some("print" | "sertifikat" | "src" | "target"))
        {
            return AssetDecision::MissingAsset;
        }
        if path.is_empty() || PUBLIC_DOCUMENT_PATHS.contains(&path) {
            return AssetDecision::Page;
        }
        if portfolio_print_asset(path).is_some() {
            return AssetDecision::Print;
        }
        if path.rsplit('/').next().is_some_and(|name| name.contains('.')) {
            return AssetDecision::Asset;
        }
        AssetDecision::MissingPage
    }

    #[wasm_bindgen]
    pub fn portfolio_document_paths() -> String {
        PUBLIC_DOCUMENT_PATHS.join("\n")
    }

    #[wasm_bindgen]
    pub fn indexable_portfolio_document(pathname: &str) -> bool {
        indexable_document_path(pathname)
    }

    #[wasm_bindgen]
    pub fn portfolio_document_metadata(pathname: &str) -> js_sys::Array {
        document_metadata(pathname).into_iter().flatten().map(JsValue::from_str).collect()
    }
}

fn main() {}
