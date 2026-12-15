//! `portfolio.irsyads.com` — Personal Academic Portfolio, 4-Language CV (5 Formats), and Verify Offline.

macro_rules! portfolio_content {
    ($source:literal) => {{
        #[cfg(feature = "staging")]
        { include_str!(concat!(env!("OUT_DIR"), "/public-content/", $source)) }
        #[cfg(not(feature = "staging"))]
        { include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/", $source)) }
    }};
}

pub mod about;
pub mod cv;
#[cfg(target_arch = "wasm32")]
pub mod mascot;
pub mod portfolio;
#[cfg(not(feature = "staging"))]
pub mod qr;
pub mod routes;
#[cfg(not(feature = "staging"))]
pub mod sha256;
#[cfg(not(feature = "staging"))]
pub mod verify_offline;
#[cfg(not(feature = "staging"))]
pub mod verify_qr;

pub use routes::App;

#[cfg(all(feature = "staging", target_arch = "wasm32"))]
pub fn activate_print_document() {
    cv::browser::standalone_print();
}

#[cfg(test)]
mod tests {
    use crate::about;
    use crate::cv::{self, CvFormat};
    use crate::portfolio::HomeLocale;
    #[cfg(not(feature = "staging"))]
    use {crate::sha256::sha256_hex, crate::verify_offline, std::path::Path};

    #[test]
    fn all_four_about_locales_exist() {
        for loc in [HomeLocale::En, HomeLocale::Id, HomeLocale::Ar, HomeLocale::Zh] {
            let content = about::content(loc);
            assert!(!content.title.is_empty());
            assert!(!content.html.is_empty());
        }
    }

    #[test]
    fn all_twenty_cv_pages_exist_and_minimalist_embeds_qr_control() {
        let formats = [
            CvFormat::Academic,
            CvFormat::Resume,
            CvFormat::Formal,
            CvFormat::Professional,
            CvFormat::Minimalist,
        ];
        for loc in [HomeLocale::En, HomeLocale::Id, HomeLocale::Ar, HomeLocale::Zh] {
            for fmt in formats {
                let page = cv::page(loc, fmt).expect("CV page missing");
                assert!(!page.markup.is_empty());
                assert!(!page.stylesheet.is_empty());
                #[cfg(not(feature = "staging"))]
                if fmt == CvFormat::Minimalist {
                    let rendered = cv::with_qr_control(loc, page.markup, true);
                    let code = loc.select([
                        "MIN-EN-20261210",
                        "MIN-ID-20261210",
                        "MIN-AR-20261210",
                        "MIN-ZH-20261210",
                    ]);
                    let rec = verify_offline::find_record(code).expect("offline record missing");
                    assert!(rendered.contains(r#"id="cv-qr" class="cvm-qr" open"#));
                    assert!(rendered.contains("?qr=1#cv-qr"));
                    assert!(rendered.contains(&format!("/verify/offline/{}", rec.code)));
                    assert!(rendered.contains(&rec.pdf_href()));
                    assert!(!rendered.contains("Verify-LAN"));
                    assert!(!rendered.contains("-20261210-LAN"));
                }
            }
        }
    }

    #[test]
    #[cfg(not(feature = "staging"))]
    fn all_four_registered_offline_pdfs_match_exact_sha256_and_no_lan_assets_exist() {
        let records = verify_offline::records();
        assert_eq!(records.len(), 4, "expected 4 offline PDF editions only (no LAN records in repo)");
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let cv_dir = manifest_dir.join("public").join("cv");
        for entry in std::fs::read_dir(&cv_dir).expect("read public/cv") {
            let name = entry.expect("dir entry").file_name().to_string_lossy().into_owned();
            assert!(
                !name.contains("Verify-LAN"),
                "LAN PDF must not be stored in published source/assets: {name}"
            );
        }
        for rec in records {
            assert!(!rec.lan, "LAN record must not be bundled in verify-offline.json: {}", rec.code);
            let pdf_path = cv_dir.join(&rec.file);
            let bytes = std::fs::read(&pdf_path)
                .unwrap_or_else(|e| panic!("missing registered PDF {}: {e}", pdf_path.display()));
            let actual = sha256_hex(&bytes);
            assert_eq!(
                actual, rec.sha256,
                "SHA-256 mismatch for {} ({})",
                rec.code, rec.file
            );
        }
        // Verify QR SVGs are local V4 (viewBox 0 0 41 41) Verify Offline QRs, not pilot LAN V5 (45x45).
        for (label, svg) in [
            ("EN", crate::verify_qr::EN),
            ("ID", crate::verify_qr::ID),
            ("AR", crate::verify_qr::AR),
            ("ZH", crate::verify_qr::ZH),
        ] {
            assert!(svg.contains(r#"viewBox="0 0 41 41""#), "unexpected QR viewBox for {label}");
        }
    }
}
