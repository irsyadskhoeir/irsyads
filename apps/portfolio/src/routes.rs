//! Portfolio router mapping all 28 personal About & CV routes + Verify Offline routes.

use crate::cv::CvFormat;
use crate::portfolio::{HomeLocale, PageKind, PortfolioPage, sync_document_head};
#[cfg(not(feature = "staging"))]
use crate::verify_offline::{VerifyOfflineDetail, VerifyOfflineIndex};
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_location;
use leptos_router::path;

// Both Leptos and the staging Worker use this list of public documents.
macro_rules! portfolio_routes {
    ($consumer:ident $($extra:tt)*) => {
        $consumer! { ($($extra)*);
            "/" => En, About;
            "/id" => Id, About;
            "/ar" => Ar, About;
            "/zh" => Zh, About;
            "/about" => En, About;
            "/id/about" => Id, About;
            "/ar/about" => Ar, About;
            "/zh/about" => Zh, About;
            "/cv" => En, Cv(CvFormat::Academic);
            "/id/cv" => Id, Cv(CvFormat::Academic);
            "/ar/cv" => Ar, Cv(CvFormat::Academic);
            "/zh/cv" => Zh, Cv(CvFormat::Academic);
            "/cv/resume" => En, Cv(CvFormat::Resume);
            "/cv/formal" => En, Cv(CvFormat::Formal);
            "/cv/profesional" => En, Cv(CvFormat::Professional);
            "/cv/minimalis" => En, Cv(CvFormat::Minimalist);
            "/id/cv/resume" => Id, Cv(CvFormat::Resume);
            "/id/cv/formal" => Id, Cv(CvFormat::Formal);
            "/id/cv/profesional" => Id, Cv(CvFormat::Professional);
            "/id/cv/minimalis" => Id, Cv(CvFormat::Minimalist);
            "/ar/cv/resume" => Ar, Cv(CvFormat::Resume);
            "/ar/cv/formal" => Ar, Cv(CvFormat::Formal);
            "/ar/cv/profesional" => Ar, Cv(CvFormat::Professional);
            "/ar/cv/minimalis" => Ar, Cv(CvFormat::Minimalist);
            "/zh/cv/resume" => Zh, Cv(CvFormat::Resume);
            "/zh/cv/formal" => Zh, Cv(CvFormat::Formal);
            "/zh/cv/profesional" => Zh, Cv(CvFormat::Professional);
            "/zh/cv/minimalis" => Zh, Cv(CvFormat::Minimalist);
        }
    };
}

macro_rules! declare_paths {
    ((); $($path:literal => $locale:ident, $kind:ident $(($variant:path))?;)*) => {
        pub const PUBLIC_DOCUMENT_PATHS: &[&str] = &[$($path,)*];
    };
}

portfolio_routes!(declare_paths);

macro_rules! document_routes {
    ((); $($path:literal => $locale:ident, $kind:ident $(($format:path))?;)*) => {
        fn document_route(pathname: &str) -> Option<(HomeLocale, PageKind)> {
            let path = pathname.trim_end_matches('/');
            match if path.is_empty() { "/" } else { path } {
                $($path => Some((HomeLocale::$locale, PageKind::$kind $(($format))?)),)*
                _ => None,
            }
        }
    };
}

portfolio_routes!(document_routes);

/// Applies the index policy from the same metadata used by the portfolio page.
pub fn indexable_document_path(pathname: &str) -> bool {
    match document_route(pathname) {
        Some((_, PageKind::About)) => true,
        Some((locale, PageKind::Cv(format))) => crate::cv::page(locale, format).is_some_and(|page| !page.noindex),
        None => false,
    }
}

/// Provides the language, direction, title, description and canonical URL for a document.
pub fn document_metadata(pathname: &str) -> Option<[&'static str; 5]> {
    let (locale, kind) = document_route(pathname)?;
    let (title, description, canonical) = match kind {
        PageKind::About => {
            let content = crate::about::content(locale);
            let canonical = locale.select([
                "https://portfolio.irsyads.com/",
                "https://portfolio.irsyads.com/id",
                "https://portfolio.irsyads.com/ar",
                "https://portfolio.irsyads.com/zh",
            ]);
            (content.title, content.description, canonical)
        }
        PageKind::Cv(format) => {
            let page = crate::cv::page(locale, format)?;
            (page.title, page.description, page.canonical)
        }
    };
    Some([locale.code(), locale.direction(), title, description, canonical])
}

