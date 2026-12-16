//! Presentation views for `irsyads.com` — faithfully ported from `apps/site`
//! (`Header` T15, `MegaNavigation`, `LatarHidup`, `BerandaKlasik`, `KakiPrisma`, and Swiss `Footer`).

mod contact_copy;

use self::contact_copy::contact_copy;
use crate::domain::{find_page, home_copy, ECOSYSTEM_DIRECTORY, INSTITUTIONAL_PAGES};
use crate::routes::{
    about_permalink, canonical_institutional_path, home_permalink, institutional_permalink,
    is_home_path, normalise_path,
};
use irsyads_core::{Locale, Service};
use irsyads_ui::{LogoMark, ServiceCard, TAGLINE};
use leptos::html;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_navigate};

/// Arrow-up-right inline icon matching Lucide's `ArrowUpRight`.
#[component]
fn ArrowUpRightIcon() -> impl IntoView {
    view! {
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M7 7h10v10" />
            <path d="M7 17 17 7" />
        </svg>
    }
}

/// Arrow-right inline icon matching `KakiPrisma.astro` primary CTA (`M5 12h14M13 6l6 6-6 6`).
#[component]
fn ArrowRightIcon() -> impl IntoView {
    view! {
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M5 12h14M13 6l6 6-6 6" />
        </svg>
    }
}

/// Chevron-down inline icon matching Lucide's `ChevronDown`.
#[component]
fn ChevronDownIcon(#[prop(default = 14)] size: u32, #[prop(default = "mega-chevron")] class: &'static str) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class=class aria-hidden="true">
            <path d="m6 9 6 6 6-6" />
        </svg>
    }
}

/// Search magnifying glass icon.
#[component]
fn SearchIcon() -> impl IntoView {
    view! {
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="11" cy="11" r="8" />
            <path d="m21 21-4.3-4.3" />
        </svg>
    }
}

/// Sun / Moon theme icon.
#[component]
fn ThemeIcon(dark_mode: ReadSignal<bool>) -> impl IntoView {
    view! {
        {move || if dark_mode.get() {
            view! {
                <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <circle cx="12" cy="12" r="4" />
                    <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41" />
                </svg>
            }.into_any()
        } else {
            view! {
                <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" />
                </svg>
            }.into_any()
        }}
    }
}

/// Menu / Close icon for mobile drawer trigger.
#[component]
fn MenuToggleIcon(open: ReadSignal<bool>) -> impl IntoView {
    view! {
        {move || if open.get() {
            view! {
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M18 6 6 18M6 6l12 12" />
                </svg>
            }.into_any()
        } else {
            view! {
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <line x1="4" x2="20" y1="12" y2="12" />
                    <line x1="4" x2="20" y1="6" y2="6" />
                    <line x1="4" x2="20" y1="18" y2="18" />
                </svg>
            }.into_any()
        }}
    }
}

/// Grid 2x2 icon for "All services" link in Spaces dropdown.
#[component]
fn GridIcon() -> impl IntoView {
    view! {
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect width="7" height="7" x="3" y="3" rx="1" />
            <rect width="7" height="7" x="14" y="3" rx="1" />
            <rect width="7" height="7" x="14" y="14" rx="1" />
            <rect width="7" height="7" x="3" y="14" rx="1" />
        </svg>
    }
}

/// Pillar icon (0 = Academy cap, 1 = Library book, 2 = Tools grid).
#[component]
fn PillarIcon(index: usize) -> impl IntoView {
    match index {
        0 => view! {
            <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M22 10v6M2 10l10-5 10 5-10 5z" />
                <path d="M6 12v5c3 3 9 3 12 0v-5" />
            </svg>
        }
        .into_any(),
        1 => view! {
            <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z" />
                <path d="M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z" />
            </svg>
        }
        .into_any(),
        _ => view! {
            <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect width="7" height="7" x="3" y="3" rx="1" />
                <rect width="7" height="7" x="14" y="3" rx="1" />
                <rect width="7" height="7" x="14" y="14" rx="1" />
                <rect width="7" height="7" x="3" y="14" rx="1" />
            </svg>
        }
        .into_any(),
    }
}

/// Launcher icon tile for the Irsyads Spaces dropdown (`MegaNavigation.astro`).
#[component]
fn SpaceTileIcon(id: &'static str) -> impl IntoView {
    match id {
        "site" => view! {
            <span class="space-icon space-icon-brand" aria-hidden="true">
                <LogoMark class="space-brand-svg" />
            </span>
        }
        .into_any(),
        "library" => view! {
            <span class="space-icon space-icon-library" aria-hidden="true">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z" />
                    <path d="M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z" />
                </svg>
            </span>
        }
        .into_any(),
        "academy" => view! {
            <span class="space-icon space-icon-academy" aria-hidden="true">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M22 10v6M2 10l10-5 10 5-10 5z" />
                    <path d="M6 12v5c3 3 9 3 12 0v-5" />
                </svg>
            </span>
        }
        .into_any(),
        "tools" => view! {
            <span class="space-icon space-icon-tools" aria-hidden="true">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                    <rect width="7" height="7" x="3" y="3" rx="1" />
                    <rect width="7" height="7" x="14" y="3" rx="1" />
                    <rect width="7" height="7" x="14" y="14" rx="1" />
                    <rect width="7" height="7" x="3" y="14" rx="1" />
                </svg>
            </span>
        }
        .into_any(),
        "exam" => view! {
            <span class="space-icon space-icon-exam" aria-hidden="true">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M9 11l3 3L22 4" />
                    <path d="M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11" />
                </svg>
            </span>
        }
        .into_any(),
        "research" => view! {
            <span class="space-icon space-icon-research" aria-hidden="true">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                    <circle cx="11" cy="11" r="7" />
                    <path d="m21 21-4.3-4.3" />
                    <path d="M11 8v6M8 11h6" />
                </svg>
            </span>
        }
        .into_any(),
        "press" => view! {
            <span class="space-icon space-icon-press" aria-hidden="true">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1 0-5H20" />
                </svg>
            </span>
        }
        .into_any(),
        _ => view! {
            <span class="space-icon space-icon-verify" aria-hidden="true">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
                    <path d="m9 12 2 2 4-4" />
                </svg>
            </span>
        }
        .into_any(),
    }
}

