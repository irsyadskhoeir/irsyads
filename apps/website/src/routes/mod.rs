//! Client-side router mapping canonical `irsyads.com` institutional routes,
//! bilingual EN/ID permalinks, and verified legacy institutional aliases.
//!
//! Registered language permalinks:
//! - Home (4 languages): `/`, `/id`, `/ar` (RTL), `/zh`
//! - 12 Canonical Institutional Routes (bilingual EN/ID):
//!   `/about`, `/vision`, `/governance`, `/leadership`, `/programmes`,
//!   `/services`, `/partnerships`, `/news`, `/careers`, `/contact`,
//!   `/privacy`, `/terms` (and their `/id/*` equivalents)
//! - Contact and privacy also use `/ar/*` and `/zh/*`, including the `privasi` alias.
//! - Verified legacy institutional aliases (EN/ID):
//!   - `/layanan`, `/id/layanan` (Astro `apps/site`) -> `/services`
//!   - `/privasi`, `/id/privasi` (Astro `apps/site`) -> `/privacy`
//!   - `/syarat`, `/id/syarat` (Astro `apps/site`) -> `/terms`
//!   - `/ecosystem`, `/id/ecosystem` (Pilot `institution.rs`) -> `/services`
//!   - `/insights`, `/id/insights` (Pilot `institution.rs`) -> `/news`
//!
//! Personal About routes (`/ar/about`, `/zh/about`) and routes belonging to
//! other apps (`/cv`, `/library`, `/quran`, `/hadis`, `/verify`, etc.) are
//! intentionally NOT claimed here.

use crate::presentation::{Footer, Header, HomeView, InstitutionalPageView};
use irsyads_core::Locale;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_location;
use leptos_router::path;

// Each route is declared once for the client router and the HTTP classifiers.
macro_rules! website_routes {
    ($consumer:ident $(, $argument:ident)*) => {
        $consumer! {
            $($argument),*;
            home {
                "/" => EnGb;
                "/id" => Id;
                "/ar" => Ar;
                "/zh" => Zh;
            }
            pages {
                "/about" => EnGb, "/about";
                "/id/about" => Id, "/about";
                "/vision" => EnGb, "/vision";
                "/id/vision" => Id, "/vision";
                "/governance" => EnGb, "/governance";
                "/id/governance" => Id, "/governance";
                "/leadership" => EnGb, "/leadership";
                "/id/leadership" => Id, "/leadership";
                "/programmes" => EnGb, "/programmes";
                "/id/programmes" => Id, "/programmes";
                "/services" => EnGb, "/services";
                "/id/services" => Id, "/services";
                "/partnerships" => EnGb, "/partnerships";
                "/id/partnerships" => Id, "/partnerships";
                "/news" => EnGb, "/news";
                "/id/news" => Id, "/news";
                "/careers" => EnGb, "/careers";
                "/id/careers" => Id, "/careers";
                "/contact" => EnGb, "/contact";
                "/id/contact" => Id, "/contact";
                "/ar/contact" => Ar, "/contact";
                "/zh/contact" => Zh, "/contact";
                "/privacy" => EnGb, "/privacy";
                "/id/privacy" => Id, "/privacy";
                "/ar/privacy" => Ar, "/privacy";
                "/zh/privacy" => Zh, "/privacy";
                "/terms" => EnGb, "/terms";
                "/id/terms" => Id, "/terms";
                "/layanan" => EnGb, "/services";
                "/id/layanan" => Id, "/services";
                "/ecosystem" => EnGb, "/services";
                "/id/ecosystem" => Id, "/services";
                "/insights" => EnGb, "/news";
                "/id/insights" => Id, "/news";
                "/privasi" => EnGb, "/privacy";
                "/id/privasi" => Id, "/privacy";
                "/ar/privasi" => Ar, "/privacy";
                "/zh/privasi" => Zh, "/privacy";
                "/syarat" => EnGb, "/terms";
                "/id/syarat" => Id, "/terms";
            }
        }
    };
}

#[derive(Clone, Copy)]
struct RegisteredRoute {
    path: &'static str,
    locale: Locale,
    page: Option<&'static str>,
}

macro_rules! declare_routes {
    (;
        home { $($home:literal => $home_locale:ident;)* }
        pages { $($path:literal => $locale:ident, $page:literal;)* }
    ) => {
        const ROUTES: &[RegisteredRoute] = &[
            $(RegisteredRoute { path: $home, locale: Locale::$home_locale, page: None },)*
            $(RegisteredRoute { path: $path, locale: Locale::$locale, page: Some($page) },)*
        ];
    };
}

website_routes!(declare_routes);

fn registered_route(pathname: &str) -> Option<RegisteredRoute> {
    let path = normalise_path(pathname);
    ROUTES.iter().copied().find(|route| route.path == path)
}

/// Enumerates the exact public document URLs shared by Leptos and both servers.
pub fn registered_paths() -> impl Iterator<Item = &'static str> {
    ROUTES.iter().map(|route| route.path)
}

