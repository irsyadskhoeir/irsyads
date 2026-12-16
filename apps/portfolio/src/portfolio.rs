//! Single active portfolio renderer (`PortfolioPage`) ported from pilot `3002` (`home.rs`).
//!
//! Serves both Personal About/Profile (EN/ID/AR RTL/ZH) and all 5 CV formats across 4 languages
//! with faithful markup, stylesheets, theme persistence, RTL support, and browser interactions.

use crate::cv::CvFormat;
use leptos::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

/// Supported portfolio locales (EN, ID, AR RTL, ZH).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HomeLocale {
    En,
    Id,
    Ar,
    Zh,
}

impl HomeLocale {
    /// Resolves portfolio locale from a URL pathname.
    #[must_use]
    pub fn for_path(path: &str) -> Option<Self> {
        let path = path.trim_end_matches('/');
        let path = match path.split_once("/cv") {
            Some((prefix, suffix)) if suffix.is_empty() || suffix.starts_with('/') => prefix,
            _ => path,
        };
        match path {
            "" | "/about" => Some(Self::En),
            "/id" | "/id/about" => Some(Self::Id),
            "/ar" | "/ar/about" => Some(Self::Ar),
            "/zh" | "/zh/about" => Some(Self::Zh),
            _ => None,
        }
    }

    #[must_use]
    pub const fn code(self) -> &'static str {
        self.select(["en", "id", "ar", "zh"])
    }

    #[must_use]
    pub const fn direction(self) -> &'static str {
        if matches!(self, Self::Ar) {
            "rtl"
        } else {
            "ltr"
        }
    }

    #[must_use]
    pub const fn select<T: Copy>(self, values: [T; 4]) -> T {
        let [en, id, ar, zh] = values;
        match self {
            Self::En => en,
            Self::Id => id,
            Self::Ar => ar,
            Self::Zh => zh,
        }
    }
}

/// Active portfolio page kind (no institution-only Home branch here).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PageKind {
    About,
    Cv(CvFormat),
}

/// Updates `<title>` and `<link id="irsyads-page-design" href=...>` on CSR navigation.
pub(super) fn sync_document_head(title: &'static str, design_href: &'static str) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            doc.set_title(title);
            if let Ok(Some(el)) = doc.query_selector("link#irsyads-page-design") {
                let _ = el.set_attribute("href", design_href);
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (title, design_href);
    }
}

