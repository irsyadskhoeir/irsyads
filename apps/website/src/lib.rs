//! `irsyads.com` — Official IRSYADS Institutional Website (Rust + Leptos + WASM).

pub mod domain;
pub mod http;
pub mod presentation;
pub mod routes;

pub use routes::App;

#[cfg(test)]
mod tests {
    use crate::domain::{find_page, INSTITUTIONAL_PAGES};
    use irsyads_core::Locale;

    #[test]
    fn all_twelve_institutional_routes_are_registered_with_bilingual_content() {
        assert_eq!(INSTITUTIONAL_PAGES.len(), 12);
        for required in [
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
            let page = find_page(required).unwrap_or_else(|| panic!("missing route {required}"));
            for locale in [Locale::EnGb, Locale::Id] {
                assert!(!page.title(locale).trim().is_empty(), "empty title for {required}");
                assert!(!page.summary(locale).trim().is_empty(), "empty summary for {required}");
                assert!(!page.sections.is_empty(), "missing sections for {required}");
                assert!(!page.actions.is_empty(), "missing actions for {required}");
            }
        }
    }

    #[test]
    fn legal_and_services_pages_preserve_source_substance() {
        let privacy = find_page("/privacy").expect("privacy page");
        assert_eq!(privacy.sections.len(), 10);
        assert!(privacy.meta(Locale::EnGb).unwrap().contains("4 September 2026"));

        let terms = find_page("/terms").expect("terms page");
        assert_eq!(terms.sections.len(), 13);
        assert!(terms.meta(Locale::EnGb).unwrap().contains("2909260082357"));
        assert!(terms.meta(Locale::Id).unwrap().contains("1 Oktober 2026"));

        let services = find_page("/services").expect("services page");
        let table = services.table.expect("services pricing table");
        assert_eq!(table.rows(Locale::EnGb).len(), 6);
        assert_eq!(table.rows(Locale::Id).len(), 6);
        assert!(services.show_ecosystem_directory);

        let contact = find_page("/contact").expect("contact page");
        assert!(contact.show_contact_composer);
    }

    #[test]
    fn contact_mailto_composer_builds_encoded_local_draft() {
        use crate::presentation::build_contact_mailto;

        let url_id = build_contact_mailto(
            Locale::Id,
            "Siti Rahma",
            "siti@example.org",
            "Kemitraan Institusi",
            "Diskusi Academy",
            "Halo, kami ingin berdiskusi.",
        );
        assert!(url_id.starts_with("mailto:hello@irsyads.com?subject="));
        assert!(url_id.contains("Diskusi%20Academy"));
        assert!(url_id.contains("Nama%3A%20Siti%20Rahma"));
        assert!(url_id.contains("Topik%3A%20Kemitraan%20Institusi"));

        let url_en = build_contact_mailto(
            Locale::EnGb,
            "Alex",
            "alex@example.org",
            "",
            "",
            "Hello IRSYADS\nSecond line\r\nThird line",
        );
        assert!(url_en.contains("Institutional%20Enquiry"));
        assert!(url_en.ends_with("Message%3A%0D%0AHello%20IRSYADS%0D%0ASecond%20line%0D%0AThird%20line"));

        let multiline = build_contact_mailto(Locale::EnGb, "Alex", "alex@example.org", "", "Partnership\r\nMeeting", "Hello");
        assert!(multiline.starts_with("mailto:hello@irsyads.com?subject=Partnership%20Meeting&body="));
    }

    #[test]
    fn contact_and_privacy_use_arabic_and_mandarin_copy() {
        let privacy = find_page("/privacy").expect("privacy page");
        let contact = find_page("/contact").expect("contact page");
        for (locale, contact_title, subject) in [
            (Locale::Ar, "التواصل المؤسسي", "%D8%A7%D8%B3%D8%AA%D9%81%D8%B3%D8%A7%D8%B1"),
            (Locale::Zh, "机构联系", "%E6%9C%BA%E6%9E%84%E5%92%A8%E8%AF%A2"),
        ] {
            assert_eq!(contact.title(locale), contact_title);
            assert_eq!(contact.sections_for(locale).count(), 3);
            assert_eq!(privacy.sections_for(locale).count(), 10);
            assert!(privacy.note_title(locale).is_some());
            let draft = crate::presentation::build_contact_mailto(locale, "", "", "", "", "a&b");
            assert!(draft.starts_with(&format!("mailto:hello@irsyads.com?subject={subject}")));
            assert!(draft.ends_with("a%26b"));
        }
    }
}
