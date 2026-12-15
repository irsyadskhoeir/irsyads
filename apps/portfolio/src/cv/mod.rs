//! Five CV formats across four languages (EN/ID/AR/ZH) + Offline QR panel control.

pub(crate) use crate::portfolio::HomeLocale;

pub(crate) mod documents;

#[cfg(target_arch = "wasm32")]
pub(crate) mod browser;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CvFormat {
    Academic,
    Resume,
    Formal,
    Professional,
    Minimalist,
}

pub struct CvPage {
    pub title: &'static str,
    pub description: &'static str,
    pub canonical: &'static str,
    pub stylesheet: &'static str,
    pub markup: &'static str,
    pub noindex: bool,
}

#[must_use]
pub fn page(locale: HomeLocale, format: CvFormat) -> Option<CvPage> {
    documents::page(locale, format)
}

/// Injects the interactive `Lihat QR` / `View QR` panel and language switcher into Minimalist CV.
/// Preserves `?qr=1#cv-qr` when switching languages while the QR panel is open.
#[must_use]
#[cfg(not(feature = "staging"))]
pub fn with_qr_control(locale: HomeLocale, html: &str, qr_open: bool) -> String {
    use crate::verify_qr;

    let label = locale.select(["View QR", "Lihat QR", "عرض رمز QR", "查看二维码"]);
    let verify_link_label = locale.select([
        "Open Verify Offline",
        "Buka Verify Offline",
        "افتح التحقق المحلي",
        "打开离线验证",
    ]);
    let verify_code = locale.select([
        "MIN-EN-20261210",
        "MIN-ID-20261210",
        "MIN-AR-20261210",
        "MIN-ZH-20261210",
    ]);
    let origin = crate::qr::runtime_origin();
    let is_lan = origin
        .as_deref()
        .is_some_and(|o| !crate::qr::is_loopback_origin(o));
    let hint = if is_lan {
        locale.select([
            "Scan with a phone on the same Wi-Fi to open Verify Offline for this edition. Legacy Wi-Fi LAN edition on port 3003 remains separate.",
            "Pindai dengan HP di Wi-Fi yang sama untuk membuka Verify Offline edisi ini. Edisi Wi-Fi LAN lama pada port 3003 tetap terpisah.",
            "امسح الرمز بهاتف على شبكة Wi-Fi نفسها لفتح التحقق المحلي لهذا الإصدار. يظل إصدار LAN القديم على المنفذ 3003 منفصلاً.",
            "使用同一 Wi-Fi 下的手机扫码即可打开此版本的离线验证。3003 端口的旧版 Wi-Fi LAN 保持独立。",
        ])
    } else {
        locale.select([
            "Local QR (127.0.0.1) for Verify Offline on this computer. For phone scanning over Wi-Fi, use the Wi-Fi LAN address on port 4401 or the legacy LAN preview (127.0.0.1 on a phone points to the phone itself).",
            "QR lokal (127.0.0.1) untuk Verify Offline di komputer ini. Untuk pemindaian Wi-Fi dari HP, buka lewat alamat Wi-Fi LAN port 4401 atau preview LAN lama karena 127.0.0.1 di HP mengarah ke HP itu sendiri.",
            "رمز QR محلي (127.0.0.1) للتحقق المحلي على هذا الحاسوب. للمسح عبر Wi-Fi من الهاتف افتح عنوان LAN على المنفذ 4401 أو معاينة LAN القديمة لأن 127.0.0.1 على الهاتف يشير إلى الهاتف نفسه.",
            "本地二维码 (127.0.0.1) 供本机打开离线验证。如需手机通过 Wi-Fi 扫码，请访问 4401 端口的 Wi-Fi LAN 地址或旧版 LAN 预览，因为手机上的 127.0.0.1 指向手机自身。",
        ])
    };
    let static_svg = locale.select([verify_qr::EN, verify_qr::ID, verify_qr::AR, verify_qr::ZH]);
    let svg = origin
        .as_deref()
        .and_then(|o| crate::qr::encode_svg(&format!("{o}/verify/offline/{verify_code}")))
        .unwrap_or_else(|| static_svg.to_owned());
    let open = if qr_open { " open" } else { "" };
    let control = format!(
        r#"<details id="cv-qr" class="cvm-qr"{open}>
            <summary>{label}</summary>
            <div class="cvm-qr-panel">
                <div class="cvm-qr-code" role="img" aria-label="Irsyads Verify Offline QR">{svg}</div>
                <p>{hint}</p>
                <p><a href="/verify/offline/{verify_code}">{verify_link_label}</a></p>
            </div>
        </details>"#
    );
    html.replacen("<!--offline-qr-->", &control, 1)
        .replacen("<!--wifi-cv-languages-->", &wifi_language_links(locale), 1)
}

#[cfg(not(feature = "staging"))]
fn wifi_language_links(locale: HomeLocale) -> String {
    let label = locale.select(["CV language", "Bahasa CV", "لغة السيرة الذاتية", "简历语言"]);
    let links = [
        (HomeLocale::Id, "Indonesia", "/id/cv/minimalis"),
        (HomeLocale::En, "English", "/cv/minimalis"),
        (HomeLocale::Ar, "العربية", "/ar/cv/minimalis"),
        (HomeLocale::Zh, "中文", "/zh/cv/minimalis"),
    ]
    .map(|(language, text, href)| {
        let code = language.code();
        let current = if language == locale {
            r#" aria-current="page""#
        } else {
            ""
        };
        format!(
            r#"<a href="{href}" lang="{code}" hreflang="{code}" data-qr-state="closed"{current}>{text}</a>
               <a href="{href}?qr=1#cv-qr" lang="{code}" hreflang="{code}" data-qr-state="open"{current}>{text}</a>"#
        )
    })
    .join("");
    format!(r#"<nav class="cvm-languages" aria-label="{label}">{links}</nav>"#)
}