/// Circular language switcher buttons (`EN`, `ID`, `ع`, `中`) matching `BarisTampilan.tsx`.
#[component]
fn LanguageCircles(locale: ReadSignal<Locale>, set_locale: WriteSignal<Locale>) -> impl IntoView {
    let location = use_location();
    let navigate = use_navigate();
    let items: [(Locale, &'static str, &'static str, &'static str); 4] = [
        (Locale::EnGb, "EN", "en", "English"),
        (Locale::Id, "ID", "id", "Bahasa Indonesia"),
        (Locale::Ar, "ع", "ar", "العربية"),
        (Locale::Zh, "中", "zh", "中文"),
    ];
    view! {
        <div class="deret-bahasa" role="group" aria-label="Language">
            {items
                .into_iter()
                .map(|(loc, glyph, code, name)| {
                    let nav = navigate.clone();
                    view! {
                        <button
                            type="button"
                            class="bahasa-btn"
                            data-lang-code=code
                            title=name
                            aria-label=name
                            aria-current=move || (locale.get() == loc).then_some("true")
                            on:click=move |_| {
                                set_locale.set(loc);
                                let current = location.pathname.get_untracked();
                                let norm = normalise_path(&current);
                                if is_home_path(norm) {
                                    nav(home_permalink(loc), Default::default());
                                } else if let Some(canonical) = canonical_institutional_path(norm) {
                                    let permalink = institutional_permalink(canonical, loc);
                                    let target = if matches!(loc, Locale::Ar | Locale::Zh) && permalink == canonical {
                                        home_permalink(loc)
                                    } else {
                                        &permalink
                                    };
                                    nav(target, Default::default());
                                } else {
                                    nav(home_permalink(loc), Default::default());
                                }
                            }
                        >
                            {glyph}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// Header localization dictionary matching `navigasi-header.ts`.
#[derive(Clone, Copy)]
struct HeaderLabels {
    main_nav: &'static str,
    spaces: &'static str,
    all_services: &'static str,
    about: &'static str,
    library: &'static str,
    courses: &'static str,
    explore: &'static str,
    search: &'static str,
    search_placeholder: &'static str,
    theme: &'static str,
    sign_in: &'static str,
    menu: &'static str,
    close_menu: &'static str,
    g_platform: &'static str,
    g_resources: &'static str,
    g_legal: &'static str,
    g_appearance: &'static str,
    digital_tools: &'static str,
    programmes: &'static str,
    quran: &'static str,
    hadis: &'static str,
    verify: &'static str,
    contact: &'static str,
    partnerships: &'static str,
    privacy: &'static str,
    terms: &'static str,
    governance: &'static str,
    services: &'static str,
    news: &'static str,
    careers: &'static str,
    portfolio: &'static str,
}

const fn header_labels(locale: Locale) -> HeaderLabels {
    match locale {
        Locale::Id => HeaderLabels {
            main_nav: "Navigasi utama",
            spaces: "Ruang Irsyads",
            all_services: "Semua layanan",
            about: "Tentang",
            library: "Pustaka",
            courses: "Kelas",
            explore: "Jelajahi",
            search: "Cari",
            search_placeholder: "Cari halaman institusi...",
            theme: "Tema",
            sign_in: "Masuk",
            menu: "Menu",
            close_menu: "Tutup menu",
            g_platform: "Platform",
            g_resources: "Sumber daya",
            g_legal: "Legal",
            g_appearance: "Tampilan",
            digital_tools: "Alat digital",
            programmes: "Program",
            quran: "Al-Qur'an",
            hadis: "Hadis",
            verify: "Verifikasi",
            contact: "Kontak",
            partnerships: "Kemitraan",
            privacy: "Kebijakan privasi",
            terms: "Syarat & ketentuan",
            governance: "Tata kelola",
            services: "Layanan",
            news: "Berita",
            careers: "Karier",
            portfolio: "Profil pendiri",
        },
        Locale::Ar => HeaderLabels {
            main_nav: "التنقل الرئيسي",
            spaces: "مساحات إرشاد",
            all_services: "جميع الخدمات",
            about: "عن Irsyads",
            library: "المكتبة",
            courses: "الدروس",
            explore: "استكشف",
            search: "بحث",
            search_placeholder: "ابحث في صفحات المؤسسة...",
            theme: "السمة",
            sign_in: "تسجيل الدخول",
            menu: "القائمة",
            close_menu: "إغلاق القائمة",
            g_platform: "المنصة",
            g_resources: "الموارد",
            g_legal: "الشؤون القانونية",
            g_appearance: "المظهر",
            digital_tools: "الأدوات الرقمية",
            programmes: "البرامج",
            quran: "القرآن الكريم",
            hadis: "الحديث",
            verify: "التحقق",
            contact: "تواصل",
            partnerships: "الشراكات",
            privacy: "سياسة الخصوصية",
            terms: "الشروط",
            governance: "الحوكمة",
            services: "الخدمات",
            news: "الأخبار",
            careers: "الوظائف",
            portfolio: "ملف المؤسس",
        },
        Locale::Zh => HeaderLabels {
            main_nav: "主导航",
            spaces: "Irsyads 空间",
            all_services: "全部服务",
            about: "关于",
            library: "图书馆",
            courses: "课程",
            explore: "探索",
            search: "搜索",
            search_placeholder: "搜索机构页面...",
            theme: "主题",
            sign_in: "登录",
            menu: "菜单",
            close_menu: "关闭菜单",
            g_platform: "平台",
            g_resources: "资源",
            g_legal: "法律信息",
            g_appearance: "外观",
            digital_tools: "数字工具",
            programmes: "项目",
            quran: "古兰经",
            hadis: "圣训",
            verify: "证书验证",
            contact: "联系",
            partnerships: "合作",
            privacy: "隐私政策",
            terms: "条款与条件",
            governance: "治理",
            services: "服务",
            news: "新闻",
            careers: "招聘",
            portfolio: "创始人简介",
        },
        Locale::EnGb => HeaderLabels {
            main_nav: "Main navigation",
            spaces: "Irsyads spaces",
            all_services: "All services",
            about: "About",
            library: "Library",
            courses: "Courses",
            explore: "Explore",
            search: "Search",
            search_placeholder: "Search institutional pages...",
            theme: "Theme",
            sign_in: "Sign in",
            menu: "Menu",
            close_menu: "Close menu",
            g_platform: "Platform",
            g_resources: "Resources",
            g_legal: "Legal",
            g_appearance: "Appearance",
            digital_tools: "Digital tools",
            programmes: "Programmes",
            quran: "Quran",
            hadis: "Hadith",
            verify: "Verify",
            contact: "Contact",
            partnerships: "Partnerships",
            privacy: "Privacy Policy",
            terms: "Terms",
            governance: "Governance",
            services: "Services",
            news: "News",
            careers: "Careers",
            portfolio: "Founder portfolio",
        },
    }
}

/// Faithful port of `Header.astro` (T15) + `MegaNavigation.astro` for `irsyads.com`.
#[component]
pub fn Header(
    locale: ReadSignal<Locale>,
    set_locale: WriteSignal<Locale>,
    dark_mode: ReadSignal<bool>,
    set_dark_mode: WriteSignal<bool>,
) -> impl IntoView {
    let location = use_location();
    let is_home = move || is_home_path(&location.pathname.get());

    let (scrolled, set_scrolled) = signal(false);
    let (spaces_open, set_spaces_open) = signal(false);
    let (explore_open, set_explore_open) = signal(false);
    let (search_open, set_search_open) = signal(false);
    let (search_query, set_search_query) = signal(String::new());
    let (mobile_open, set_mobile_open) = signal(false);

    // Track scroll > 24px for header navy -> ivory transition on home.
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::closure::Closure;
        use wasm_bindgen::JsCast;

        Effect::new(move |_| {
            if let Some(window) = web_sys::window() {
                let update_scroll = move || {
                    if let Some(w) = web_sys::window() {
                        let y = w.scroll_y().unwrap_or(0.0);
                        set_scrolled.set(y > 24.0);
                    }
                };
                update_scroll();
                let cb = Closure::<dyn Fn()>::new(update_scroll);
                let _ = window.add_event_listener_with_callback("scroll", cb.as_ref().unchecked_ref());
                cb.forget();
            }
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = set_scrolled;
    }

    let close_all = move || {
        set_spaces_open.set(false);
        set_explore_open.set(false);
        set_search_open.set(false);
        set_mobile_open.set(false);
    };

    let toggle_spaces = move |_| {
        let next = !spaces_open.get();
        close_all();
        set_spaces_open.set(next);
    };

    let toggle_explore = move |_| {
        let next = !explore_open.get();
        close_all();
        set_explore_open.set(next);
    };

    let toggle_search = move |_| {
        let next = !search_open.get();
        close_all();
        set_search_open.set(next);
    };

    let toggle_mobile = move |_| {
        let next = !mobile_open.get();
        close_all();
        set_mobile_open.set(next);
    };

    let toggle_theme = move |_| {
        set_dark_mode.update(|d| *d = !*d);
    };

    let spaces: [(&'static str, &'static str, &'static str); 8] = [
        ("site", "Irsyads", "https://irsyads.com"),
        ("library", "Library", "https://library.irsyads.com"),
        ("tools", "Tools", "https://tools.irsyads.com"),
        ("academy", "Academy", "https://academy.irsyads.com"),
        ("exam", "Exam", "https://exam.irsyads.com"),
        ("research", "Research", "https://research.irsyads.com"),
        ("press", "Press", "https://press.irsyads.com"),
        ("verify", "Verify", "https://verify.irsyads.com"),
    ];

    let search_results = move || {
        let q = search_query.get().trim().to_lowercase();
        let loc = locale.get();
        INSTITUTIONAL_PAGES
            .into_iter()
            .filter(move |p| {
                if q.is_empty() {
                    return true;
                }
                p.title(loc).to_lowercase().contains(&q)
                    || p.summary(loc).to_lowercase().contains(&q)
                    || p.path.contains(&q)
            })
            .take(5)
            .collect::<Vec<_>>()
    };

    view! {
        <header
            class="site-header"
            data-home=move || is_home().then_some("true")
            data-scrolled=move || scrolled.get().then_some("")
        >
            <div class="header-inner">
                // Left: Brand mark + Irsyads Spaces dropdown (MegaNavigation.astro)
                <div class="header-merek">
                    <div
                        class="site-mega"
                        data-brand="true"
                        data-open=move || if spaces_open.get() { "true" } else { "false" }
                    >
                        <div class="mega-trigger">
                            <A href=move || home_permalink(locale.get()).to_string() attr:class="brand-link" on:click=move |_| close_all()>
                                <LogoMark class="header-logo brand-mark" />
                                <span class="brand-name" dir="ltr">"irsyads"</span>
                            </A>
                            <button
                                type="button"
                                class="explore-button brand-toggle"
                                aria-expanded=move || if spaces_open.get() { "true" } else { "false" }
                                aria-controls="mega-brand-spaces"
                                aria-label=move || header_labels(locale.get()).spaces
                                on:click=toggle_spaces
                            >
                                <ChevronDownIcon size=15 />
                            </button>
                        </div>

                        <div
                            id="mega-brand-spaces"
                            class="mega-panel"
                            hidden=move || !spaces_open.get()
                        >
                            <div class="spaces-heading">{move || header_labels(locale.get()).spaces}</div>
                            <ul class="spaces-grid">
                                {spaces
                                    .into_iter()
                                    .map(|(id, name, href)| {
                                        view! {
                                            <li>
                                                <a class="space-link" href=href on:click=move |_| close_all()>
                                                    <SpaceTileIcon id=id />
                                                    <span class="space-name">{name}</span>
                                                </a>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                            <div class="mega-bottom">
                                <A href=move || institutional_permalink("/services", locale.get()) on:click=move |_| close_all()>
                                    <GridIcon />
                                    <span>{move || header_labels(locale.get()).all_services}</span>
                                    <ArrowUpRightIcon />
                                </A>
                            </div>
                        </div>
                    </div>
                </div>

                // Center: Exact T15 3 direct tabs (About, Library, Courses) + Explore/Jelajahi mega-panel
                <nav
                    class="tab-utama"
                    aria-label=move || header_labels(locale.get()).main_nav
                >
                    <A
                        href=move || about_permalink(locale.get()).to_string()
                        attr:class="tab-link"
                        attr:data-tab-id="about"
                        on:click=move |_| close_all()
                    >
                        <span>{move || header_labels(locale.get()).about}</span>
                    </A>
                    <a
                        class="tab-link"
                        data-tab-id="library"
                        href=format!("https://{}", Service::Library.hostname())
                    >
                        <span>{move || header_labels(locale.get()).library}</span>
                    </a>
                    <a
                        class="tab-link"
                        data-tab-id="courses"
                        href=format!("https://{}", Service::Academy.hostname())
                    >
                        <span>{move || header_labels(locale.get()).courses}</span>
                    </a>

                    <div
                        class="jelajahi"
                        data-open=move || if explore_open.get() { "true" } else { "false" }
                    >
                        <button
                            type="button"
                            class="explore-button jelajahi-btn"
                            aria-expanded=move || if explore_open.get() { "true" } else { "false" }
                            aria-controls="mega-jelajahi"
                            on:click=toggle_explore
                        >
                            <span>{move || header_labels(locale.get()).explore}</span>
                            <ChevronDownIcon size=13 />
                        </button>

                        <div
                            id="mega-jelajahi"
                            class="mega-panel jelajahi-panel"
                            hidden=move || !explore_open.get()
                        >
                            <div class="jelajahi-grup">
                                <section class="jelajahi-pembuka">
                                    <LogoMark class="jp-logo" />
                                    <p class="jp-judul">"Irsyads"</p>
                                    <p class="jp-moto" dir="ltr">{TAGLINE}</p>
                                    <p class="jp-teks">{move || home_copy(locale.get()).motto_purpose}</p>
                                </section>

                                <section>
                                    <p class="grup-judul">{move || header_labels(locale.get()).g_platform}</p>
                                    <ul>
                                        <li><a href=format!("https://{}", Service::Library.hostname())>{move || header_labels(locale.get()).library}</a></li>
                                        <li><a href=format!("https://{}", Service::Academy.hostname())>{move || header_labels(locale.get()).courses}</a></li>
                                        <li><a href=format!("https://{}", Service::Tools.hostname())>{move || header_labels(locale.get()).digital_tools}</a></li>
                                        <li><A href=move || institutional_permalink("/programmes", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).programmes}</A></li>
                                    </ul>
                                </section>

                                <section>
                                    <p class="grup-judul">{move || header_labels(locale.get()).g_resources}</p>
                                    <ul>
                                        <li><a href=format!("https://{}/quran", Service::Library.hostname())>{move || header_labels(locale.get()).quran}</a></li>
                                        <li><a href=format!("https://{}/hadis", Service::Library.hostname())>{move || header_labels(locale.get()).hadis}</a></li>
                                        <li><A href=move || institutional_permalink("/about", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).about}</A></li>
                                        <li><a href=format!("https://{}", Service::Verify.hostname())>{move || header_labels(locale.get()).verify}</a></li>
                                        <li><A href=move || institutional_permalink("/contact", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).contact}</A></li>
                                        <li><A href=move || institutional_permalink("/partnerships", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).partnerships}</A></li>
                                    </ul>
                                </section>

                                <section>
                                    <p class="grup-judul">{move || header_labels(locale.get()).g_legal}</p>
                                    <ul>
                                        <li><A href=move || institutional_permalink("/privacy", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).privacy}</A></li>
                                        <li><A href=move || institutional_permalink("/terms", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).terms}</A></li>
                                        <li><A href=move || institutional_permalink("/governance", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).governance}</A></li>
                                        <li><A href=move || institutional_permalink("/services", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).services}</A></li>
                                    </ul>
                                </section>

                                <section>
                                    <p class="grup-judul">{move || header_labels(locale.get()).g_appearance}</p>
                                    <ul>
                                        <li><a href=format!("https://{}", Service::Id.hostname())>"Irsyads ID"</a></li>
                                        <li><a href=format!("https://{}", Service::Portfolio.hostname())>{move || header_labels(locale.get()).portfolio}</a></li>
                                        <li><A href=move || institutional_permalink("/news", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).news}</A></li>
                                        <li><A href=move || institutional_permalink("/careers", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).careers}</A></li>
                                    </ul>
                                </section>
                            </div>

                            <div class="baris-tampilan">
                                <div class="ikon-tema-gerak">
                                    <button
                                        type="button"
                                        title=move || header_labels(locale.get()).theme
                                        aria-label=move || header_labels(locale.get()).theme
                                        on:click=toggle_theme
                                    >
                                        <ThemeIcon dark_mode=dark_mode />
                                    </button>
                                </div>
                                <LanguageCircles locale=locale set_locale=set_locale />
                            </div>
                        </div>
                    </div>
                </nav>

                // Right: Search, icon-only ThemeToggle, Sign in, and mobile drawer trigger
                <div class="header-actions">
                    <div class="aksi-cari">
                        <button
                            type="button"
                            class="hdr-icon-btn"
                            title=move || header_labels(locale.get()).search
                            aria-label=move || header_labels(locale.get()).search
                            aria-expanded=move || if search_open.get() { "true" } else { "false" }
                            on:click=toggle_search
                        >
                            <SearchIcon />
                        </button>
                        <div class="cari-terbuka" hidden=move || !search_open.get()>
                            <input
                                type="search"
                                class="cari-input"
                                placeholder=move || header_labels(locale.get()).search_placeholder
                                prop:value=move || search_query.get()
                                on:input=move |ev| set_search_query.set(event_target_value(&ev))
                            />
                            <ul class="cari-hasil">
                                {move || {
                                    let loc = locale.get();
                                    search_results()
                                        .into_iter()
                                        .map(|page| {
                                            let href = institutional_permalink(page.path, loc);
                                            view! {
                                                <li>
                                                    <A href=href on:click=move |_| close_all()>
                                                        <strong>{page.title(loc)}</strong>
                                                        <small>{page.eyebrow(loc)}</small>
                                                    </A>
                                                </li>
                                            }
                                        })
                                        .collect_view()
                                }}
                            </ul>
                        </div>
                    </div>

                    <div class="aksi-desktop">
                        <button
                            type="button"
                            class="hdr-icon-btn"
                            title=move || header_labels(locale.get()).theme
                            aria-label=move || header_labels(locale.get()).theme
                            on:click=toggle_theme
                        >
                            <ThemeIcon dark_mode=dark_mode />
                        </button>
                    </div>

                    <div class="aksi-akun">
                        <a class="hdr-signin" href=format!("https://{}", Service::Id.hostname())>
                            {move || header_labels(locale.get()).sign_in}
                        </a>
                    </div>

                    <div class="aksi-panel">
                        <button
                            type="button"
                            class="pemicu-panel"
                            aria-expanded=move || if mobile_open.get() { "true" } else { "false" }
                            aria-label=move || {
                                let l = header_labels(locale.get());
                                if mobile_open.get() { l.close_menu } else { l.menu }
                            }
                            on:click=toggle_mobile
                        >
                            <MenuToggleIcon open=mobile_open />
                        </button>
                    </div>
                </div>
            </div>

            // Mobile / Tablet full-height drawer (`PanelLengkap.tsx`)
            <div class="panel-lengkap" hidden=move || !mobile_open.get() role="dialog" aria-modal="true">
                <ul class="panel-daftar">
                    <li class="panel-baris panel-masuk">
                        <a href=format!("https://{}", Service::Id.hostname()) on:click=move |_| close_all()>
                            {move || header_labels(locale.get()).sign_in}
                        </a>
                    </li>
                    <li class="panel-baris"><A href=move || institutional_permalink("/about", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).about}</A></li>
                    <li class="panel-baris"><a href=format!("https://{}", Service::Library.hostname())>{move || header_labels(locale.get()).library}</a></li>
                    <li class="panel-baris"><a href=format!("https://{}", Service::Academy.hostname())>{move || header_labels(locale.get()).courses}</a></li>
                    <li class="panel-baris"><a href=format!("https://{}", Service::Tools.hostname())>{move || header_labels(locale.get()).digital_tools}</a></li>
                    <li class="panel-baris"><A href=move || institutional_permalink("/programmes", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).programmes}</A></li>
                    <li class="panel-baris"><A href=move || institutional_permalink("/services", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).services}</A></li>
                    <li class="panel-baris"><A href=move || institutional_permalink("/governance", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).governance}</A></li>
                    <li class="panel-baris"><A href=move || institutional_permalink("/contact", locale.get()) on:click=move |_| close_all()>{move || header_labels(locale.get()).contact}</A></li>
                </ul>
                <div class="panel-bawah">
                    <div class="ikon-tema-gerak">
                        <button
                            type="button"
                            title=move || header_labels(locale.get()).theme
                            aria-label=move || header_labels(locale.get()).theme
                            on:click=toggle_theme
                        >
                            <ThemeIcon dark_mode=dark_mode />
                        </button>
                    </div>
                    <LanguageCircles locale=locale set_locale=set_locale />
                </div>
            </div>
        </header>
    }
}

