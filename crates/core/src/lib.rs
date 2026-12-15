//! Core domain primitives shared across the IRSYADS Rust & WebAssembly ecosystem.

/// Canonical primary domain for IRSYADS.
pub const PRIMARY_DOMAIN: &str = "irsyads.com";

/// Supported interface locales across the IRSYADS ecosystem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    /// International English (British English standard for institutional content).
    EnGb,
    /// Standard Indonesian (Bahasa Indonesia baku).
    Id,
    /// Arabic (right-to-left).
    Ar,
    /// Chinese.
    Zh,
}

impl Locale {
    /// Returns the BCP-47 language tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::EnGb => "en-GB",
            Self::Id => "id",
            Self::Ar => "ar",
            Self::Zh => "zh",
        }
    }

    /// Returns `true` when the locale renders right-to-left.
    #[must_use]
    pub const fn is_rtl(self) -> bool {
        matches!(self, Self::Ar)
    }
}

/// Active functional services in the IRSYADS v1.0.0 architecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Service {
    Website,
    Portfolio,
    Academy,
    Exam,
    Research,
    Press,
    Library,
    Tools,
    Id,
    Wallet,
    Media,
    Admin,
    Verify,
    Api,
}

impl Service {
    /// All 14 active functional services (excluding the `www` canonical redirect).
    pub const ALL: [Self; 14] = [
        Self::Website,
        Self::Portfolio,
        Self::Academy,
        Self::Exam,
        Self::Research,
        Self::Press,
        Self::Library,
        Self::Tools,
        Self::Id,
        Self::Wallet,
        Self::Media,
        Self::Admin,
        Self::Verify,
        Self::Api,
    ];

    /// Canonical production hostname for each service.
    #[must_use]
    pub const fn hostname(self) -> &'static str {
        match self {
            Self::Website => "irsyads.com",
            Self::Portfolio => "portfolio.irsyads.com",
            Self::Academy => "academy.irsyads.com",
            Self::Exam => "exam.irsyads.com",
            Self::Research => "research.irsyads.com",
            Self::Press => "press.irsyads.com",
            Self::Library => "library.irsyads.com",
            Self::Tools => "tools.irsyads.com",
            Self::Id => "id.irsyads.com",
            Self::Wallet => "wallet.irsyads.com",
            Self::Media => "media.irsyads.com",
            Self::Admin => "admin.irsyads.com",
            Self::Verify => "verify.irsyads.com",
            Self::Api => "api.irsyads.com",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_hostnames_use_primary_domain() {
        assert_eq!(Service::ALL.len(), 14);
        for service in Service::ALL {
            assert!(
                service.hostname().ends_with(PRIMARY_DOMAIN),
                "unexpected hostname: {}",
                service.hostname()
            );
        }
    }

    #[test]
    fn arabic_locale_is_rtl() {
        assert!(Locale::Ar.is_rtl());
        assert!(!Locale::EnGb.is_rtl());
        assert!(!Locale::Id.is_rtl());
        assert!(!Locale::Zh.is_rtl());
    }
}
