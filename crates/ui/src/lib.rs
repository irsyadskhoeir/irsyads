//! Shared IRSYADS Design System and Leptos UI primitives.

pub mod brand;
pub mod tokens;

pub use brand::{LogoMark, LOGO_PATHS, LOGO_VIEWBOX};
pub use tokens::{palette, DESIGN_SYSTEM_CSS, TAGLINE};

use leptos::prelude::*;

/// Standard container wrapper.
#[component]
pub fn Container(children: Children) -> impl IntoView {
    view! {
        <div class="ir-container">
            {children()}
        </div>
    }
}

/// Reusable ecosystem service card linking to an active IRSYADS hostname.
#[component]
pub fn ServiceCard(
    host: &'static str,
    title: &'static str,
    description: &'static str,
    href: String,
) -> impl IntoView {
    view! {
        <a class="ir-card" href=href>
            <span class="ir-card-host">{host}</span>
            <h3 class="ir-card-title">{title}</h3>
            <p class="ir-card-desc">{description}</p>
        </a>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brand_palette_matches_mandate() {
        assert_eq!(palette::IVORY, "#F3EDE2");
        assert_eq!(palette::NAVY, "#0B1D35");
        assert_eq!(palette::ACADEMIC_BLUE, "#376A9B");
        assert_eq!(palette::BEIGE, "#D9CCB9");
        assert_eq!(palette::SLATE, "#586574");
    }

    #[test]
    fn design_system_css_contains_light_and_dark_themes() {
        assert!(DESIGN_SYSTEM_CSS.contains("--brand-ivory: #f3ede2;"));
        assert!(DESIGN_SYSTEM_CSS.contains("[data-theme=\"dark\"]"));
        assert_eq!(LOGO_PATHS.len(), 3);
    }
}