/// Compute Bandung/Jakarta (WIB, UTC+7) time-of-day bucket (`pagi`/`siang`/`sore`/`malam`).
fn auto_bandung_time() -> &'static str {
    #[cfg(target_arch = "wasm32")]
    {
        let utc_hour = js_sys::Date::new_0().get_utc_hours();
        let wib_hour = (utc_hour + 7) % 24;
        match wib_hour {
            5..=9 => "pagi",
            10..=14 => "siang",
            15..=17 => "sore",
            _ => "malam",
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        "siang"
    }
}

/// Living sky & Bandung hills hero backdrop (`LatarHidup.astro` exact port).
#[component]
fn LatarHidup(locale: ReadSignal<Locale>, dark_mode: ReadSignal<bool>) -> impl IntoView {
    let (sky_override, set_sky_override) = signal::<Option<&'static str>>(None);

    let active_time = move || {
        if let Some(manual) = sky_override.get() {
            manual
        } else if dark_mode.get() {
            "malam"
        } else {
            auto_bandung_time()
        }
    };

    let cycle_sky = move |_| {
        set_sky_override.update(|cur| {
            *cur = match *cur {
                None => Some("pagi"),
                Some("pagi") => Some("siang"),
                Some("siang") => Some("sore"),
                Some("sore") => Some("malam"),
                Some(_) => None,
            };
        });
    };

    let sky_label = move || {
        let loc = locale.get();
        match (sky_override.get(), loc) {
            (None, Locale::Id) => "Otomatis · Bandung",
            (None, Locale::Ar) => "تلقائي · باندونغ",
            (None, Locale::Zh) => "自动 · 万隆",
            (None, Locale::EnGb) => "Auto · Bandung",
            (Some("pagi"), Locale::Id) => "Pagi · Bandung",
            (Some("pagi"), _) => "Morning · Bandung",
            (Some("siang"), Locale::Id) => "Siang · Bandung",
            (Some("siang"), _) => "Day · Bandung",
            (Some("sore"), Locale::Id) => "Sore · Bandung",
            (Some("sore"), _) => "Evening · Bandung",
            (Some(_), Locale::Id) => "Malam · Bandung",
            (Some(_), _) => "Night · Bandung",
        }
    };

    // 64 deterministic stars matching LatarHidup.astro
    let stars = (0..64)
        .map(|i| {
            let x = (i * 163) % 1200;
            let y = 14 + ((i * 71) % 460);
            let r = if i % 6 == 0 { "1.8" } else { "1.1" };
            let d = format!("--d:{:.2}s", f64::from(i) * 0.37 % 4.0);
            (x, y, r, d)
        })
        .collect::<Vec<_>>();

    // 12 rotating sun rays matching LatarHidup.astro
    let sinar_path = (0..12)
        .map(|i| {
            let a = f64::from(i) * std::f64::consts::PI / 6.0;
            let b = a + 0.09;
            let p = |r: f64, t: f64| format!("{:.1} {:.1}", 930.0 + r * t.cos(), 220.0 + r * t.sin());
            format!("M{}L{}L{}Z", p(64.0, a), p(150.0, a), p(150.0, b))
        })
        .collect::<String>();

    // 6 clouds matching LatarHidup.astro (CSS hides 4-6 unless cloudy)
    let clouds: [(i32, i32, &str, usize); 6] = [
        (120, 110, "1.1", 0),
        (520, 60, "0.9", 1),
        (860, 150, "1.4", 2),
        (1180, 90, "1", 3),
        (300, 260, "0.8", 4),
        (760, 320, "1.2", 5),
    ];

    let mid_pines: [(f64, f64, f64); 4] = [
        (300.0, 318.0, 22.0),
        (330.0, 316.0, 30.0),
        (690.0, 322.0, 24.0),
        (720.0, 318.0, 18.0),
    ];
    let near_pines: [(f64, f64, f64); 7] = [
        (48.0, 368.0, 34.0),
        (92.0, 364.0, 46.0),
        (128.0, 366.0, 28.0),
        (1004.0, 364.0, 40.0),
        (1046.0, 361.0, 54.0),
        (1092.0, 360.0, 36.0),
        (1150.0, 358.0, 44.0),
    ];

    let pine_points = |x: f64, y: f64, h: f64| {
        format!(
            "{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
            x,
            y - h,
            x - h * 0.32,
            y,
            x + h * 0.32,
            y
        )
    };

    view! {
        <div class="lh" data-waktu=active_time>
            <svg class="lh-svg lh-langit-svg" viewBox="0 0 1200 700" preserveAspectRatio="xMidYMid slice" aria-hidden="true" focusable="false">
                <defs>
                    <radialGradient id="lh-sinar">
                        <stop offset="0" style="stop-color:var(--lh-surya);stop-opacity:.6" />
                        <stop offset="1" style="stop-color:var(--lh-surya);stop-opacity:0" />
                    </radialGradient>
                    <mask id="lh-sabit">
                        <circle cx="930" cy="200" r="30" fill="#fff" />
                        <circle cx="944" cy="189" r="27" fill="#000" />
                    </mask>
                    <linearGradient id="lh-ekor" x1="0" y1="0" x2="1" y2="0">
                        <stop offset="0" stop-color="#fff" stop-opacity="0" />
                        <stop offset="1" stop-color="#fff" stop-opacity=".9" />
                    </linearGradient>
                </defs>
                <g class="lh-bintang">
                    {stars.into_iter().map(|(x, y, r, style)| view! {
                        <circle cx=x cy=y r=r style=style />
                    }).collect_view()}
                </g>
                <g class="lh-meteor">
                    <line x1="0" y1="0" x2="140" y2="0" stroke="url(#lh-ekor)" stroke-width="2" stroke-linecap="round" />
                </g>
                <g class="lh-gulir" style="--gulir:60">
                    <g class="lh-lapis" style="--geser:14">
                        <g class="lh-matahari">
                            <g class="lh-sinar-putar"><path d=sinar_path /></g>
                            <circle cx="930" cy="220" r="170" fill="url(#lh-sinar)" class="lh-pendar" />
                            <circle cx="930" cy="220" r="40" />
                        </g>
                        <g class="lh-bulan">
                            <circle cx="930" cy="200" r="90" fill="url(#lh-sinar)" class="lh-pendar" />
                            <circle cx="930" cy="200" r="30" mask="url(#lh-sabit)" />
                        </g>
                    </g>
                </g>
                <g class="lh-awan-lapis">
                    {clouds.into_iter().map(|(x, y, s, i)| {
                        let style = format!("--i:{i}");
                        let tr = format!("translate({x} {y}) scale({s})");
                        view! {
                            <g class="lh-awan" style=style>
                                <g transform=tr>
                                    <ellipse cx="0" cy="22" rx="92" ry="20" />
                                    <ellipse cx="-34" cy="10" rx="40" ry="24" />
                                    <ellipse cx="22" cy="2" rx="48" ry="32" />
                                    <ellipse cx="62" cy="14" rx="30" ry="18" />
                                </g>
                            </g>
                        }
                    }).collect_view()}
                </g>
                <g class="lh-burung">
                    <path class="lh-seekor" style="--i:0" transform="translate(0 0)" d="M-9 0Q-4.5-5 0 0Q4.5-5 9 0" />
                    <path class="lh-seekor" style="--i:1" transform="translate(26 14)" d="M-9 0Q-4.5-5 0 0Q4.5-5 9 0" />
                    <path class="lh-seekor" style="--i:2" transform="translate(52 0)" d="M-9 0Q-4.5-5 0 0Q4.5-5 9 0" />
                </g>
            </svg>
            <svg class="lh-svg lh-bukit-svg" viewBox="0 200 1200 220" preserveAspectRatio="xMidYMax slice" aria-hidden="true" focusable="false">
                <g class="lh-gulir" style="--gulir:-30">
                    <g class="lh-lapis" style="--geser:16">
                        <path class="lh-jauh" d="M0 300C150 252 300 272 420 252C560 226 700 266 820 246C960 222 1080 252 1200 236V420H0Z" />
                    </g>
                </g>
                <g class="lh-gulir" style="--gulir:-60">
                    <g class="lh-lapis" style="--geser:34">
                        <path class="lh-tengah" d="M0 332C120 302 240 322 380 302C520 282 640 332 780 312C920 292 1060 322 1200 302V420H0Z" />
                        <g class="lh-tengah">
                            {mid_pines.into_iter().map(|(x, y, h)| {
                                let pts = pine_points(x, y, h);
                                view! { <polygon points=pts /> }
                            }).collect_view()}
                        </g>
                    </g>
                </g>
                <g class="lh-gulir" style="--gulir:-100">
                    <g class="lh-lapis" style="--geser:60">
                        <path class="lh-dekat" d="M-60 372C160 352 300 367 460 354C620 342 760 374 920 362C1040 354 1120 364 1260 358V460H-60Z" />
                        <g class="lh-dekat">
                            {near_pines.into_iter().enumerate().map(|(i, (x, y, h))| {
                                let pts = pine_points(x, y, h);
                                let style = format!("--i:{i}");
                                view! { <polygon class="lh-pohon" style=style points=pts /> }
                            }).collect_view()}
                        </g>
                    </g>
                </g>
            </svg>
            <button type="button" class="lh-pilih" on:click=cycle_sky aria-label="Change sky">
                <span class="lh-ikon" aria-hidden="true"></span>
                <span class="lh-teks">{sky_label}</span>
            </button>
        </div>
    }
}