/// Single active renderer for all personal About and CV routes.
#[component]
#[must_use]
pub fn PortfolioPage(
    locale: HomeLocale,
    dark: RwSignal<bool>,
    kind: PageKind,
) -> impl IntoView {
    let about = kind == PageKind::About;
    let cv_format = match kind {
        PageKind::Cv(format) => Some(format),
        PageKind::About => None,
    };
    let cv = cv_format.and_then(|format| crate::cv::page(locale, format));
    let page = NodeRef::<leptos::html::Div>::new();
    let query = RwSignal::new(String::new());
    let prefix = locale.select(["", "/id", "/ar", "/zh"]);
    let profile_path = format!("{prefix}/about");
    let login_destination = cv.as_ref().map_or_else(
        || format!("https://portfolio.irsyads.com{profile_path}"),
        |page| page.canonical.to_owned(),
    );
    let login_href = format!(
        "https://id.irsyads.com/?intent=login&lang={}&redirect={}",
        locale.code(),
        login_destination.replace(':', "%3A").replace('/', "%2F"),
    );
    let login_label = locale.select(["Sign in", "Masuk", "تسجيل الدخول", "登录"]);
    let research_path = format!("{profile_path}#keahlian");
    let publications_path = format!("{profile_path}#publikasi");
    let cv_path = format!("{prefix}/cv");
    let institution_href = locale.select([
        "https://irsyads.com/",
        "https://irsyads.com/id",
        "https://irsyads.com/ar",
        "https://irsyads.com/zh",
    ]);

    let profile_label = locale.select(["Profile", "Profil", "الملف الشخصي", "个人简介"]);
    let research_label = locale.select(["Research interests", "Minat riset", "الاهتمامات البحثية", "研究方向"]);
    let publications_label = locale.select(["Publications", "Publikasi", "المنشورات", "出版物"]);
    let cv_label = locale.select(["CV", "CV", "السيرة الذاتية", "简历"]);
    let institution_label = locale.select(["Irsyads institution", "Institusi Irsyads", "مؤسسة إرسيادس", "Irsyads 机构"]);
    let entries = [
        (profile_label, profile_path.clone()),
        (research_label, research_path),
        (publications_label, publications_path),
        (cv_label, cv_path),
        #[cfg(not(feature = "staging"))]
        (
            locale.select(["Verify Offline", "Verify Offline", "التحقق المحلي", "离线验证"]),
            "/verify/offline".to_owned(),
        ),
        (institution_label, institution_href.to_owned()),
    ];

    let (title, markup, design) = if let Some(cv) = cv {
        #[cfg(not(feature = "staging"))]
        let markup = if cv_format == Some(CvFormat::Minimalist) {
            let qr_open = leptos_router::hooks::use_query_map()
                .with_untracked(|params| params.get_str("qr") == Some("1"));
            crate::cv::with_qr_control(locale, cv.markup, qr_open)
        } else {
            cv.markup.to_owned()
        };
        #[cfg(feature = "staging")]
        let markup = cv.markup.to_owned();
        (cv.title, markup, cv.stylesheet)
    } else {
        let profile = crate::about::content(locale);
        let nav_label = locale.select(["Portfolio", "Portofolio", "ملف الأعمال", "个人作品集"]);
        let nav_links = entries
            .iter()
            .map(|(label, href)| {
                let href = href
                    .strip_prefix(&profile_path)
                    .filter(|tail| tail.starts_with('#'))
                    .unwrap_or(href);
                format!(r#"<a href="{href}">{label}</a>"#)
            })
            .collect::<String>();
        let profile_html = profile.html.replacen(
            "</header>",
            &format!(r#"</header><nav class="portfolio-nav" aria-label="{nav_label}">{nav_links}</nav>"#),
            1,
        );
        (profile.title, profile_html, "/about/design.css")
    };

    // Rewrite any legacy localhost Astro dev URLs cleanly to canonical institutional origins.
    #[cfg(not(feature = "staging"))]
    let contact = "https://irsyads.com/contact";
    #[cfg(not(feature = "staging"))]
    let markup = markup
        .replace("http://localhost:4324/id/contact", contact)
        .replace("http://localhost:4324/contact", contact)
        .replace("http://localhost:4324/id/kelas", "https://academy.irsyads.com")
        .replace("http://localhost:4324/courses", "https://academy.irsyads.com")
        .replace("http://localhost:4324/id/apps", "https://tools.irsyads.com")
        .replace("http://localhost:4324/apps", "https://tools.irsyads.com")
        .replace("http://localhost:4324", "https://irsyads.com")
        .replace("http://localhost:4323/", "https://id.irsyads.com/")
        .replace(
            "redirect=https%3A%2F%2Firsyads.com%2F",
            "redirect=https%3A%2F%2Fportfolio.irsyads.com%2F",
        );

    sync_document_head(title, design);

    let search_entries = entries.clone();
    let search_label = locale.select(["Search this site", "Cari di situs ini", "ابحث في الموقع", "搜索网站"]);
    let close_label = locale.select(["Close", "Tutup", "إغلاق", "关闭"]);
    let menu_label = locale.select(["Menu", "Menu", "القائمة", "菜单"]);

    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        if let Some(root) = page.get() {
            let el: web_sys::Element = root.unchecked_into();
            crate::mascot::mount(&el);
            if about {
                crate::about::browser::mount(el, locale);
            } else if cv_format.is_some() {
                crate::cv::browser::mount(el, locale);
            }
        }
    });

    view! {
        <div class=match kind { PageKind::About => "about-surface", PageKind::Cv(_) => "cv-surface" }>
            <div node_ref=page inner_html=markup on:click=move |event| {
                #[cfg(target_arch = "wasm32")]
                handle_surface_click(event, dark);
                #[cfg(not(target_arch = "wasm32"))]
                let _ = (event, dark);
            }/>
            <dialog id="home-search" class="home-dialog" aria-labelledby="home-search-label">
                <div class="home-dialog-heading">
                    <h2 id="home-search-label">{search_label}</h2>
                    <form method="dialog"><button aria-label=close_label>"×"</button></form>
                </div>
                <input
                    type="search"
                    prop:value=move || query.get()
                    placeholder=search_label
                    aria-label=search_label
                    on:input=move |event| query.set(event_target_value(&event))
                />
                <ul>{move || {
                    let filter = query.get().trim().to_lowercase();
                    search_entries
                        .iter()
                        .filter(|(label, _)| label.to_lowercase().contains(&filter))
                        .map(|(label, href)| view! { <li><a href=href.clone()>{*label}</a></li> })
                        .collect_view()
                }}</ul>
            </dialog>
            <dialog
                id="home-mobile-menu"
                class="home-dialog"
                aria-labelledby="home-menu-label"
                on:close=move |_| {
                    #[cfg(target_arch = "wasm32")]
                    if let Ok(Some(trigger)) = document().query_selector(".pemicu-panel[aria-controls='home-mobile-menu']") {
                        let _ = trigger.set_attribute("aria-expanded", "false");
                    }
                }
            >
                <div class="home-dialog-heading">
                    <h2 id="home-menu-label">{menu_label}</h2>
                    <form method="dialog"><button aria-label=close_label>"×"</button></form>
                </div>
                <nav aria-label=menu_label>
                    <ul>
                        {entries.into_iter().map(|(label, href)| view! { <li><a href=href>{label}</a></li> }).collect_view()}
                        <li><a href=login_href rel="external">{login_label}</a></li>
                    </ul>
                    <ul class="home-languages">
                        <li><a href=if about { "/about" } else { "/" } lang="en">"EN"</a></li>
                        <li><a href=if about { "/id/about" } else { "/id" } lang="id">"ID"</a></li>
                        <li><a href=if about { "/ar/about" } else { "/ar" } lang="ar">"ع"</a></li>
                        <li><a href=if about { "/zh/about" } else { "/zh" } lang="zh">"中"</a></li>
                    </ul>
                </nav>
            </dialog>
        </div>
    }
}

#[cfg(target_arch = "wasm32")]
fn handle_surface_click(event: web_sys::MouseEvent, dark: RwSignal<bool>) {
    let Some(target) = event
        .target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
    else {
        return;
    };
    if target.closest("[data-theme-toggle], .tombol-tema").ok().flatten().is_some() {
        event.prevent_default();
        dark.update(|v| *v = !*v);
    } else if target.closest(".aksi-cari button").ok().flatten().is_some() {
        event.prevent_default();
        if let Some(dlg) = document()
            .get_element_by_id("home-search")
            .and_then(|el| el.dyn_into::<web_sys::HtmlDialogElement>().ok())
        {
            let _ = dlg.show_modal();
        }
    } else if let Ok(Some(trigger)) = target.closest(".pemicu-panel") {
        event.prevent_default();
        if let Some(dlg) = document()
            .get_element_by_id("home-mobile-menu")
            .and_then(|el| el.dyn_into::<web_sys::HtmlDialogElement>().ok())
        {
            if dlg.show_modal().is_ok() {
                let _ = trigger.set_attribute("aria-expanded", "true");
            }
        }
    }
}
