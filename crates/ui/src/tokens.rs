//! Canonical IRSYADS Brand Mandate colour palette and stylesheet tokens.

/// Primary institutional tagline.
pub const TAGLINE: &str = "Inquire · Articulate · Empower";

/// Brand mandate palette (27 October 2026).
pub mod palette {
    pub const IVORY: &str = "#F3EDE2";
    pub const NAVY: &str = "#0B1D35";
    pub const ACADEMIC_BLUE: &str = "#376A9B";
    pub const BEIGE: &str = "#D9CCB9";
    pub const SLATE: &str = "#586574";
    pub const DUSKY_BLUE: &str = "#5B7FA8";
    pub const POWDER_BLUE: &str = "#8FB3D9";
}

/// Complete IRSYADS Design System stylesheet embedded at compile time.
pub const DESIGN_SYSTEM_CSS: &str = include_str!("../../../design/tokens/irsyads.css");