/// Original owl mascot button & support popover on `HomeView` (MIT, nilbuild/page-mascot).
#[component]
fn HomeMascot(locale: ReadSignal<Locale>) -> impl IntoView {
    let (open, set_open) = signal(false);
    let (reacting, set_reacting) = signal(false);

    let toggle = move |_| {
        set_open.update(|v| *v = !*v);
        set_reacting.update(|r| *r = !*r);
    };

    view! {
        <div class="home-mascot-wrap">
            <div
                id="mascot-support"
                class="mascot-support"
                hidden=move || !open.get()
                role="region"
                aria-label=move || match locale.get() {
                    Locale::Id => "Bantuan Irsyads",
                    Locale::Ar => "مساعدة إرشاد",
                    Locale::Zh => "Irsyads 帮助",
                    Locale::EnGb => "Irsyads support",
                }
            >
                <a href="https://wa.me/6285798887027" target="_blank" rel="noopener noreferrer">"WhatsApp Business"</a>
                <a href="mailto:hello@irsyads.com" dir="ltr">"hello@irsyads.com"</a>
                <A href=move || institutional_permalink("/contact", locale.get()) on:click=move |_| set_open.set(false)>
                    {move || match locale.get() {
                        Locale::Id => "Halaman Kontak",
                        Locale::Ar => "صفحة التواصل",
                        Locale::Zh => "联系页面",
                        Locale::EnGb => "Contact page",
                    }}
                </A>
            </div>
            <button
                type="button"
                class="fab-menyingkir home-mascot-btn"
                aria-expanded=move || if open.get() { "true" } else { "false" }
                aria-controls="mascot-support"
                aria-label=move || match locale.get() {
                    Locale::Id => "Buka bantuan Irsyads",
                    Locale::Ar => "افتح مساعدة إرشاد",
                    Locale::Zh => "打开 Irsyads 帮助",
                    Locale::EnGb => "Open Irsyads support",
                }
                on:click=toggle
            >
                <span
                    class="page-mascot-visual"
                    data-mascot="owl"
                    data-mascot-reaction=move || reacting.get().then_some("1")
                    data-mascot-bounce=move || reacting.get().then_some("true")
                    aria-hidden="true"
                ></span>
            </button>
        </div>
    }
}