/// Normalises trailing slashes so `/id/` matches `/id`.
#[must_use]
pub fn normalise_path(pathname: &str) -> &str {
    let trimmed = pathname.trim_end_matches('/');
    if trimmed.is_empty() {
        "/"
    } else {
        trimmed
    }
}

/// Resolves an institutional pathname, including its legacy aliases.
#[must_use]
pub fn canonical_institutional_path(pathname: &str) -> Option<&'static str> {
    registered_route(pathname).and_then(|route| route.page)
}

/// Returns the language of a registered pathname.
#[must_use]
pub fn locale_for_path(pathname: &str) -> Option<Locale> {
    registered_route(pathname).map(|route| route.locale)
}

fn document_locale(pathname: &str) -> Locale {
    locale_for_path(pathname).unwrap_or_else(|| match pathname.split('/').nth(1) {
        Some("id") => Locale::Id,
        Some("ar") => Locale::Ar,
        Some("zh") => Locale::Zh,
        _ => Locale::EnGb,
    })
}

/// Returns the canonical home permalink for a locale.
#[must_use]
pub const fn home_permalink(locale: Locale) -> &'static str {
    match locale {
        Locale::EnGb => "/",
        Locale::Id => "/id",
        Locale::Ar => "/ar",
        Locale::Zh => "/zh",
    }
}

/// Returns the institutional permalink for a canonical path and locale.
/// Arabic and Mandarin use the English permalink where no translation is available.
#[must_use]
pub fn institutional_permalink(canonical_path: &str, locale: Locale) -> String {
    match locale {
        Locale::Id => format!("/id{canonical_path}"),
        Locale::Ar | Locale::Zh => {
            let localized = format!("{}{canonical_path}", home_permalink(locale));
            if canonical_institutional_path(&localized) == Some(canonical_path) {
                localized
            } else {
                canonical_path.to_owned()
            }
        }
        _ => canonical_path.to_owned(),
    }
}

/// Returns the institutional About permalink for a locale (only EN `/about` and ID `/id/about`).
#[must_use]
pub const fn about_permalink(locale: Locale) -> &'static str {
    match locale {
        Locale::Id => "/id/about",
        _ => "/about",
    }
}

/// Returns whether the pathname resolves to a language-specific homepage.
#[must_use]
pub fn is_home_path(pathname: &str) -> bool {
    registered_route(pathname).is_some_and(|route| route.page.is_none())
}

/// Returns whether the pathname is a registered website document.
#[must_use]
pub fn is_registered_route(pathname: &str) -> bool {
    registered_route(pathname).is_some()
}

macro_rules! render_routes {
    ($locale_signal:ident, $dark_mode:ident;
        home { $($home:tt => $home_locale:ident;)* }
        pages { $($path:tt => $page_locale:ident, $page:literal;)* }
    ) => {
        view! {
            <Routes fallback=move || view! { <InstitutionalPageView path="/404" locale=$locale_signal /> }>
                $(<Route path=path!($home) view=move || view! { <HomeView locale=$locale_signal dark_mode=$dark_mode /> } />)*
                $(<Route path=path!($path) view=move || view! { <InstitutionalPageView path=$page locale=$locale_signal /> } />)*
            </Routes>
        }
    };
}

/// Inner router shell so `use_location` tracks direct loads, reloads, and client navigation.
#[component]
fn AppShell() -> impl IntoView {
    let location = use_location();
    let initial_locale = document_locale(&location.pathname.get_untracked());
    let (locale, set_locale) = signal(initial_locale);
    let (dark_mode, set_dark_mode) = signal(false);

    // Sync locale whenever the URL pathname changes (including direct load / reload / back).
    Effect::new(move |_| {
        let next_locale = document_locale(&location.pathname.get());
        if locale.get_untracked() != next_locale {
            set_locale.set(next_locale);
        }
    });

    // Apply document theme, lang, and RTL/LTR direction.
    Effect::new(move |_| {
        if let Some(window) = web_sys::window() {
            if let Some(document) = window.document() {
                if let Some(root) = document.document_element() {
                    let loc = locale.get();
                    let theme = if dark_mode.get() { "dark" } else { "light" };
                    let dir = if loc.is_rtl() { "rtl" } else { "ltr" };
                    let _ = root.set_attribute("data-theme", theme);
                    let _ = root.set_attribute("lang", loc.tag());
                    let _ = root.set_attribute("dir", dir);
                }
            }
        }
    });

    view! {
        <Header
            locale=locale
            set_locale=set_locale
            dark_mode=dark_mode
            set_dark_mode=set_dark_mode
        />
        <main id="main-content">
            {website_routes!(render_routes, locale, dark_mode)}
        </main>
        <Footer locale=locale />
    }
}

