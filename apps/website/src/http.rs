//! Request targets shared by the loopback server and the Cloudflare Worker.

use crate::routes::{is_registered_route, normalise_path};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequestTarget {
    Page,
    MissingPage,
    Asset,
    MissingAsset,
}

#[must_use]
pub fn request_target(pathname: &str) -> RequestTarget {
    let path = normalise_path(pathname);
    if !is_safe_path(pathname)
        || path == "/index.html"
        || matches!(path.split('/').nth(1), Some("src" | "dist" | "target"))
    {
        return RequestTarget::MissingAsset;
    }
    if is_registered_route(path) {
        return RequestTarget::Page;
    }
    if path.starts_with("/mascots/") || path.rsplit('/').next().is_some_and(|name| name.contains('.')) {
        return RequestTarget::Asset;
    }
    RequestTarget::MissingPage
}

#[must_use]
pub fn is_safe_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    path.starts_with('/')
        && !path.contains(['\\', '\0'])
        && !["..", "%2e", "%2f", "%5c", "%00"].iter().any(|part| lower.contains(part))
        && !path.split('/').any(|segment| segment.starts_with('.'))
}