/// Faithful port of `BerandaKlasik.astro` for `irsyads.com`.
#[component]
pub fn HomeView(locale: ReadSignal<Locale>, dark_mode: ReadSignal<bool>) -> impl IntoView {
    view! {
        <div class="bk bk-home">
            <span class="bk-benang" aria-hidden="true"><i></i></span>

            <section id="home-introduction" class="bk-sheet bk-hero" aria-labelledby="bk-title">
                <LatarHidup locale=locale dark_mode=dark_mode />
                <div class="bk-hero-copy">
                    <div class="bk-brand">
                        <LogoMark class="bk-logo lgh-anim" />
                        <p class="bk-eyebrow">{move || home_copy(locale.get()).badge}</p>
                    </div>
                    <p class="bk-salam" lang="ar" dir="rtl">"السَّلَامُ عَلَيْكُمْ وَرَحْمَةُ اللهِ وَبَرَكَاتُهُ"</p>
                    <h1 id="bk-title" class="bk-title">{move || home_copy(locale.get()).title}</h1>
                    <p class="bk-lead">{move || home_copy(locale.get()).lead}</p>
                    <div class="bk-actions">
                        <A href=move || institutional_permalink("/services", locale.get()) attr:class="bk-btn">
                            <span>{move || home_copy(locale.get()).cta_primary}</span>
                            <ArrowUpRightIcon />
                        </A>
                        <a class="bk-link" href="#home-spaces">
                            {move || home_copy(locale.get()).what_title}
                        </a>
                    </div>
                </div>
            </section>

            <section id="home-spaces" class="bk-sheet bk-what" aria-labelledby="bk-what-title">
                <header class="bk-heading">
                    <span class="bk-fleuron" aria-hidden="true"><i></i><b></b><i></i></span>
                    <h2 id="bk-what-title">{move || home_copy(locale.get()).what_title}</h2>
                    <p>{move || home_copy(locale.get()).what_lead}</p>
                </header>

                <div class="bk-pillars bk-home-cards">
                    {move || {
                        let copy = home_copy(locale.get());
                        copy.pillars
                            .into_iter()
                            .enumerate()
                            .map(|(i, pillar)| {
                                let href = format!("https://{}", pillar.service.hostname());
                                view! {
                                    <a class="bk-pillar" href=href>
                                        <span class="bk-pillar-icon"><PillarIcon index=i /></span>
                                        <span class="bk-pillar-name">{pillar.name}</span>
                                        <strong>{pillar.heading}</strong>
                                        <span class="bk-pillar-text">{pillar.text}</span>
                                        <span class="bk-pillar-action">
                                            <span>{pillar.action}</span>
                                            <ArrowUpRightIcon />
                                        </span>
                                    </a>
                                }
                            })
                            .collect_view()
                    }}
                </div>

                <p class="bk-founder">
                    <span>{move || home_copy(locale.get()).founder_line}</span>
                    <a class="bk-link" href=format!("https://{}", Service::Portfolio.hostname())>
                        {move || home_copy(locale.get()).founder_cta}
                    </a>
                </p>
            </section>

            <section class="bk-sheet bk-what bk-plain" aria-labelledby="bk-eco-title">
                <header class="bk-heading">
                    <span class="bk-fleuron" aria-hidden="true"><i></i><b></b><i></i></span>
                    <p class="bk-eyebrow">{move || home_copy(locale.get()).ecosystem_eyebrow}</p>
                    <h2 id="bk-eco-title">{move || home_copy(locale.get()).ecosystem_heading}</h2>
                </header>
                <div class="ir-grid">
                    {move || {
                        let loc = locale.get();
                        ECOSYSTEM_DIRECTORY
                            .into_iter()
                            .map(|entry| {
                                let host = entry.service.hostname();
                                let href = format!("https://{host}");
                                view! {
                                    <ServiceCard
                                        host=host
                                        title=entry.title
                                        description=entry.description(loc)
                                        href=href
                                    />
                                }
                            })
                            .collect_view()
                    }}
                </div>
            </section>

            // Motto band closes BerandaKlasik directly above Footer / KakiPrisma
            <section class="bk-sheet bk-band" aria-label=TAGLINE>
                <span class="bk-fleuron" aria-hidden="true"><i></i><b></b><i></i></span>
                <p class="bk-band-moto" dir="ltr">
                    "Inquire "<span>"·"</span>" Articulate "<span>"·"</span>" Empower"
                </p>
                <p class="bk-band-text">{move || home_copy(locale.get()).motto_purpose}</p>
            </section>
            <HomeMascot locale=locale />
        </div>
    }
}

/// Percent-encodes a UTF-8 string for use inside a `mailto:` query parameter.
#[must_use]
pub fn encode_mailto_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte));
            }
            _ => {
                use std::fmt::Write as _;
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
    out
}

/// Builds a local `mailto:hello@irsyads.com` draft URL without storing data or calling any API.
#[must_use]
pub fn build_contact_mailto(
    locale: Locale,
    name: &str,
    email: &str,
    topic: &str,
    subject: &str,
    message: &str,
) -> String {
    let copy = contact_copy(locale);
    let topic_clean = topic.trim();
    let subject_clean = subject.trim();
    let final_subject = match (topic_clean.is_empty(), subject_clean.is_empty()) {
        (true, true) => copy.default_mailto_subject.to_owned(),
        (false, true) => format!("[{topic_clean}]"),
        (true, false) => subject_clean.to_owned(),
        (false, false) => format!("[{topic_clean}] {subject_clean}"),
    };

    let mut body = String::new();
    if !name.trim().is_empty() {
        body.push_str(copy.mailto_label_name);
        body.push_str(": ");
        body.push_str(name.trim());
        body.push('\n');
    }
    if !email.trim().is_empty() {
        body.push_str(copy.mailto_label_email);
        body.push_str(": ");
        body.push_str(email.trim());
        body.push('\n');
    }
    if !topic_clean.is_empty() {
        body.push_str(copy.mailto_label_topic);
        body.push_str(": ");
        body.push_str(topic_clean);
        body.push('\n');
    }
    if !body.is_empty() {
        body.push('\n');
    }
    body.push_str(copy.mailto_label_message);
    body.push_str(":\n");
    body.push_str(message.trim());

    let final_subject = final_subject.split(['\r', '\n']).filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ");
    let body = body.replace("\r\n", "\n").replace('\r', "\n").replace('\n', "\r\n");

    format!(
        "mailto:hello@irsyads.com?subject={}&body={}",
        encode_mailto_component(&final_subject),
        encode_mailto_component(&body)
    )
}