/// Root Leptos application for `irsyads.com`.
#[component]
#[must_use]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <AppShell />
        </Router>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_home_and_institutional_permalinks() {
        assert_eq!(locale_for_path("/"), Some(Locale::EnGb));
        assert_eq!(locale_for_path("/id"), Some(Locale::Id));
        assert_eq!(locale_for_path("/id/"), Some(Locale::Id));
        assert_eq!(locale_for_path("/ar"), Some(Locale::Ar));
        assert_eq!(locale_for_path("/zh"), Some(Locale::Zh));

        for slug in [
            "/about",
            "/vision",
            "/governance",
            "/leadership",
            "/programmes",
            "/services",
            "/partnerships",
            "/news",
            "/careers",
            "/contact",
            "/privacy",
            "/terms",
        ] {
            assert_eq!(canonical_institutional_path(slug), Some(slug));
            assert_eq!(locale_for_path(slug), Some(Locale::EnGb));
            let id_slug = format!("/id{slug}");
            assert_eq!(canonical_institutional_path(&id_slug), Some(slug));
            assert_eq!(locale_for_path(&id_slug), Some(Locale::Id));
            assert_eq!(institutional_permalink(slug, Locale::Id), id_slug);
            assert_eq!(institutional_permalink(slug, Locale::EnGb), slug);
        }

        // Legacy institutional aliases resolve cleanly to canonical routes
        assert_eq!(canonical_institutional_path("/layanan"), Some("/services"));
        assert_eq!(canonical_institutional_path("/id/layanan"), Some("/services"));
        assert_eq!(locale_for_path("/id/layanan"), Some(Locale::Id));
        assert_eq!(canonical_institutional_path("/ecosystem"), Some("/services"));
        assert_eq!(canonical_institutional_path("/id/ecosystem"), Some("/services"));
        assert_eq!(canonical_institutional_path("/insights"), Some("/news"));
        assert_eq!(canonical_institutional_path("/id/insights"), Some("/news"));
        assert_eq!(canonical_institutional_path("/privasi"), Some("/privacy"));
        assert_eq!(canonical_institutional_path("/id/privasi"), Some("/privacy"));
        assert_eq!(canonical_institutional_path("/syarat"), Some("/terms"));
        assert_eq!(canonical_institutional_path("/id/syarat"), Some("/terms"));

        // Personal About and other-app routes are NOT claimed by institutional router
        for unclaimed in [
            "/ar/about",
            "/zh/about",
            "/ar/terms",
            "/zh/services",
            "/cv",
            "/id/cv",
            "/library",
            "/quran",
            "/hadis",
            "/verify/offline",
        ] {
            assert_eq!(canonical_institutional_path(unclaimed), None);
            assert_eq!(locale_for_path(unclaimed), None);
        }

        assert!(is_home_path("/id"));
        assert!(is_home_path("/ar"));
        assert!(!is_home_path("/id/about"));

        for (locale, prefix) in [(Locale::Ar, "/ar"), (Locale::Zh, "/zh")] {
            for (slug, canonical) in [
                ("/contact", "/contact"),
                ("/privacy", "/privacy"),
                ("/privasi", "/privacy"),
            ] {
                let path = format!("{prefix}{slug}/");
                assert_eq!(canonical_institutional_path(&path), Some(canonical));
                assert_eq!(locale_for_path(&path), Some(locale));
                assert_eq!(institutional_permalink(canonical, locale), format!("{prefix}{canonical}"));
            }
            assert_eq!(institutional_permalink("/about", locale), "/about");
        }
        assert_eq!(document_locale("/ar/missing"), Locale::Ar);
        assert_eq!(document_locale("/zh/missing"), Locale::Zh);
        assert_eq!(document_locale("/id/missing"), Locale::Id);
        assert_eq!(document_locale("/identity/missing"), Locale::EnGb);

        // Active URLs and their trailing-slash variants.
        let active_urls = [
            "/", "/id", "/ar", "/zh",
            "/about", "/id/about",
            "/vision", "/id/vision",
            "/governance", "/id/governance",
            "/leadership", "/id/leadership",
            "/programmes", "/id/programmes",
            "/services", "/id/services",
            "/partnerships", "/id/partnerships",
            "/news", "/id/news",
            "/careers", "/id/careers",
            "/contact", "/id/contact",
            "/ar/contact", "/zh/contact",
            "/privacy", "/id/privacy",
            "/ar/privacy", "/zh/privacy",
            "/terms", "/id/terms",
            "/layanan", "/id/layanan",
            "/ecosystem", "/id/ecosystem",
            "/insights", "/id/insights",
            "/privasi", "/id/privasi",
            "/ar/privasi", "/zh/privasi",
            "/syarat", "/id/syarat",
        ];
        let registered = registered_paths().collect::<std::collections::BTreeSet<_>>();
        assert_eq!(ROUTES.len(), active_urls.len());
        assert_eq!(registered, active_urls.into_iter().collect());
        for url in active_urls {
            assert!(is_registered_route(url), "expected active route: {url}");
            let with_slash = if url == "/" { "/".to_owned() } else { format!("{url}/") };
            assert!(is_registered_route(&with_slash), "expected trailing slash active: {with_slash}");
        }
        for unregistered in [
            "/ar/about",
            "/zh/about",
            "/id/tidak-ada",
            "/cv",
            "/library",
            "/does-not-exist",
        ] {
            assert!(!is_registered_route(unregistered), "expected 404 route: {unregistered}");
        }
    }
}