macro_rules! render_routes {
    (($dark:ident $($local:tt)*); $($path:tt => $locale:ident, $kind:ident $(($variant:path))?;)*) => {
        view! {
            <Routes fallback=|| view! { <NotFound /> }>
                $(<Route path=path!($path) view=move || view! {
                    <PortfolioPage locale=HomeLocale::$locale dark=$dark kind=PageKind::$kind$(($variant))? />
                } />)*
                $($local)*
            </Routes>
        }
    };
}

#[component]
fn NotFound() -> impl IntoView {
    let location = use_location();
    let locale = Memo::new(move |_| location.pathname.with(|path| fallback_locale(path)));
    let text = move || {
        locale.get().select([
            ("Page not found", "This page may have moved. You can return to the portfolio or open the academic CV.", "Back to portfolio", "Academic CV"),
            ("Halaman tidak ditemukan", "Halaman ini mungkin sudah berpindah. Anda bisa kembali ke portofolio atau membuka CV Akademik.", "Kembali ke portofolio", "CV Akademik"),
            ("الصفحة غير موجودة", "ربما نُقلت هذه الصفحة. يمكنك العودة إلى الملف الشخصي أو فتح السيرة الذاتية الأكاديمية.", "العودة إلى الملف الشخصي", "السيرة الذاتية الأكاديمية"),
            ("找不到此页面", "此页面可能已迁移。您可以返回个人主页，或查看学术简历。", "返回个人主页", "学术简历"),
        ])
    };
    Effect::new(move |_| sync_document_head(text().0, "/about/design.css"));
    #[cfg(not(feature = "staging"))]
    let verify = || view! { <a rel="external" href="/verify/offline">"Verify Offline"</a> };
    #[cfg(feature = "staging")]
    let verify = || ();
    view! {
        <main id="main-content" class="portfolio-not-found" data-status="404" aria-labelledby="portfolio-404-title">
            <div>
                <p class="portfolio-error-code" dir="ltr">"404"</p>
                <h1 id="portfolio-404-title">{move || text().0}</h1>
                <p class="portfolio-error-message">{move || text().1}</p>
                <div class="portfolio-error-actions">
                    <a rel="external" href=move || locale.get().select(["/", "/id", "/ar", "/zh"])>{move || text().2}</a>
                    <a rel="external" href=move || locale.get().select(["/cv", "/id/cv", "/ar/cv", "/zh/cv"])>{move || text().3}</a>
                    {verify}
                </div>
            </div>
            <img src="/mascots/irsyads-wizard-owl.webp" alt="" width="720" height="658" />
        </main>
    }
}

fn fallback_locale(path: &str) -> HomeLocale {
    match path.split('/').nth(1) {
        Some("id") => HomeLocale::Id,
        Some("ar") => HomeLocale::Ar,
        Some("zh") => HomeLocale::Zh,
        _ => HomeLocale::En,
    }
}

#[component]
fn PortfolioShell() -> impl IntoView {
    let location = use_location();
    let locale = Memo::new(move |_| {
        location.pathname.with(|path| HomeLocale::for_path(path).unwrap_or_else(|| fallback_locale(path)))
    });
    let dark = RwSignal::new(false);

    // Persist theme in localStorage (matching pilot `irsyads-home-theme`).
    #[cfg(target_arch = "wasm32")]
    Effect::new(move |previous: Option<()>| {
        if let Ok(Some(storage)) = window().local_storage() {
            if previous.is_none()
                && storage
                    .get_item("irsyads-home-theme")
                    .ok()
                    .flatten()
                    .as_deref()
                    == Some("dark")
            {
                dark.set(true);
            }
            let _ = storage.set_item("irsyads-home-theme", if dark.get() { "dark" } else { "light" });
        }
    });

    // Apply lang, dir (RTL for Arabic), white canvas, and theme on <html>.
    Effect::new(move |_| {
        if let Some(root) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
        {
            let loc = locale.get();
            let _ = root.set_attribute("lang", loc.code());
            let _ = root.set_attribute("dir", loc.direction());
            let _ = root.set_attribute("data-white-canvas", "");
            let _ = root.set_attribute("data-visual-accent", "blue");
            let _ = root.set_attribute("data-theme", if dark.get() { "dark" } else { "light" });
        }
    });

    #[cfg(not(feature = "staging"))]
    {
        portfolio_routes!(render_routes dark
            <Route path=path!("/verify/offline") view=VerifyOfflineIndex />
            <Route path=path!("/verify/offline/:code") view=VerifyOfflineDetail />
        )
    }
    #[cfg(feature = "staging")]
    {
        portfolio_routes!(render_routes dark)
    }
}

/// Root Leptos application for `portfolio.irsyads.com`.
#[component]
#[must_use]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <PortfolioShell />
        </Router>
    }
}