/// Local email-draft composer rendered inside `InstitutionalPageView` for the contact page.
/// Composes a `mailto:hello@irsyads.com` draft on-device without calling any online API or storing input.
#[component]
fn ContactDraftComposer(locale: ReadSignal<Locale>) -> impl IntoView {
    let (name, set_name) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (topic, set_topic) = signal(None::<usize>);
    let (subject, set_subject) = signal(String::new());
    let (message, set_message) = signal(String::new());
    let (prepared_draft, set_prepared_draft) = signal(None::<String>);
    let message_field = NodeRef::<html::Textarea>::new();

    let copy = move || contact_copy(locale.get());
    let topic_label = move |selected: Option<usize>| {
        selected.and_then(|index| copy().topics.get(index).copied()).unwrap_or("")
    };

    let draft_href = Memo::new(move |_| {
        build_contact_mailto(
            locale.get(),
            &name.get(),
            &email.get(),
            topic_label(topic.get()),
            &subject.get(),
            &message.get(),
        )
    });
    let draft_ready = move || prepared_draft.with(|ready| draft_href.with(|href| ready.as_ref() == Some(href)));

    Effect::new(move |_| {
        if let Some(field) = message_field.get() {
            let only_whitespace = message.with(|value| !value.is_empty() && value.trim().is_empty());
            field.set_custom_validity(if only_whitespace { copy().message_required_notice } else { "" });
        }
    });

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let href = draft_href.get_untracked();
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(window) = web_sys::window() {
                let _ = window.location().set_href(&href);
            }
        }
        set_prepared_draft.set(Some(href));
    };

    view! {
        <section class="bk-contact-composer" aria-labelledby="bk-contact-form-title">
            <div class="bk-contact-composer-head">
                <h2 id="bk-contact-form-title" class="bk-section-title">
                    {move || copy().heading}
                </h2>
                <p class="bk-section-p">
                    {move || copy().intro}
                </p>
            </div>
            <form class="bk-contact-form" on:submit=on_submit>
                <div class="bk-form-row">
                    <label class="bk-field">
                        <span>{move || copy().name_label}</span>
                        <input
                            type="text"
                            name="name"
                            required
                            pattern=r".*\S.*"
                            autocomplete="name"
                            placeholder=move || copy().name_placeholder
                            prop:value=move || name.get()
                            on:input=move |ev| set_name.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="bk-field">
                        <span>{move || copy().email_label}</span>
                        <input
                            type="email"
                            name="email"
                            required
                            autocomplete="email"
                            dir="ltr"
                            placeholder=move || copy().email_placeholder
                            prop:value=move || email.get()
                            on:input=move |ev| set_email.set(event_target_value(&ev))
                        />
                    </label>
                </div>
                <div class="bk-form-row">
                    <label class="bk-field">
                        <span>{move || copy().topic_label}</span>
                        <select
                            name="topic"
                            prop:value=move || topic.get().map(|index| index.to_string()).unwrap_or_default()
                            on:change=move |ev| set_topic.set(event_target_value(&ev).parse().ok())
                        >
                            <option value="">
                                {move || copy().topic_placeholder}
                            </option>
                            {move || {
                                copy().topics.into_iter().enumerate()
                                    .map(|(index, label)| view! { <option value=index.to_string()>{label}</option> })
                                    .collect_view()
                            }}
                        </select>
                    </label>
                    <label class="bk-field">
                        <span>{move || copy().subject_label}</span>
                        <input
                            type="text"
                            name="subject"
                            placeholder=move || copy().subject_placeholder
                            prop:value=move || subject.get()
                            on:input=move |ev| set_subject.set(event_target_value(&ev))
                        />
                    </label>
                </div>
                <label class="bk-field">
                    <span>{move || copy().message_label}</span>
                    <textarea
                        name="message"
                        node_ref=message_field
                        rows="5"
                        required
                        placeholder=move || copy().message_placeholder
                        prop:value=move || message.get()
                        on:input=move |ev| set_message.set(event_target_value(&ev))
                    />
                </label>
                <div class="bk-form-actions">
                    <button type="submit" class="bk-btn">
                        <span>{move || copy().submit_label}</span>
                        <ArrowUpRightIcon />
                    </button>
                    {move || draft_ready().then(|| view! {
                        <a class="bk-link" href=move || draft_href.get()>
                            {move || copy().draft_open_link_label}
                        </a>
                    })}
                </div>
                {move || draft_ready().then(|| view! {
                    <p class="bk-form-status" role="status">
                        {move || copy().draft_ready_notice}
                    </p>
                })}
                <p class="bk-form-privacy">
                    {move || copy().local_only_note}
                </p>
            </form>
        </section>
    }
}

#[component]
fn NotFoundView(locale: ReadSignal<Locale>) -> impl IntoView {
    let copy = move || match locale.get() {
        Locale::EnGb => (
            "Page not found",
            "This page may have moved. Find your way back through the Irsyads homepage, or explore our services.",
            "Return home",
        ),
        Locale::Id => (
            "Halaman tidak ditemukan",
            "Halaman ini mungkin sudah berpindah. Kembali ke beranda Irsyads atau temukan tujuan Anda di daftar layanan.",
            "Kembali ke beranda",
        ),
        Locale::Ar => (
            "الصفحة غير موجودة",
            "ربما نُقلت هذه الصفحة. يمكنك العودة إلى الصفحة الرئيسية أو الاطّلاع على خدمات إرشاد.",
            "العودة إلى الرئيسية",
        ),
        Locale::Zh => (
            "找不到此页面",
            "此页面可能已迁移。您可以返回 Irsyads 首页，或浏览服务目录继续查找。",
            "返回首页",
        ),
    };
    view! {
        <section class="bk-sheet bk-not-found" data-status="404" aria-labelledby="not-found-title">
            <div class="bk-not-found-inner">
                <div class="bk-not-found-copy">
                    <p class="bk-error-code" dir="ltr">"404"</p>
                    <h1 id="not-found-title" class="bk-title">{move || copy().0}</h1>
                    <p class="bk-lead">{move || copy().1}</p>
                    <div class="bk-actions">
                        <A href=move || home_permalink(locale.get()).to_owned() attr:class="bk-btn">
                            <span>{move || copy().2}</span>
                        </A>
                        <A href=move || institutional_permalink("/services", locale.get()) attr:class="bk-link">
                            {move || header_labels(locale.get()).services}
                        </A>
                        <A href=move || institutional_permalink("/contact", locale.get()) attr:class="bk-link">
                            {move || header_labels(locale.get()).contact}
                        </A>
                    </div>
                </div>
                <div class="bk-not-found-art" aria-hidden="true">
                    <img src="/mascots/irsyads-wizard-owl.webp" alt="" width="720" height="658" />
                </div>
            </div>
        </section>
    }
}

/// Editorial institutional subpage matching `BerandaKlasik` typography and ornaments.
/// Single active renderer for all 12 canonical institutional routes (EN/ID) and 404 fallback.
#[component]
pub fn InstitutionalPageView(path: &'static str, locale: ReadSignal<Locale>) -> impl IntoView {
    let page = find_page(path);
    view! {
        <div class="bk bk-subpage" data-page-path=path>
            {match page {
                Some(content) => view! {
                    <section class="bk-sheet bk-subhero">
                        <div class="bk-subhero-inner">
                            <span class="bk-fleuron" aria-hidden="true"><i></i><b></b><i></i></span>
                            <p class="bk-eyebrow">{move || content.eyebrow(locale.get())}</p>
                            <h1 class="bk-title">{move || content.title(locale.get())}</h1>
                            <p class="bk-lead">{move || content.summary(locale.get())}</p>
                            {move || content.meta(locale.get()).map(|meta_text| view! {
                                <p class="bk-meta-badge">{meta_text}</p>
                            })}
                            <div class="bk-actions bk-about-actions">
                                {content.actions.iter().copied().map(|action| {
                                    let class_name = if action.primary { "bk-btn" } else { "bk-link" };
                                    if action.is_external() {
                                        let is_web = action.href.starts_with("http");
                                        view! {
                                            <a
                                                class=class_name
                                                href=action.href
                                                target=is_web.then_some("_blank")
                                                rel=is_web.then_some("noopener noreferrer")
                                            >
                                                <span>{move || content.action_label(action, locale.get())}</span>
                                                {action.primary.then(|| view! { <ArrowUpRightIcon /> })}
                                            </a>
                                        }
                                        .into_any()
                                    } else {
                                        view! {
                                            <A
                                                href=move || institutional_permalink(action.href, locale.get())
                                                attr:class=class_name
                                            >
                                                <span>{move || content.action_label(action, locale.get())}</span>
                                                {action.primary.then(|| view! { <ArrowUpRightIcon /> })}
                                            </A>
                                        }
                                        .into_any()
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    </section>
                    <section class="bk-sheet bk-subbody">
                        <div class="bk-subbody-inner">
                            <div class="bk-pillars">
                                {move || {
                                    content
                                        .highlights(locale.get())
                                        .into_iter()
                                        .enumerate()
                                        .map(|(idx, item)| {
                                            let num = format!("0{}", idx + 1);
                                            view! {
                                                <div class="bk-pillar">
                                                    <span class="bk-pillar-name">{num}</span>
                                                    <span class="bk-pillar-text">{item}</span>
                                                </div>
                                            }
                                        })
                                        .collect_view()
                                }}
                            </div>

                            {content.table.map(|table| view! {
                                <div class="bk-table-block">
                                    <h2 class="bk-section-title">{move || table.title(locale.get())}</h2>
                                    <div class="bk-table-wrap">
                                        <table class="bk-table">
                                            <thead>
                                                <tr>
                                                    {move || {
                                                        let headers = table.headers(locale.get());
                                                        headers
                                                            .into_iter()
                                                            .map(|col| view! { <th scope="col">{col}</th> })
                                                            .collect_view()
                                                    }}
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {move || {
                                                    table
                                                        .rows(locale.get())
                                                        .iter()
                                                        .map(|row| view! {
                                                            <tr>
                                                                <th scope="row">{row[0]}</th>
                                                                <td>{row[1]}</td>
                                                                <td class="bk-table-price">{row[2]}</td>
                                                            </tr>
                                                        })
                                                        .collect_view()
                                                }}
                                            </tbody>
                                        </table>
                                    </div>
                                    <p class="bk-table-note">{move || table.note(locale.get())}</p>
                                </div>
                            })}

                            {(!content.sections.is_empty()).then(|| view! {
                                <div class="bk-sections">
                                    {move || content.sections_for(locale.get()).map(|section| view! {
                                        <article class="bk-section">
                                            <h2 class="bk-section-title">{section.title}</h2>
                                            {section.paragraphs.iter().copied().map(|paragraph| view! {
                                                <p class="bk-section-p">{paragraph}</p>
                                            }).collect_view()}
                                            {(!section.items.is_empty()).then(|| view! {
                                                <ul class="bk-section-list">
                                                    {section.items.iter().copied().map(|item| view! {
                                                        <li>{item}</li>
                                                    }).collect_view()}
                                                </ul>
                                            })}
                                        </article>
                                    }).collect_view()}
                                </div>
                            })}

                            {content.show_contact_composer.then(|| view! {
                                <ContactDraftComposer locale=locale />
                            })}

                            {content.show_ecosystem_directory.then(|| view! {
                                <div class="bk-sub-directory">
                                    <h2 class="bk-section-title">
                                        {move || if locale.get() == Locale::Id { "Direktori Ekosistem" } else { "Ecosystem Directory" }}
                                    </h2>
                                    <div class="ir-grid">
                                        {move || {
                                            let loc = locale.get();
                                            ECOSYSTEM_DIRECTORY
                                                .into_iter()
                                                .map(|entry| {
                                                    let host = entry.service.hostname();
                                                    let href = format!("https://{host}");
                                                    view! {
                                                        <ServiceCard
                                                            host=host
                                                            title=entry.title
                                                            description=entry.description(loc)
                                                            href=href
                                                        />
                                                    }
                                                })
                                                .collect_view()
                                        }}
                                    </div>
                                </div>
                            })}

                            {move || content.note(locale.get()).map(|note_text| view! {
                                <aside class="bk-note">
                                    {content.note_title(locale.get()).map(|title| view! {
                                        <h2 class="bk-section-title">{title}</h2>
                                    })}
                                    <p>{note_text}</p>
                                    <div class="bk-note-links">
                                        <a class="bk-link" href="mailto:hello@irsyads.com" dir="ltr">"hello@irsyads.com"</a>
                                        <A href=move || home_permalink(locale.get()).to_string() attr:class="bk-link">
                                            {move || match locale.get() {
                                                Locale::EnGb => "Back to Home",
                                                Locale::Id => "Kembali ke Beranda",
                                                Locale::Ar => "العودة إلى الصفحة الرئيسية",
                                                Locale::Zh => "返回首页",
                                            }}
                                        </A>
                                    </div>
                                </aside>
                            })}
                        </div>
                    </section>
                }
                .into_any(),
                None => view! { <NotFoundView locale=locale /> }
                .into_any(),
            }}
        </div>
    }
}

/// Localized footer column labels across EN / ID / AR / ZH.
#[derive(Clone, Copy)]
struct FooterLabels {
    col_institution: &'static str,
    col_platforms: &'static str,
    col_legal: &'static str,
    about: &'static str,
    vision: &'static str,
    governance: &'static str,
    leadership: &'static str,
    partnerships: &'static str,
    news: &'static str,
    careers: &'static str,
    portfolio: &'static str,
    contact: &'static str,
    privacy: &'static str,
    terms: &'static str,
    whatsapp_biz: &'static str,
    social_nav: &'static str,
    academy: &'static str,
    exam: &'static str,
    research: &'static str,
    press: &'static str,
    library: &'static str,
    tools: &'static str,
    verify: &'static str,
}

const fn footer_labels(locale: Locale) -> FooterLabels {
    match locale {
        Locale::Id => FooterLabels {
            col_institution: "Institusi",
            col_platforms: "Platform",
            col_legal: "Identitas & Legal",
            about: "Tentang",
            vision: "Visi & Misi",
            governance: "Tata Kelola",
            leadership: "Kepemimpinan",
            partnerships: "Kemitraan",
            news: "Berita",
            careers: "Karier",
            portfolio: "Profil Pendiri",
            contact: "Kontak",
            privacy: "Kebijakan Privasi",
            terms: "Ketentuan Layanan",
            whatsapp_biz: "WhatsApp Business",
            social_nav: "Media sosial",
            academy: "Akademi",
            exam: "Ujian",
            research: "Riset",
            press: "Penerbitan",
            library: "Pustaka",
            tools: "Alat Digital",
            verify: "Verifikasi",
        },
        Locale::Ar => FooterLabels {
            col_institution: "المؤسسة",
            col_platforms: "المنصات",
            col_legal: "الهوية والشؤون القانونية",
            about: "عن Irsyads",
            vision: "الرؤية والرسالة",
            governance: "الحوكمة",
            leadership: "القيادة",
            partnerships: "الشراكات",
            news: "الأخبار",
            careers: "الوظائف",
            portfolio: "ملف المؤسس",
            contact: "تواصل",
            privacy: "سياسة الخصوصية",
            terms: "شروط الخدمة",
            whatsapp_biz: "واتساب للأعمال",
            social_nav: "وسائل التواصل",
            academy: "الأكاديمية",
            exam: "الاختبارات",
            research: "الأبحاث",
            press: "النشر العلمي",
            library: "المكتبة",
            tools: "الأدوات الرقمية",
            verify: "التحقق",
        },
        Locale::Zh => FooterLabels {
            col_institution: "机构",
            col_platforms: "平台",
            col_legal: "身份与法律",
            about: "关于",
            vision: "愿景与使命",
            governance: "治理",
            leadership: "领导层",
            partnerships: "合作",
            news: "新闻",
            careers: "招聘",
            portfolio: "创始人简介",
            contact: "联系",
            privacy: "隐私政策",
            terms: "服务条款",
            whatsapp_biz: "WhatsApp 商务",
            social_nav: "社交媒体",
            academy: "学院",
            exam: "考试平台",
            research: "研究",
            press: "学术出版",
            library: "图书馆",
            tools: "数字工具",
            verify: "证书验证",
        },
        Locale::EnGb => FooterLabels {
            col_institution: "Institution",
            col_platforms: "Platforms",
            col_legal: "Identity & Legal",
            about: "About",
            vision: "Vision & Mission",
            governance: "Governance",
            leadership: "Leadership",
            partnerships: "Partnerships",
            news: "News",
            careers: "Careers",
            portfolio: "Founder Portfolio",
            contact: "Contact",
            privacy: "Privacy Policy",
            terms: "Terms of Service",
            whatsapp_biz: "WhatsApp Business",
            social_nav: "Social media",
            academy: "Academy",
            exam: "Exam",
            research: "Research",
            press: "Press",
            library: "Library",
            tools: "Tools",
            verify: "Verify",
        },
    }
}

/// Faithful port of `KakiPrisma.astro` + Swiss 4-column `Footer.astro`.
#[component]
pub fn Footer(locale: ReadSignal<Locale>) -> impl IntoView {
    view! {
        <footer class="site-footer">
            <div class="kaki-container">
                <section class="prisma" aria-labelledby="footer-invitation-title">
                    <div class="isi">
                        <p class="eyebrow">{move || home_copy(locale.get()).prisma_eyebrow}</p>
                        <h2 id="footer-invitation-title">{move || home_copy(locale.get()).prisma_title}</h2>
                        <p class="uraian">{move || home_copy(locale.get()).prisma_desc}</p>
                        <div class="aksi">
                            <A href=move || institutional_permalink("/contact", locale.get()) attr:class="utama">
                                <span>{move || home_copy(locale.get()).prisma_primary}</span>
                                <ArrowRightIcon />
                            </A>
                            <a href=format!("https://{}", Service::Library.hostname()) class="kedua">
                                <span>{move || home_copy(locale.get()).prisma_secondary}</span>
                                <ArrowUpRightIcon />
                            </a>
                        </div>
                    </div>
                    <div class="visual" aria-hidden="true">
                        <LogoMark class="seni tampak" />
                    </div>
                </section>

                <div class="kaki-grid">
                    <div class="kaki-brand">
                        <div class="kaki-merek">
                            <A href=move || home_permalink(locale.get()).to_string() attr:class="kaki-signature">
                                <LogoMark class="kaki-logo" />
                                <span dir="ltr">"irsyads"</span>
                            </A>
                            <p class="kaki-jargon" dir="ltr" lang="en">{TAGLINE}</p>
                        </div>
                        <p class="kaki-tagline">{move || home_copy(locale.get()).footer_headline}</p>
                        <address class="kaki-contact">
                            <a href="mailto:hello@irsyads.com" dir="ltr">"hello@irsyads.com"</a>
                            <a href="https://wa.me/6285798887027" target="_blank" rel="noopener noreferrer">
                                <span dir="ltr">"+62 857-9888-7027"</span>
                                <small>{move || footer_labels(locale.get()).whatsapp_biz}</small>
                            </a>
                        </address>
                        <ul class="kaki-sosial" aria-label=move || footer_labels(locale.get()).social_nav>
                            <li>
                                <a href="https://instagram.com/irsyads.official/links" target="_blank" rel="noopener noreferrer" aria-label="Instagram · @irsyads.official">
                                    <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
                                        <rect x="3" y="3" width="18" height="18" rx="5" stroke="currentColor" stroke-width="1.8" fill="none" />
                                        <circle cx="12" cy="12" r="4" stroke="currentColor" stroke-width="1.8" fill="none" />
                                        <circle cx="17.2" cy="6.8" r="1.1" fill="currentColor" />
                                    </svg>
                                </a>
                            </li>
                            <li>
                                <a href="https://www.tiktok.com/@irsyads.official" target="_blank" rel="noopener noreferrer" aria-label="TikTok · @irsyads.official">
                                    <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
                                        <path d="M14 3v11.5a3.5 3.5 0 1 1-3.5-3.5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none" />
                                        <path d="M14 3c.4 2.6 2.2 4.3 5 4.5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" fill="none" />
                                    </svg>
                                </a>
                            </li>
                            <li>
                                <a href="https://www.lemon8-app.com/@irsyads.official" target="_blank" rel="noopener noreferrer" aria-label="Lemon8 · @irsyads.official">
                                    <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
                                        <path d="M12 4.5c4.4 0 7.5 3.3 7.5 7.5S16.4 19.5 12 19.5 4.5 16.2 4.5 12 7.6 4.5 12 4.5Z" stroke="currentColor" stroke-width="1.8" fill="none" />
                                        <path d="M12 4.5c.3-1 1.1-1.7 2.2-1.9M9.5 12h5M12 9.5v5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" fill="none" />
                                    </svg>
                                </a>
                            </li>
                            <li>
                                <a href="https://whatsapp.com/channel/0029Vb8fQ8qA89MhDnwbTS3f" target="_blank" rel="noopener noreferrer" aria-label="WhatsApp Channel">
                                    <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
                                        <path d="M20.5 11.6a8.5 8.5 0 0 1-12.4 7.5L3.5 20.5l1.5-4.5a8.5 8.5 0 1 1 15.5-4.4Z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" fill="none" />
                                        <path d="M9.2 9.1c.3-.6.6-.6.9-.6h.5c.2 0 .4 0 .6.5l.7 1.7c.1.2 0 .4-.1.5l-.4.5c-.1.2-.2.3 0 .6a6 6 0 0 0 2.7 2.3c.3.1.4 0 .6-.1l.5-.6c.2-.2.3-.2.6-.1l1.6.8c.3.1.4.3.4.5v.5c-.1.4-.5.9-1 1.1-.4.2-1 .3-3-.6a10 10 0 0 1-4-3.6c-.9-1.4-.9-2.3-.9-2.7 0-.3.2-.6.3-.7Z" fill="currentColor" />
                                    </svg>
                                </a>
                            </li>
                            <li>
                                <a href="https://www.threads.net/@irsyads.official" target="_blank" rel="noopener noreferrer" aria-label="Threads · @irsyads.official">
                                    <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
                                        <path d="M16.5 11.4c-.2-3.1-2-4.6-4.6-4.6-2.2 0-3.7 1-4.3 2.6M12 21c-4.6 0-7.4-2.9-7.4-9S7.4 3 12 3c4 0 6.6 2.1 7.2 5.6M9 14.6c0 1.4 1.2 2.3 2.9 2.3 2.3 0 3.6-1.4 3.6-4.3 0-.6 0-1.1-.1-1.5-1-.4-2.2-.6-3.3-.6-2 0-3.1.8-3.1 2.1" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" />
                                    </svg>
                                </a>
                            </li>
                            <li>
                                <a href="https://www.facebook.com/share/1GQEXTeEsi/" target="_blank" rel="noopener noreferrer" aria-label="Facebook · irsyads.com">
                                    <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
                                        <rect x="3" y="3" width="18" height="18" rx="4" stroke="currentColor" stroke-width="1.8" fill="none" />
                                        <path d="M15 8.2h-1.4c-.9 0-1.4.5-1.4 1.4v1.6H15l-.4 2.6h-2.4V21" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" />
                                    </svg>
                                </a>
                            </li>
                            <li>
                                <a href="https://github.com/irsyadskhoeir" target="_blank" rel="noopener noreferrer" aria-label="GitHub">
                                    <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
                                        <path d="M9.3 20.4c-3.5 1-3.5-1.8-4.9-2.2m9.8 4v-3.4c0-.9.1-1.3-.4-1.8 2.3-.3 4.6-1.1 4.6-5a3.9 3.9 0 0 0-1.1-2.7 3.6 3.6 0 0 0-.1-2.7s-.9-.3-2.9 1.1a10 10 0 0 0-5.2 0C7.1 6.3 6.2 6.6 6.2 6.6a3.6 3.6 0 0 0-.1 2.7A3.9 3.9 0 0 0 5 12c0 3.9 2.3 4.7 4.6 5-.3.3-.4.7-.4 1.2v3.9" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" />
                                    </svg>
                                </a>
                            </li>
                            <li>
                                <a href="https://linkedin.com/in/irsyadskhoeir" target="_blank" rel="noopener noreferrer" aria-label="LinkedIn">
                                    <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
                                        <rect x="3" y="3" width="18" height="18" rx="3" stroke="currentColor" stroke-width="1.8" fill="none" />
                                        <circle cx="7.6" cy="8" r="1.1" fill="currentColor" />
                                        <path d="M7.6 11v6M11.5 17v-4.2a2.1 2.1 0 0 1 4.2 0V17M11.5 11v6" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" fill="none" />
                                    </svg>
                                </a>
                            </li>
                        </ul>
                    </div>

                    <nav class="kaki-column" aria-label=move || footer_labels(locale.get()).col_institution>
                        <h2>{move || footer_labels(locale.get()).col_institution}</h2>
                        <ul>
                            <li><A href=move || institutional_permalink("/about", locale.get())>{move || footer_labels(locale.get()).about}</A></li>
                            <li><A href=move || institutional_permalink("/vision", locale.get())>{move || footer_labels(locale.get()).vision}</A></li>
                            <li><A href=move || institutional_permalink("/governance", locale.get())>{move || footer_labels(locale.get()).governance}</A></li>
                            <li><A href=move || institutional_permalink("/leadership", locale.get())>{move || footer_labels(locale.get()).leadership}</A></li>
                            <li><A href=move || institutional_permalink("/programmes", locale.get())>{move || header_labels(locale.get()).programmes}</A></li>
                            <li><A href=move || institutional_permalink("/services", locale.get())>{move || header_labels(locale.get()).services}</A></li>
                            <li><A href=move || institutional_permalink("/partnerships", locale.get())>{move || footer_labels(locale.get()).partnerships}</A></li>
                            <li><A href=move || institutional_permalink("/news", locale.get())>{move || footer_labels(locale.get()).news}</A></li>
                            <li><A href=move || institutional_permalink("/careers", locale.get())>{move || footer_labels(locale.get()).careers}</A></li>
                        </ul>
                    </nav>

                    <nav class="kaki-column" aria-label=move || footer_labels(locale.get()).col_platforms>
                        <h2>{move || footer_labels(locale.get()).col_platforms}</h2>
                        <ul>
                            <li><a href=format!("https://{}", Service::Academy.hostname())>{move || footer_labels(locale.get()).academy}</a></li>
                            <li><a href=format!("https://{}", Service::Exam.hostname())>{move || footer_labels(locale.get()).exam}</a></li>
                            <li><a href=format!("https://{}", Service::Research.hostname())>{move || footer_labels(locale.get()).research}</a></li>
                            <li><a href=format!("https://{}", Service::Press.hostname())>{move || footer_labels(locale.get()).press}</a></li>
                            <li><a href=format!("https://{}", Service::Library.hostname())>{move || footer_labels(locale.get()).library}</a></li>
                            <li><a href=format!("https://{}", Service::Tools.hostname())>{move || footer_labels(locale.get()).tools}</a></li>
                            <li><a href=format!("https://{}", Service::Verify.hostname())>{move || footer_labels(locale.get()).verify}</a></li>
                        </ul>
                    </nav>

                    <nav class="kaki-column" aria-label=move || footer_labels(locale.get()).col_legal>
                        <h2>{move || footer_labels(locale.get()).col_legal}</h2>
                        <ul>
                            <li><a href=format!("https://{}", Service::Id.hostname())>"IRSYADS ID"</a></li>
                            <li><a href=format!("https://{}", Service::Portfolio.hostname())>{move || footer_labels(locale.get()).portfolio}</a></li>
                            <li><A href=move || institutional_permalink("/contact", locale.get())>{move || footer_labels(locale.get()).contact}</A></li>
                            <li><A href=move || institutional_permalink("/privacy", locale.get())>{move || footer_labels(locale.get()).privacy}</A></li>
                            <li><A href=move || institutional_permalink("/terms", locale.get())>{move || footer_labels(locale.get()).terms}</A></li>
                        </ul>
                    </nav>
                </div>

                <div class="kaki-bottom">
                    <p>"© 2026 IRSYADS · irsyads.com · Inquire. Articulate. Empower."</p>
                    <p dir="ltr">"Bandung, Indonesia"</p>
                </div>
            </div>
        </footer>
    }
}
