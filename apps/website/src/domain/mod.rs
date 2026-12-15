//! Authentic IRSYADS institutional copy ported from `apps/site` (`BerandaKlasik`,
//! `organization`, `Footer`) and aligned to Master Plan v1.0.0 (`irsyads.com`).

use irsyads_core::{Locale, Service};

mod localized;

/// Three flagship pillars in the "What is IRSYADS?" section (`BerandaKlasik`).
#[derive(Debug, Clone, Copy)]
pub struct PillarCopy {
    pub name: &'static str,
    pub heading: &'static str,
    pub text: &'static str,
    pub action: &'static str,
    pub service: Service,
}

/// Complete home copy per supported locale (`en-GB`, `id`, `ar`, `zh`).
#[derive(Debug, Clone, Copy)]
pub struct HomeLocaleCopy {
    pub badge: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
    pub cta_primary: &'static str,
    pub what_title: &'static str,
    pub what_lead: &'static str,
    pub pillars: [PillarCopy; 3],
    pub founder_line: &'static str,
    pub founder_cta: &'static str,
    pub ecosystem_eyebrow: &'static str,
    pub ecosystem_heading: &'static str,
    pub motto_purpose: &'static str,
    pub prisma_eyebrow: &'static str,
    pub prisma_title: &'static str,
    pub prisma_desc: &'static str,
    pub prisma_primary: &'static str,
    pub prisma_secondary: &'static str,
    pub footer_headline: &'static str,
}

#[must_use]
pub const fn home_copy(locale: Locale) -> HomeLocaleCopy {
    match locale {
        Locale::Id => HomeLocaleCopy {
            badge: "Irsyads · Pendidikan, pengetahuan & alat digital",
            title: "Rumah belajar, pengetahuan, dan alat digital.",
            lead: "Irsyads adalah rumah belajar: ikuti kelas di Academy, baca riset dan buku di Library, dan pakai alat digital untuk sekolah, madrasah, dan keluarga.",
            cta_primary: "Jelajahi layanan",
            what_title: "Apa itu Irsyads?",
            what_lead: "Satu tempat untuk belajar, membaca, dan bekerja: kelas terbuka, perpustakaan riset, dan alat praktis untuk sekolah, madrasah, dan keluarga.",
            pillars: [
                PillarCopy {
                    name: "Academy",
                    heading: "Kelas & kurikulum",
                    text: "Ikuti kelas terstruktur, pelajari materinya, kelola kurikulum, dan kerjakan evaluasi secara daring.",
                    action: "Buka Academy",
                    service: Service::Academy,
                },
                PillarCopy {
                    name: "Library",
                    heading: "Riset, buku & repositori",
                    text: "Baca riset terbitan, buku, artikel ilmiah, dan koleksi perpustakaan digital dalam satu portal.",
                    action: "Buka Library",
                    service: Service::Library,
                },
                PillarCopy {
                    name: "Tools",
                    heading: "Alat untuk sekolah & keluarga",
                    text: "Formulir digital, korespondensi resmi, konverter berkas, dan perangkat produktivitas akademik.",
                    action: "Buka Tools",
                    service: Service::Tools,
                },
            ],
            founder_line: "Didirikan oleh Muhammad Irsyad Sirojul Khoeir, pendidik dan peneliti komunikasi.",
            founder_cta: "Lihat profil pendiri",
            ecosystem_eyebrow: "Ekosistem Irsyads",
            ecosystem_heading: "Satu akun, semua ruang aktif.",
            motto_purpose: "Irsyads menghadirkan ruang belajar, sumber pengetahuan, dan alat digital untuk mendukung pembelajaran dan karya.",
            prisma_eyebrow: "Irsyads · Pendidikan & pengetahuan",
            prisma_title: "Gagasan tumbuh saat dibagikan.",
            prisma_desc: "Riset, pengajaran, dan kolaborasi yang bermakna.",
            prisma_primary: "Mulai percakapan",
            prisma_secondary: "Jelajahi Library",
            footer_headline: "Pendidikan, pengetahuan, dan teknologi yang terhubung.",
        },
        Locale::Ar => HomeLocaleCopy {
            badge: "Irsyads · التعليم والمعرفة والأدوات الرقمية",
            title: "بيت للتعلّم والمعرفة والأدوات الرقمية.",
            lead: "Irsyads بيت للتعلّم: انضمّ إلى الدروس في Academy، واقرأ الأبحاث والكتب في Library، واستخدم أدوات رقمية مصمّمة للمدارس والمعاهد والأسر.",
            cta_primary: "استكشف الخدمات",
            what_title: "ما هو Irsyads؟",
            what_lead: "مكان واحد للدراسة والقراءة والعمل: دروس مفتوحة، ومكتبة بحثية، وأدوات عملية للمدارس والمعاهد والأسر.",
            pillars: [
                PillarCopy {
                    name: "Academy",
                    heading: "الدروس والمناهج",
                    text: "انضم إلى دروس منظّمة، وادرس المواد، وأدر المناهج عبر الإنترنت.",
                    action: "افتح Academy",
                    service: Service::Academy,
                },
                PillarCopy {
                    name: "Library",
                    heading: "الأبحاث والكتب والمستودع",
                    text: "اقرأ الأبحاث المنشورة والكتب والمقالات والمجموعات الرقمية.",
                    action: "افتح Library",
                    service: Service::Library,
                },
                PillarCopy {
                    name: "Tools",
                    heading: "أدوات للمدارس والأسر",
                    text: "النماذج الرقمية والمراسلات الرسمية وأدوات الإنتاجية الأكاديمية.",
                    action: "افتح Tools",
                    service: Service::Tools,
                },
            ],
            founder_line: "أسّس Irsyads مربٍّ وباحث في الاتصال.",
            founder_cta: "الملف التعريفي للمؤسس",
            ecosystem_eyebrow: "منظومة Irsyads",
            ecosystem_heading: "حساب واحد لكل المساحات.",
            motto_purpose: "يجمع Irsyads مساحات التعلم وموارد المعرفة والأدوات الرقمية لدعم التعلم والإبداع.",
            prisma_eyebrow: "Irsyads · التعليم والمعرفة",
            prisma_title: "تنمو الأفكار حين نتشاركها.",
            prisma_desc: "البحث والتعليم والتعاون الهادف.",
            prisma_primary: "ابدأ الحوار",
            prisma_secondary: "استكشف المكتبة",
            footer_headline: "التعليم والمعرفة والتكنولوجيا، في ترابط.",
        },
        Locale::Zh => HomeLocaleCopy {
            badge: "Irsyads · 教育、知识与数字工具",
            title: "学习、知识与数字工具之家。",
            lead: "Irsyads 是一个学习之家：在 Academy 参加课程，在 Library 阅读研究与图书，并使用为学校、宗教学校和家庭打造的数字工具。",
            cta_primary: "探索服务",
            what_title: "Irsyads 是什么？",
            what_lead: "一个学习、阅读和工作的地方：开放课程、研究图书馆，以及为学校、宗教学校和家庭打造的实用工具。",
            pillars: [
                PillarCopy {
                    name: "Academy",
                    heading: "课程与教学大纲",
                    text: "参加系统课程、学习资料并在线完成测评。",
                    action: "打开 Academy",
                    service: Service::Academy,
                },
                PillarCopy {
                    name: "Library",
                    heading: "研究、图书与机构库",
                    text: "阅读已发表的研究、图书、文章与数字馆藏。",
                    action: "打开 Library",
                    service: Service::Library,
                },
                PillarCopy {
                    name: "Tools",
                    heading: "面向学校与家庭的工具",
                    text: "数字表单、公文往来与学术生产力实用工具。",
                    action: "打开 Tools",
                    service: Service::Tools,
                },
            ],
            founder_line: "由教育工作者与传播学研究者创立。",
            founder_cta: "创始人简介",
            ecosystem_eyebrow: "Irsyads 生态",
            ecosystem_heading: "一个账户，连接所有空间。",
            motto_purpose: "Irsyads 汇集学习空间、知识资源和数字工具，为学习与创作提供支持。",
            prisma_eyebrow: "Irsyads · 教育与知识",
            prisma_title: "分享，让思想生长。",
            prisma_desc: "研究、教学与有意义的合作。",
            prisma_primary: "开始交流",
            prisma_secondary: "探索图书馆",
            footer_headline: "让教育、知识与技术相互连接。",
        },
        Locale::EnGb => HomeLocaleCopy {
            badge: "Irsyads · Education, knowledge & digital tools",
            title: "A home for learning, knowledge and digital tools.",
            lead: "Irsyads is a home for learning: join classes at Academy, read research and books in the Library, and use digital tools built for schools, madrasahs and families.",
            cta_primary: "Explore services",
            what_title: "What is Irsyads?",
            what_lead: "One place to study, read and work: open classes, a research library and practical tools for schools, madrasahs and families.",
            pillars: [
                PillarCopy {
                    name: "Academy",
                    heading: "Classes & curriculum",
                    text: "Join structured courses, manage curriculum, study materials and track verified learning progress.",
                    action: "Open Academy",
                    service: Service::Academy,
                },
                PillarCopy {
                    name: "Library",
                    heading: "Research, books & repository",
                    text: "Read published research, academic books, articles and institutional digital collections.",
                    action: "Open Library",
                    service: Service::Library,
                },
                PillarCopy {
                    name: "Tools",
                    heading: "Tools for schools & families",
                    text: "Digital forms, official correspondence, converters and practical utilities in one hub.",
                    action: "Open Tools",
                    service: Service::Tools,
                },
            ],
            founder_line: "Founded by Muhammad Irsyad Sirojul Khoeir, an educator and communication researcher.",
            founder_cta: "Founder portfolio",
            ecosystem_eyebrow: "Irsyads ecosystem",
            ecosystem_heading: "One account, every space.",
            motto_purpose: "Irsyads brings together learning spaces, knowledge resources and digital tools to support learning and creative work.",
            prisma_eyebrow: "Irsyads · Education & knowledge",
            prisma_title: "Ideas grow when shared.",
            prisma_desc: "Research, teaching and thoughtful collaboration.",
            prisma_primary: "Start a conversation",
            prisma_secondary: "Explore the Library",
            footer_headline: "Education, knowledge and technology, connected.",
        },
    }
}

/// Institutional service summary displayed in the ecosystem directory.
#[derive(Debug, Clone, Copy)]
pub struct EcosystemEntry {
    pub service: Service,
    pub title: &'static str,
    pub desc_en: &'static str,
    pub desc_id: &'static str,
}

impl EcosystemEntry {
    #[must_use]
    pub const fn description(self, locale: Locale) -> &'static str {
        match locale {
            Locale::Id => self.desc_id,
            _ => self.desc_en,
        }
    }
}

pub const ECOSYSTEM_DIRECTORY: [EcosystemEntry; 8] = [
    EcosystemEntry {
        service: Service::Academy,
        title: "IRSYADS Academy",
        desc_en: "Structured courses, curriculum management, classrooms, and verified learning progress.",
        desc_id: "Pembelajaran terstruktur, manajemen kurikulum, kelas, dan progres belajar terverifikasi.",
    },
    EcosystemEntry {
        service: Service::Exam,
        title: "IRSYADS Exam",
        desc_en: "Dedicated computer-based examination platform with session integrity and assessment analytics.",
        desc_id: "Platform ujian berbasis komputer terisolasi dengan integritas sesi dan analitik evaluasi.",
    },
    EcosystemEntry {
        service: Service::Research,
        title: "IRSYADS Research",
        desc_en: "Institutional research programmes, groups, methodologies, ethics, and collaborations.",
        desc_id: "Program penelitian institusi, kelompok riset, metodologi, etika, dan kolaborasi.",
    },
    EcosystemEntry {
        service: Service::Press,
        title: "IRSYADS Press",
        desc_en: "Academic publishing platform for journals, books, monographs, and conference proceedings.",
        desc_id: "Platform penerbitan akademik untuk jurnal, buku, monograf, dan prosiding ilmiah.",
    },
    EcosystemEntry {
        service: Service::Library,
        title: "IRSYADS Library",
        desc_en: "Digital library, institutional repository, research datasets, and academic preservation.",
        desc_id: "Perpustakaan digital, repositori institusi, dataset riset, dan preservasi akademik.",
    },
    EcosystemEntry {
        service: Service::Tools,
        title: "IRSYADS Tools",
        desc_en: "Academic and professional digital utilities: forms, correspondence, templates, and converters.",
        desc_id: "Perangkat bantu akademik dan profesional: formulir, surat resmi, templat, dan konverter.",
    },
    EcosystemEntry {
        service: Service::Verify,
        title: "IRSYADS Verify",
        desc_en: "Public verification portal for digital certificates, official documents, and credentials.",
        desc_id: "Portal verifikasi publik untuk sertifikat digital, dokumen resmi, dan kredensial.",
    },
    EcosystemEntry {
        service: Service::Portfolio,
        title: "Founder Portfolio",
        desc_en: "Independent personal academic profile of Muhammad Irsyad Sirojul Khoeir.",
        desc_id: "Profil akademik pribadi Muhammad Irsyad Sirojul Khoeir yang terpisah dari institusi.",
    },
];

/// Action link rendered in the hero/footer area of an institutional page.
#[derive(Debug, Clone, Copy)]
pub struct ActionLink {
    pub label_en: &'static str,
    pub label_id: &'static str,
    /// Canonical internal path (e.g. `"/contact"`) or external URL (`"https://..."`, `"mailto:..."`).
    pub href: &'static str,
    pub primary: bool,
}

impl ActionLink {
    #[must_use]
    pub const fn label(self, locale: Locale) -> &'static str {
        match locale {
            Locale::Id => self.label_id,
            _ => self.label_en,
        }
    }

    #[must_use]
    pub fn is_external(self) -> bool {
        self.href.starts_with("http://")
            || self.href.starts_with("https://")
            || self.href.starts_with("mailto:")
    }
}

/// Structured content section shared across all 12 institutional pages.
#[derive(Debug, Clone, Copy)]
pub struct PageSection {
    pub title_en: &'static str,
    pub title_id: &'static str,
    pub paragraphs_en: &'static [&'static str],
    pub paragraphs_id: &'static [&'static str],
    pub items_en: &'static [&'static str],
    pub items_id: &'static [&'static str],
}

impl PageSection {
    #[must_use]
    pub const fn title(self, locale: Locale) -> &'static str {
        match locale {
            Locale::Id => self.title_id,
            _ => self.title_en,
        }
    }

    #[must_use]
    pub const fn paragraphs(self, locale: Locale) -> &'static [&'static str] {
        match locale {
            Locale::Id => self.paragraphs_id,
            _ => self.paragraphs_en,
        }
    }

    #[must_use]
    pub const fn items(self, locale: Locale) -> &'static [&'static str] {
        match locale {
            Locale::Id => self.items_id,
            _ => self.items_en,
        }
    }
}

/// Three-column schedule table (used for Services & Pricing from `apps/site/src/i18n/hukum.ts`).
#[derive(Debug, Clone, Copy)]
pub struct PageTable {
    pub title_en: &'static str,
    pub title_id: &'static str,
    pub headers_en: [&'static str; 3],
    pub headers_id: [&'static str; 3],
    pub rows_en: &'static [[&'static str; 3]],
    pub rows_id: &'static [[&'static str; 3]],
    pub note_en: &'static str,
    pub note_id: &'static str,
}

impl PageTable {
    #[must_use]
    pub const fn title(self, locale: Locale) -> &'static str {
        match locale {
            Locale::Id => self.title_id,
            _ => self.title_en,
        }
    }

    #[must_use]
    pub const fn headers(self, locale: Locale) -> [&'static str; 3] {
        match locale {
            Locale::Id => self.headers_id,
            _ => self.headers_en,
        }
    }

    #[must_use]
    pub const fn rows(self, locale: Locale) -> &'static [[&'static str; 3]] {
        match locale {
            Locale::Id => self.rows_id,
            _ => self.rows_en,
        }
    }

    #[must_use]
    pub const fn note(self, locale: Locale) -> &'static str {
        match locale {
            Locale::Id => self.note_id,
            _ => self.note_en,
        }
    }
}

/// Canonical institutional subpages on `irsyads.com` (Master Plan 2.1).
#[derive(Debug, Clone, Copy)]
pub struct PageContent {
    pub path: &'static str,
    pub eyebrow_en: &'static str,
    pub eyebrow_id: &'static str,
    pub title_en: &'static str,
    pub title_id: &'static str,
    pub summary_en: &'static str,
    pub summary_id: &'static str,
    pub meta_en: Option<&'static str>,
    pub meta_id: Option<&'static str>,
    pub actions: &'static [ActionLink],
    pub highlights_en: [&'static str; 3],
    pub highlights_id: [&'static str; 3],
    pub table: Option<PageTable>,
    pub sections: &'static [PageSection],
    pub show_ecosystem_directory: bool,
    pub show_contact_composer: bool,
    pub note_en: Option<&'static str>,
    pub note_id: Option<&'static str>,
}

impl PageContent {
    #[must_use]
    pub fn eyebrow(self, locale: Locale) -> &'static str {
        if let Some(page) = localized::page(self.path, locale) {
            return page.eyebrow;
        }
        match locale {
            Locale::Id => self.eyebrow_id,
            _ => self.eyebrow_en,
        }
    }

    #[must_use]
    pub fn title(self, locale: Locale) -> &'static str {
        if let Some(page) = localized::page(self.path, locale) {
            return page.title;
        }
        match locale {
            Locale::Id => self.title_id,
            _ => self.title_en,
        }
    }

    #[must_use]
    pub fn summary(self, locale: Locale) -> &'static str {
        if let Some(page) = localized::page(self.path, locale) {
            return page.summary;
        }
        match locale {
            Locale::Id => self.summary_id,
            _ => self.summary_en,
        }
    }

    #[must_use]
    pub fn meta(self, locale: Locale) -> Option<&'static str> {
        if let Some(page) = localized::page(self.path, locale) {
            return Some(page.meta);
        }
        match locale {
            Locale::Id => self.meta_id,
            _ => self.meta_en,
        }
    }

    #[must_use]
    pub fn highlights(self, locale: Locale) -> [&'static str; 3] {
        if let Some(page) = localized::page(self.path, locale) {
            return page.highlights;
        }
        match locale {
            Locale::Id => self.highlights_id,
            _ => self.highlights_en,
        }
    }

    #[must_use]
    pub fn note(self, locale: Locale) -> Option<&'static str> {
        if let Some(page) = localized::page(self.path, locale) {
            return Some(page.note);
        }
        match locale {
            Locale::Id => self.note_id,
            _ => self.note_en,
        }
    }

    pub(crate) fn sections_for(self, locale: Locale) -> impl Iterator<Item = localized::LocalSection> {
        let (base, translated) = match localized::page(self.path, locale) {
            Some(page) => (&[][..], page.sections),
            None => (self.sections, &[][..]),
        };
        base.iter()
            .map(move |section| localized::LocalSection {
                title: section.title(locale),
                paragraphs: section.paragraphs(locale),
                items: section.items(locale),
            })
            .chain(translated.iter().copied())
    }

    pub(crate) fn note_title(self, locale: Locale) -> Option<&'static str> {
        localized::page(self.path, locale).and_then(|page| page.note_title)
    }

    pub(crate) fn action_label(self, action: ActionLink, locale: Locale) -> &'static str {
        localized::page(self.path, locale)
            .and_then(|_| localized::action_label(action.href, locale))
            .unwrap_or_else(|| action.label(locale))
    }
}

const ABOUT_ACTIONS: [ActionLink; 3] = [
    ActionLink {
        label_en: "Explore services",
        label_id: "Jelajahi layanan",
        href: "/services",
        primary: true,
    },
    ActionLink {
        label_en: "Contact Irsyads",
        label_id: "Hubungi Irsyads",
        href: "/contact",
        primary: false,
    },
    ActionLink {
        label_en: "Founder's portfolio",
        label_id: "Portofolio pendiri",
        href: "https://portfolio.irsyads.com",
        primary: false,
    },
];

const ABOUT_SECTIONS: [PageSection; 2] = [
    PageSection {
        title_en: "Institutional scope and separation",
        title_id: "Cakupan dan pemisahan institusi",
        paragraphs_en: &[
            "irsyads.com is dedicated exclusively to the IRSYADS institutional identity: learning services, digital tools, official document issuance and verification, and public governance information.",
            "The founder's personal academic profile, research bibliography, and curriculum vitae are maintained separately at portfolio.irsyads.com. Digital library, Quran, and Hadith collections are planned under library.irsyads.com.",
        ],
        paragraphs_id: &[
            "irsyads.com didedikasikan khusus untuk identitas institusi IRSYADS: layanan pembelajaran, alat digital, penerbitan dan verifikasi dokumen resmi, serta informasi tata kelola publik.",
            "Profil akademik pribadi, daftar publikasi, dan CV pendiri dikelola terpisah di portfolio.irsyads.com. Koleksi perpustakaan digital, Al-Qur'an, dan Hadis direncanakan pada library.irsyads.com.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "Registration and correspondence",
        title_id: "Pendaftaran dan korespondensi",
        paragraphs_en: &[
            "Irsyads (irsyads.com and its subdomains) is an educational enterprise owned and operated by Muhammad Irsyad Sirojul Khoeir, registered under Business Identification Number (NIB) 2909260082357 (KBLI 85699, Other Educational Support Services), domiciled in Purwakarta Regency, West Java, Republic of Indonesia.",
        ],
        paragraphs_id: &[
            "Irsyads (irsyads.com dan subdomainnya) adalah usaha perorangan di bidang penunjang pendidikan milik Muhammad Irsyad Sirojul Khoeir, terdaftar dengan Nomor Induk Berusaha (NIB) 2909260082357 (KBLI 85699, Kegiatan Penunjang Pendidikan Lainnya), berkedudukan di Kabupaten Purwakarta, Jawa Barat.",
        ],
        items_en: &[
            "Official email: hello@irsyads.com",
            "Document verification portal: verify.irsyads.com",
            "Ecosystem architecture: Rust, WebAssembly, and modular services under one governance model.",
        ],
        items_id: &[
            "Email resmi: hello@irsyads.com",
            "Portal verifikasi dokumen: verify.irsyads.com",
            "Arsitektur ekosistem: Rust, WebAssembly, dan layanan modular dalam satu tata kelola.",
        ],
    },
];

const VISION_ACTIONS: [ActionLink; 3] = [
    ActionLink {
        label_en: "View programmes",
        label_id: "Lihat program",
        href: "/programmes",
        primary: true,
    },
    ActionLink {
        label_en: "Governance",
        label_id: "Tata kelola",
        href: "/governance",
        primary: false,
    },
    ActionLink {
        label_en: "About IRSYADS",
        label_id: "Tentang IRSYADS",
        href: "/about",
        primary: false,
    },
];

const VISION_SECTIONS: [PageSection; 2] = [
    PageSection {
        title_en: "Guiding architecture principle",
        title_id: "Prinsip arsitektur utama",
        paragraphs_en: &[
            "IRSYADS is organised around one principle: One Ecosystem. One Repository. Unified Governance. Modular Services. Independent Deployment.",
            "Rather than fragmenting learning, assessment, publishing, and verification into disconnected systems, each domain is built as a focused module sharing consistent design, language standards, and security boundaries.",
        ],
        paragraphs_id: &[
            "IRSYADS ditata di atas satu prinsip: One Ecosystem. One Repository. Unified Governance. Modular Services. Independent Deployment.",
            "Alih-alih memecah pembelajaran, evaluasi, penerbitan, dan verifikasi ke sistem yang saling terputus, setiap domain dibangun sebagai modul terfokus dengan standar desain, bahasa, dan batas keamanan yang konsisten.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "Language and openness standards",
        title_id: "Standar bahasa dan keterbukaan",
        paragraphs_en: &[
            "Institutional content uses British English for international audiences and Standard Indonesian (Bahasa Indonesia baku) for national readers, while the main landing portal also supports Arabic (RTL) and Chinese.",
        ],
        paragraphs_id: &[
            "Konten institusional menggunakan Bahasa Inggris Britania untuk pembaca internasional dan Bahasa Indonesia baku untuk pembaca nasional, sementara beranda utama juga mendukung Bahasa Arab (RTL) dan Mandarin.",
        ],
        items_en: &[
            "Open access first: core study materials, Academy courses, CBT exams, and document verification are provided free of charge.",
            "Verifiable trust: official records issued through IRSYADS remain checkable via public verification codes.",
            "Long-term sustainability: migrating to Rust and WebAssembly to reduce maintenance overhead and keep services fast.",
        ],
        items_id: &[
            "Akses terbuka terlebih dahulu: materi belajar utama, kelas Academy, ujian CBT, dan verifikasi dokumen disediakan gratis.",
            "Kepercayaan terverifikasi: dokumen resmi yang diterbitkan melalui IRSYADS dapat diperiksa lewat kode verifikasi publik.",
            "Keberlanjutan jangka panjang: migrasi ke Rust dan WebAssembly untuk efisiensi pemeliharaan dan kecepatan layanan.",
        ],
    },
];

const GOVERNANCE_ACTIONS: [ActionLink; 3] = [
    ActionLink {
        label_en: "Privacy Policy",
        label_id: "Kebijakan Privasi",
        href: "/privacy",
        primary: true,
    },
    ActionLink {
        label_en: "Terms of Service",
        label_id: "Ketentuan Layanan",
        href: "/terms",
        primary: false,
    },
    ActionLink {
        label_en: "Leadership",
        label_id: "Kepemimpinan",
        href: "/leadership",
        primary: false,
    },
];

const GOVERNANCE_SECTIONS: [PageSection; 2] = [
    PageSection {
        title_en: "Domain boundaries and data isolation",
        title_id: "Batas domain dan isolasi data",
        paragraphs_en: &[
            "IRSYADS enforces clear boundaries between public institutional pages, personal academic records, examination sessions, and private personal finance.",
        ],
        paragraphs_id: &[
            "IRSYADS menerapkan batas tegas antara halaman institusi publik, catatan akademik pribadi, sesi ujian, dan manajemen keuangan pribadi.",
        ],
        items_en: &[
            "irsyads.com — public institutional website only.",
            "portfolio.irsyads.com — personal academic profile, research, publications, and CV of the founder.",
            "id.irsyads.com — centralised identity and session access across services.",
            "verify.irsyads.com — public verification of issued documents and credentials without exposing private records.",
            "wallet.irsyads.com — strictly private personal financial workspace, isolated from institutional portals.",
        ],
        items_id: &[
            "irsyads.com — khusus situs resmi institusi publik.",
            "portfolio.irsyads.com — profil akademik pribadi, riset, publikasi, dan CV pendiri.",
            "id.irsyads.com — identitas terpusat dan pengelolaan sesi lintas layanan.",
            "verify.irsyads.com — verifikasi publik atas dokumen dan kredensial resmi tanpa membuka data pribadi.",
            "wallet.irsyads.com — ruang keuangan pribadi yang terisolasi penuh dari portal institusi.",
        ],
    },
    PageSection {
        title_en: "Repository and operational discipline",
        title_id: "Disiplin repositori dan operasional",
        paragraphs_en: &[
            "The primary engineering workspace is structured to remain public with a zero-secrets rule: no API keys, tokens, production dumps, student data, or financial records are stored in source control. Operational runbooks and private infrastructure inventories are kept in separate private repositories.",
            "Governance documents and service policies are published and updated openly as services evolve.",
        ],
        paragraphs_id: &[
            "Ruang kerja rekayasa utama disusun untuk bersifat publik dengan aturan nol rahasia (zero-secrets): tidak ada API key, token, salinan data produksi, data peserta, atau catatan keuangan di dalam kode sumber. Runbook operasional dan inventaris infrastruktur privat disimpan di repositori privat terpisah.",
            "Dokumen tata kelola dan kebijakan layanan dipublikasikan serta diperbarui secara terbuka seiring perkembangan layanan.",
        ],
        items_en: &[],
        items_id: &[],
    },
];

const LEADERSHIP_ACTIONS: [ActionLink; 3] = [
    ActionLink {
        label_en: "Founder's portfolio",
        label_id: "Portofolio pendiri",
        href: "https://portfolio.irsyads.com",
        primary: true,
    },
    ActionLink {
        label_en: "Governance",
        label_id: "Tata kelola",
        href: "/governance",
        primary: false,
    },
    ActionLink {
        label_en: "Contact Irsyads",
        label_id: "Hubungi Irsyads",
        href: "/contact",
        primary: false,
    },
];

const LEADERSHIP_SECTIONS: [PageSection; 2] = [
    PageSection {
        title_en: "Current stewardship",
        title_id: "Pengelolaan saat ini",
        paragraphs_en: &[
            "IRSYADS is founded, owned, and currently stewarded by Muhammad Irsyad Sirojul Khoeir, an educator and communication researcher (registered educational enterprise NIB 2909260082357).",
            "Additional leadership or advisory roles are not currently appointed; formal appointments will be announced on this page when established. Personal academic biography, publications, and curriculum vitae are maintained independently at portfolio.irsyads.com.",
        ],
        paragraphs_id: &[
            "IRSYADS didirikan, dimiliki, dan saat ini dikelola oleh Muhammad Irsyad Sirojul Khoeir, seorang pendidik dan peneliti komunikasi (usaha penunjang pendidikan terdaftar NIB 2909260082357).",
            "Peran kepemimpinan tambahan atau dewan penasihat saat ini belum ditetapkan; penunjukan resmi akan diumumkan pada halaman ini apabila sudah terbentuk. Biografi akademik pribadi, publikasi, dan CV dikelola terpisah di portfolio.irsyads.com.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "Planned functional areas",
        title_id: "Bidang fungsi yang direncanakan",
        paragraphs_en: &[
            "As the ecosystem grows, institutional responsibilities are organised into three functional areas:",
        ],
        paragraphs_id: &[
            "Seiring pertumbuhan ekosistem, tanggung jawab institusi dikelompokkan ke dalam tiga bidang fungsi:",
        ],
        items_en: &[
            "Institutional Stewardship — strategic direction, legal compliance, partnerships, and ecosystem governance.",
            "Academic & Editorial Oversight — curriculum standards for Academy, assessment integrity for Exam, and peer-review ethics for Research and Press.",
            "Platform Engineering — maintenance of the Rust, WebAssembly, identity, verification, and digital preservation infrastructure.",
        ],
        items_id: &[
            "Pengelolaan Institusi — arah strategis, kepatuhan legal, kemitraan, dan tata kelola ekosistem.",
            "Pengawasan Akademik & Editorial — standar kurikulum Academy, integritas evaluasi Exam, serta etika peer review pada Research dan Press.",
            "Rekayasa Platform — pemeliharaan infrastruktur Rust, WebAssembly, identitas, verifikasi, dan preservasi digital.",
        ],
    },
];

const PROGRAMMES_ACTIONS: [ActionLink; 3] = [
    ActionLink {
        label_en: "Services & pricing",
        label_id: "Layanan & harga",
        href: "/services",
        primary: true,
    },
    ActionLink {
        label_en: "Partnerships",
        label_id: "Kemitraan",
        href: "/partnerships",
        primary: false,
    },
    ActionLink {
        label_en: "Contact Irsyads",
        label_id: "Hubungi Irsyads",
        href: "/contact",
        primary: false,
    },
];

const PROGRAMMES_SECTIONS: [PageSection; 2] = [
    PageSection {
        title_en: "Core programme areas",
        title_id: "Bidang program utama",
        paragraphs_en: &[
            "IRSYADS organises its core educational and digital initiatives around four programme areas:",
        ],
        paragraphs_id: &[
            "IRSYADS menata inisiatif pendidikan dan perangkat digital utamanya dalam empat bidang program:",
        ],
        items_en: &[
            "IRSYADS Academy — structured online classes, coursework, and curriculum support for enrolled learners (academy.irsyads.com).",
            "Computer-Based Examination (CBT / Exam) — computer-based testing for schools and organisers (cbt.irsyads.com, planned alias towards exam.irsyads.com).",
            "Official Correspondence & Verification — formal letter issuance and public document authenticity checking (letters.irsyads.com and verify.irsyads.com).",
            "Digital Productivity Utilities — practical forms, correspondence, and academic helper tools planned under tools.irsyads.com.",
        ],
        items_id: &[
            "IRSYADS Academy — kelas daring terstruktur, tugas, dan dukungan kurikulum bagi peserta terdaftar (academy.irsyads.com).",
            "Ujian Berbasis Komputer (CBT / Exam) — ujian berbasis komputer untuk sekolah dan penyelenggara (cbt.irsyads.com, dengan rencana alias ke exam.irsyads.com).",
            "Korespondensi Resmi & Verifikasi — penerbitan surat resmi dan pemeriksaan keaslian dokumen publik (letters.irsyads.com dan verify.irsyads.com).",
            "Utilitas Produktivitas Digital — formulir, surat resmi, dan alat bantu akademik yang direncanakan pada tools.irsyads.com.",
        ],
    },
    PageSection {
        title_en: "Planned academic ecosystem portals",
        title_id: "Portal ekosistem akademik yang direncanakan",
        paragraphs_en: &[
            "The following dedicated portals are planned as part of the academic ecosystem roadmap:",
        ],
        paragraphs_id: &[
            "Portal khusus berikut direncanakan sebagai bagian dari peta jalan ekosistem akademik IRSYADS:",
        ],
        items_en: &[
            "IRSYADS Research (research.irsyads.com) — institutional research programmes, methodologies, research ethics, and output tracking.",
            "IRSYADS Press (press.irsyads.com) — academic publishing portal for peer-reviewed journals, books, monographs, and proceedings.",
            "IRSYADS Library (library.irsyads.com) — digital library, institutional repository, Quran and Hadith collections, and open datasets.",
        ],
        items_id: &[
            "IRSYADS Research (research.irsyads.com) — program penelitian institusi, metodologi, etika riset, serta pencatatan luaran.",
            "IRSYADS Press (press.irsyads.com) — portal penerbitan akademik untuk jurnal peer-reviewed, buku, monograf, dan prosiding.",
            "IRSYADS Library (library.irsyads.com) — perpustakaan digital, repositori institusi, koleksi Al-Qur'an dan Hadis, serta dataset terbuka.",
        ],
    },
];

const SERVICES_ACTIONS: [ActionLink; 3] = [
    ActionLink {
        label_en: "Contact Irsyads",
        label_id: "Hubungi Irsyads",
        href: "/contact",
        primary: true,
    },
    ActionLink {
        label_en: "Terms of Service",
        label_id: "Ketentuan Layanan",
        href: "/terms",
        primary: false,
    },
    ActionLink {
        label_en: "Verify a document",
        label_id: "Verifikasi dokumen",
        href: "https://verify.irsyads.com",
        primary: false,
    },
];

const SERVICES_TABLE_ROWS_EN: [[&str; 3]; 6] = [
    [
        "Open resources & publications",
        "Scholarly articles, manuscripts, and learning materials on irsyads.com",
        "Free",
    ],
    [
        "Irsyads Academy",
        "Courses, coursework, and practical exercises for enrolled students",
        "Free",
    ],
    [
        "Irsyads CBT",
        "Official computer-based assessments for participants registered by institutions",
        "Free",
    ],
    [
        "Irsyads Letters & Verify",
        "Formal letter issuance and digital document verification",
        "Free",
    ],
    [
        "Voluntary support",
        "Supporting the continued development of open resources and Academy",
        "IDR 50,000 · IDR 100,000 · IDR 250,000, or custom amount from IDR 1",
    ],
    [
        "Paid courses",
        "Scheduled online specialised courses — to be announced",
        "Stated on course page",
    ],
];

const SERVICES_TABLE_ROWS_ID: [[&str; 3]; 6] = [
    [
        "Materi & karya terbuka",
        "Artikel, naskah, dan materi belajar di irsyads.com",
        "Gratis",
    ],
    [
        "Irsyads Academy",
        "Kelas, tugas, dan latihan untuk peserta kelas yang terdaftar",
        "Gratis",
    ],
    [
        "Irsyads CBT",
        "Ujian resmi berbasis komputer bagi peserta yang didaftarkan penyelenggara",
        "Gratis",
    ],
    [
        "Irsyads Letters & Verify",
        "Pengajuan surat resmi dan pemeriksaan keaslian dokumen",
        "Gratis",
    ],
    [
        "Dukungan sukarela",
        "Mendukung pengembangan materi terbuka dan Academy",
        "Rp50.000 · Rp100.000 · Rp250.000, atau nominal bebas mulai Rp1",
    ],
    [
        "Kelas berbayar",
        "Kelas daring terjadwal — segera diumumkan",
        "Tercantum di halaman kelas",
    ],
];

const SERVICES_TABLE: PageTable = PageTable {
    title_en: "Services and pricing schedule",
    title_id: "Daftar layanan dan harga",
    headers_en: ["Service", "Description", "Price"],
    headers_id: ["Layanan", "Keterangan", "Harga"],
    rows_en: &SERVICES_TABLE_ROWS_EN,
    rows_id: &SERVICES_TABLE_ROWS_ID,
    note_en: "Payments are accepted via QRIS (all Indonesian banks and digital wallets: DANA, OVO, GoPay, ShopeePay, LinkAja), bank transfer, or PayPal for international supporters. Always verify the recipient name: DEIRSYAD (QRIS) or Muhammad Irsyad Sirojul Khoeir (bank transfer).",
    note_id: "Pembayaran melalui QRIS (semua bank dan dompet digital: DANA, OVO, GoPay, ShopeePay, LinkAja), transfer bank, atau PayPal untuk pendukung luar negeri. Periksa nama penerima sebelum membayar: DEIRSYAD (QRIS) atau Muhammad Irsyad Sirojul Khoeir (rekening).",
};

const SERVICES_SECTIONS: [PageSection; 4] = [
    PageSection {
        title_en: "Inquire — Research library and curriculum",
        title_id: "Inquire — Pustaka riset dan kurikulum",
        paragraphs_en: &[
            "Find published work and explore the frameworks that guide structured learning.",
        ],
        paragraphs_id: &[
            "Temukan karya ilmiah dan kerangka yang memandu pembelajaran terstruktur.",
        ],
        items_en: &[
            "Library & Repository — planned migration from legacy /library, /quran, and /hadis to library.irsyads.com.",
            "Curriculum — existing curriculum.irsyads.com remains active during transition alongside new Academy curriculum modules.",
        ],
        items_id: &[
            "Pustaka & Repositori — rencana migrasi dari /library, /quran, dan /hadis lama ke library.irsyads.com.",
            "Kurikulum — curriculum.irsyads.com tetap berjalan selama transisi berdampingan dengan modul kurikulum baru Academy.",
        ],
    },
    PageSection {
        title_en: "Articulate — Official letters and verification",
        title_id: "Articulate — Surat resmi dan verifikasi",
        paragraphs_en: &[
            "Request official correspondence and verify the authenticity of issued records.",
        ],
        paragraphs_id: &[
            "Ajukan surat resmi dan periksa keabsahan dokumen yang diterbitkan.",
        ],
        items_en: &[
            "Letters — official correspondence and signature requests via letters.irsyads.com (consolidating into tools.irsyads.com/correspondence).",
            "Verify — public verification of certificates, letters, and registered records via verify.irsyads.com.",
        ],
        items_id: &[
            "Letters — pengajuan surat resmi dan tanda tangan melalui letters.irsyads.com (dikonsolidasikan ke tools.irsyads.com/correspondence).",
            "Verify — verifikasi publik atas sertifikat, surat, dan dokumen terdaftar melalui verify.irsyads.com.",
        ],
    },
    PageSection {
        title_en: "Empower — Courses, examinations, and practical tools",
        title_id: "Empower — Kelas, ujian, dan alat bantu",
        paragraphs_en: &[
            "Take a course, run an institutional assessment, or open practical utilities for schools and families.",
        ],
        paragraphs_id: &[
            "Ikuti kelas, selenggarakan evaluasi institusi, atau gunakan alat bantu praktis untuk sekolah dan keluarga.",
        ],
        items_en: &[
            "Academy — online classes, assignments, and learning progress at academy.irsyads.com.",
            "Exams — computer-based examinations at cbt.irsyads.com, transitioning to exam.irsyads.com with permanent alias compatibility.",
            "Tools — digital utilities, forms, and converters transitioning from app.irsyads.com and smart.irsyads.com towards tools.irsyads.com.",
        ],
        items_id: &[
            "Academy — kelas daring, tugas, dan progres belajar di academy.irsyads.com.",
            "Exam — ujian berbasis komputer di cbt.irsyads.com, bertransisi ke exam.irsyads.com dengan kompatibilitas alias permanen.",
            "Tools — utilitas digital, formulir, dan konverter dalam transisi dari app.irsyads.com dan smart.irsyads.com menuju tools.irsyads.com.",
        ],
    },
    PageSection {
        title_en: "Core foundation — Shared identity and administration",
        title_id: "Fondasi inti — Identitas bersama dan administrasi",
        paragraphs_en: &[
            "Use one shared account across active IRSYADS services, backed by dedicated administrative governance.",
        ],
        paragraphs_id: &[
            "Gunakan satu akun bersama di seluruh layanan aktif IRSYADS yang didukung tata kelola administratif khusus.",
        ],
        items_en: &[
            "Irsyads ID (id.irsyads.com) — centralised sign-in, session management, and access control.",
            "Administration Console — institutional management evolving from studio.irsyads.com.",
        ],
        items_id: &[
            "Irsyads ID (id.irsyads.com) — masuk terpusat, pengelolaan sesi, dan pengendalian akses.",
            "Konsol Administrasi — pengelolaan institusi yang berkembang dari studio.irsyads.com.",
        ],
    },
];

const PARTNERSHIPS_ACTIONS: [ActionLink; 3] = [
    ActionLink {
        label_en: "Propose a collaboration",
        label_id: "Ajukan kolaborasi",
        href: "/contact",
        primary: true,
    },
    ActionLink {
        label_en: "Email hello@irsyads.com",
        label_id: "Email hello@irsyads.com",
        href: "mailto:hello@irsyads.com",
        primary: false,
    },
    ActionLink {
        label_en: "View programmes",
        label_id: "Lihat program",
        href: "/programmes",
        primary: false,
    },
];

const PARTNERSHIPS_SECTIONS: [PageSection; 2] = [
    PageSection {
        title_en: "Areas open for collaboration",
        title_id: "Bidang yang terbuka untuk kolaborasi",
        paragraphs_en: &[
            "IRSYADS welcomes structured institutional collaboration with schools, madrasahs, universities, educators, and scholarly communities in the following areas:",
        ],
        paragraphs_id: &[
            "IRSYADS membuka ruang kolaborasi kelembagaan bersama sekolah, madrasah, perguruan tinggi, pendidik, dan komunitas ilmiah pada bidang berikut:",
        ],
        items_en: &[
            "Curriculum and madrasah education-technology consultation.",
            "Adoption of IRSYADS Academy classes and computer-based examination (CBT / Exam) workflows.",
            "Joint academic research, co-authoring, and scholarly knowledge sharing.",
            "Seminars, guest lectures, and public speaking or digital literacy workshops.",
        ],
        items_id: &[
            "Konsultasi kurikulum dan teknologi pendidikan madrasah atau sekolah.",
            "Pemanfaatan kelas IRSYADS Academy dan alur ujian berbasis komputer (CBT / Exam).",
            "Kolaborasi riset ilmiah, penulisan bersama, dan pengembangan sumber belajar terbuka.",
            "Seminar, kuliah umum, serta pelatihan komunikasi publik dan literasi digital.",
        ],
    },
    PageSection {
        title_en: "Partner listing status",
        title_id: "Status daftar mitra",
        paragraphs_en: &[
            "No external partner endorsements or signed institutional rosters are published on this page at present. Organisations wishing to discuss a formal agreement may send a brief proposal and contact details to hello@irsyads.com.",
        ],
        paragraphs_id: &[
            "Saat ini belum ada daftar mitra resmi atau perjanjian kelembagaan yang dipublikasikan pada halaman ini. Lembaga yang ingin membahas kerja sama resmi dapat mengirimkan ringkasan gagasan dan kontak penanggung jawab ke hello@irsyads.com.",
        ],
        items_en: &[],
        items_id: &[],
    },
];

const NEWS_ACTIONS: [ActionLink; 3] = [
    ActionLink {
        label_en: "Explore services",
        label_id: "Jelajahi layanan",
        href: "/services",
        primary: true,
    },
    ActionLink {
        label_en: "About IRSYADS",
        label_id: "Tentang IRSYADS",
        href: "/about",
        primary: false,
    },
    ActionLink {
        label_en: "Founder's portfolio",
        label_id: "Portofolio pendiri",
        href: "https://portfolio.irsyads.com",
        primary: false,
    },
];

const NEWS_SECTIONS: [PageSection; 4] = [
    PageSection {
        title_en: "Publication status",
        title_id: "Status publikasi berita",
        paragraphs_en: &[
            "Official dated announcements and event schedules will be published on this page when available. The institutional briefs below outline the current ecosystem structure and roadmap.",
            "For personal academic publications and research works by the founder, visit portfolio.irsyads.com.",
        ],
        paragraphs_id: &[
            "Pengumuman resmi bertanggal dan agenda kegiatan akan diterbitkan di halaman ini apabila tersedia. Catatan institusi di bawah ini merangkum penataan ekosistem dan arah pengembangan saat ini.",
            "Untuk publikasi akademik dan karya riset pribadi pendiri, kunjungi portfolio.irsyads.com.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "Academic brief — Open curriculum and scholarly publishing",
        title_id: "Catatan akademik — Kurikulum terbuka dan publikasi ilmiah",
        paragraphs_en: &[
            "The blueprint connects learning frameworks and scholarly publication under the Inquire pillar, giving curriculum modules and academic publishing their own dedicated spaces as the ecosystem matures.",
        ],
        paragraphs_id: &[
            "Rancangan ekosistem menghubungkan kerangka pembelajaran dan publikasi ilmiah melalui pilar Inquire, dengan ruang khusus bagi modul kurikulum dan penerbitan ilmiah seiring pematangan ekosistem.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "Architecture — Verifiable institutional records",
        title_id: "Arsitektur — Dokumen institusi yang dapat diverifikasi",
        paragraphs_en: &[
            "The architecture assigns official document issuance to Letters and authenticity checks to Verify, keeping issued records checkable through their public verification codes without exposing private user data.",
        ],
        paragraphs_id: &[
            "Dalam rancangan ini, Letters menangani penerbitan dokumen resmi dan Verify memeriksa keabsahannya, sehingga dokumen yang terbit tetap dapat diperiksa melalui kode verifikasi publik tanpa membuka data pribadi.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "Institution — How the Irsyads ecosystem is organised",
        title_id: "Institusi — Bagaimana ekosistem Irsyads ditata",
        paragraphs_en: &[
            "Inquire, Articulate, and Empower group the institution's public services on irsyads.com and its functional subdomains, while the founder's academic biography and CV reside independently on portfolio.irsyads.com.",
        ],
        paragraphs_id: &[
            "Inquire, Articulate, dan Empower mengelompokkan layanan publik institusi di irsyads.com dan subdomain fungsionalnya, sementara biografi akademik dan CV pendiri ditempatkan terpisah di portfolio.irsyads.com.",
        ],
        items_en: &[],
        items_id: &[],
    },
];

const CAREERS_ACTIONS: [ActionLink; 3] = [
    ActionLink {
        label_en: "Contact Irsyads",
        label_id: "Hubungi Irsyads",
        href: "/contact",
        primary: true,
    },
    ActionLink {
        label_en: "Partnerships",
        label_id: "Kemitraan",
        href: "/partnerships",
        primary: false,
    },
    ActionLink {
        label_en: "About IRSYADS",
        label_id: "Tentang IRSYADS",
        href: "/about",
        primary: false,
    },
];

const CAREERS_SECTIONS: [PageSection; 2] = [
    PageSection {
        title_en: "Current vacancy status",
        title_id: "Status lowongan saat ini",
        paragraphs_en: &[
            "There are currently no open formal vacancies. Official recruitment notices and structured contributor calls will be announced on this page with clear scope and timelines when available.",
        ],
        paragraphs_id: &[
            "Saat ini belum ada lowongan kerja formal yang dibuka. Pengumuman rekrutmen resmi dan panggilan kontributor terstruktur akan dipublikasikan di halaman ini beserta ruang lingkup dan jadwalnya apabila tersedia.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "Future contribution areas",
        title_id: "Bidang kontribusi di masa depan",
        paragraphs_en: &[
            "Educators, researchers, editors, and Rust/WebAssembly engineers who wish to introduce themselves for future institutional collaboration may send a brief note to hello@irsyads.com:",
        ],
        paragraphs_id: &[
            "Pendidik, peneliti, editor, dan pengembang Rust/WebAssembly yang ingin memperkenalkan diri untuk peluang kolaborasi institusi di masa depan dapat mengirim pesan singkat ke hello@irsyads.com:",
        ],
        items_en: &[
            "Academic & Curriculum Contributors — course authors and instructional designers.",
            "Editorial & Peer Reviewers — scholars supporting future IRSYADS Press publications.",
            "Systems & WebAssembly Engineers — contributors working with Rust, Leptos, and Cloudflare Workers.",
        ],
        items_id: &[
            "Kontributor Akademik & Kurikulum — penyusun materi ajar dan perancang pembelajaran.",
            "Editorial & Mitra Bestari — akademisi pendukung penerbitan ilmiah IRSYADS Press di masa depan.",
            "Insinyur Sistem & WebAssembly — pengembang Rust, Leptos, dan Cloudflare Workers.",
        ],
    },
];

const CONTACT_ACTIONS: [ActionLink; 4] = [
    ActionLink {
        label_en: "Email hello@irsyads.com",
        label_id: "Email hello@irsyads.com",
        href: "mailto:hello@irsyads.com",
        primary: true,
    },
    ActionLink {
        label_en: "WhatsApp Business",
        label_id: "WhatsApp Business",
        href: "https://wa.me/6285798887027",
        primary: false,
    },
    ActionLink {
        label_en: "Verify a document",
        label_id: "Verifikasi dokumen",
        href: "https://verify.irsyads.com",
        primary: false,
    },
    ActionLink {
        label_en: "Founder's portfolio",
        label_id: "Portofolio pendiri",
        href: "https://portfolio.irsyads.com",
        primary: false,
    },
];

const CONTACT_SECTIONS: [PageSection; 3] = [
    PageSection {
        title_en: "Official institutional channels",
        title_id: "Kanal resmi institusi",
        paragraphs_en: &[
            "Replies are usually sent within 1–2 working days. Please use the official channels below for institutional correspondence, learning service adoption, and document support:",
        ],
        paragraphs_id: &[
            "Balasan biasanya dikirim dalam 1–2 hari kerja. Gunakan kanal resmi di bawah ini untuk korespondensi institusi, pemanfaatan layanan pembelajaran, dan dukungan dokumen:",
        ],
        items_en: &[
            "Email: hello@irsyads.com (primary channel for institutional enquiries, partnerships, and data/refund requests).",
            "WhatsApp Business: +62 857-9888-7027 (wa.me/6285798887027).",
            "Official document requests: letters.irsyads.com/sign.",
            "Document authenticity verification: verify.irsyads.com.",
            "Registered domicile: Irsyads (NIB 2909260082357) · Purwakarta Regency, West Java, Indonesia.",
        ],
        items_id: &[
            "Email: hello@irsyads.com (kanal utama untuk pertanyaan institusi, kemitraan, serta permintaan data atau pengembalian dana).",
            "WhatsApp Business: +62 857-9888-7027 (wa.me/6285798887027).",
            "Pengajuan dokumen resmi: letters.irsyads.com/sign.",
            "Pemeriksaan keaslian dokumen: verify.irsyads.com.",
            "Domisili terdaftar: Irsyads (NIB 2909260082357) · Kabupaten Purwakarta, Jawa Barat, Indonesia.",
        ],
    },
    PageSection {
        title_en: "Common institutional topics",
        title_id: "Topik yang lazim dibahas",
        paragraphs_en: &[],
        paragraphs_id: &[],
        items_en: &[
            "Institutional partnerships and adoption of Academy or CBT examination services.",
            "Curriculum and madrasah education-technology consulting.",
            "Research collaboration, academic writing, and open educational resources.",
            "Seminar, guest lecture, and public speaking training invitations.",
            "Questions regarding official terms, pricing, privacy, or document verification.",
        ],
        items_id: &[
            "Kemitraan institusi serta pemanfaatan layanan Academy atau ujian CBT.",
            "Konsultasi kurikulum dan teknologi pendidikan madrasah.",
            "Kolaborasi riset ilmiah, penulisan bersama, dan sumber belajar terbuka.",
            "Undangan seminar, kuliah umum, dan pelatihan komunikasi publik.",
            "Pertanyaan mengenai ketentuan layanan, harga, privasi, atau verifikasi dokumen.",
        ],
    },
    PageSection {
        title_en: "Personal academic correspondence",
        title_id: "Korespondensi akademik pribadi",
        paragraphs_en: &[
            "For personal academic profile details, published research bibliography, Google Scholar/ORCID records, or CV downloads of Muhammad Irsyad Sirojul Khoeir, please visit portfolio.irsyads.com.",
        ],
        paragraphs_id: &[
            "Untuk profil akademik pribadi, daftar publikasi riset, tautan Google Scholar/ORCID, atau unduhan CV Muhammad Irsyad Sirojul Khoeir, silakan kunjungi portfolio.irsyads.com.",
        ],
        items_en: &[],
        items_id: &[],
    },
];

const PRIVACY_ACTIONS: [ActionLink; 3] = [
    ActionLink {
        label_en: "Email hello@irsyads.com",
        label_id: "Email hello@irsyads.com",
        href: "mailto:hello@irsyads.com",
        primary: true,
    },
    ActionLink {
        label_en: "Terms of Service",
        label_id: "Ketentuan Layanan",
        href: "/terms",
        primary: false,
    },
    ActionLink {
        label_en: "Services & pricing",
        label_id: "Layanan & harga",
        href: "/services",
        primary: false,
    },
];

/// Faithful institutional text ported from `apps/site/src/i18n/privacy.ts` (4 September 2026).
const PRIVACY_SECTIONS: [PageSection; 10] = [
    PageSection {
        title_en: "1. Who runs this site",
        title_id: "1. Siapa yang mengelola",
        paragraphs_en: &[
            "irsyads.com is owned and run personally by Muhammad Irsyad Sirojul Khoeir. No company, marketing team, or third party takes part in running it.",
        ],
        paragraphs_id: &[
            "Situs irsyads.com dimiliki dan dikelola secara pribadi oleh Muhammad Irsyad Sirojul Khoeir. Tidak ada perusahaan, tim pemasaran, atau pihak ketiga yang ikut mengelola isinya.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "2. What is collected",
        title_id: "2. Data yang dikumpulkan",
        paragraphs_en: &["Only what you send yourself:"],
        paragraphs_id: &["Hanya data yang Anda kirimkan sendiri:"],
        items_en: &[
            "Contact form — your name, email address, and message.",
            "Comments — your name and the comment itself. Comments are reviewed before they appear.",
            "Account & sign-in — your email address. If you sign in with Google, this site receives your Google name, email address, and profile picture. It never receives your Google password.",
        ],
        items_id: &[
            "Formulir kontak — nama, alamat email, dan isi pesan Anda.",
            "Komentar — nama dan isi komentar. Komentar ditinjau dulu sebelum tampil.",
            "Akun & login — alamat email. Bila Anda masuk memakai Google, situs ini menerima nama, alamat email, dan foto profil Google Anda. Situs ini tidak pernah menerima kata sandi Google Anda.",
        ],
    },
    PageSection {
        title_en: "3. What is never done",
        title_id: "3. Yang tidak dilakukan",
        paragraphs_en: &[],
        paragraphs_id: &[],
        items_en: &[
            "No advertising and no ad trackers.",
            "No third-party analytics — no Google Analytics or similar.",
            "Your data is never sold, rented, or traded.",
            "No marketing email. Replies are sent only to answer your message.",
        ],
        items_id: &[
            "Tidak ada iklan dan tidak ada pelacak iklan.",
            "Tidak ada layanan analitik pihak ketiga — tidak ada Google Analytics atau sejenisnya.",
            "Data Anda tidak dijual, disewakan, atau ditukar dengan pihak mana pun.",
            "Tidak ada email pemasaran. Balasan hanya dikirim untuk menjawab pesan Anda.",
        ],
    },
    PageSection {
        title_en: "4. How the data is used",
        title_id: "4. Untuk apa data dipakai",
        paragraphs_en: &[],
        paragraphs_id: &[],
        items_en: &[
            "To answer questions or requests you send.",
            "To display comments that have been approved.",
            "To recognise you when signed in, and to decide which material you may access.",
        ],
        items_id: &[
            "Membalas pertanyaan atau permintaan yang Anda kirim.",
            "Menampilkan komentar yang sudah disetujui.",
            "Mengenali Anda saat masuk, dan menentukan materi mana yang boleh Anda akses.",
        ],
    },
    PageSection {
        title_en: "5. Where the data is stored",
        title_id: "5. Di mana data disimpan",
        paragraphs_en: &[
            "Data is stored in a Supabase (PostgreSQL) database with row-level access rules, and the site is served through Cloudflare. Both are infrastructure providers — they process data on this site's behalf, not for their own purposes.",
            "Read and write access to personal data is restricted to the site owner's account.",
        ],
        paragraphs_id: &[
            "Data disimpan di basis data Supabase (PostgreSQL) dengan aturan akses baris per baris, dan situsnya dilayankan lewat Cloudflare. Keduanya penyedia infrastruktur — mereka memproses data atas nama situs ini, bukan untuk kepentingan mereka sendiri.",
            "Akses menulis dan membaca data pribadi dibatasi pada akun pemilik situs.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "6. Cookies and browser storage",
        title_id: "6. Cookie dan penyimpanan peramban",
        paragraphs_en: &[
            "This site uses no tracking cookies. Your browser stores only a sign-in session marker (so you need not sign in repeatedly) and display preferences such as dark/light theme and language. All of it disappears when you sign out or clear your browser data.",
        ],
        paragraphs_id: &[
            "Situs ini tidak memakai cookie pelacak. Yang disimpan di peramban Anda hanya: penanda sesi login (agar tidak perlu masuk berulang kali) serta pilihan tampilan seperti tema gelap/terang dan bahasa. Semuanya hilang begitu Anda keluar atau membersihkan data peramban.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "7. How long it is kept",
        title_id: "7. Berapa lama disimpan",
        paragraphs_en: &[
            "Messages and comments are kept as long as they remain a useful record of the conversation. Account data is kept while your account is active. You may request deletion at any time.",
        ],
        paragraphs_id: &[
            "Pesan dan komentar disimpan selama masih relevan sebagai arsip percakapan. Data akun disimpan selama akun Anda aktif. Anda boleh meminta penghapusan kapan saja.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "8. Your rights",
        title_id: "8. Hak Anda",
        paragraphs_en: &[],
        paragraphs_id: &[],
        items_en: &[
            "Request a copy of the data held about you.",
            "Request correction of inaccurate data.",
            "Request deletion of your account and related data.",
            "Revoke Google sign-in access at any time from your Google Account settings.",
        ],
        items_id: &[
            "Meminta salinan data Anda yang tersimpan.",
            "Meminta perbaikan data yang keliru.",
            "Meminta penghapusan akun beserta data terkait.",
            "Mencabut izin login Google kapan saja lewat pengaturan Akun Google Anda.",
        ],
    },
    PageSection {
        title_en: "9. Children",
        title_id: "9. Anak-anak",
        paragraphs_en: &[
            "This site is not intended for children under 13 and does not knowingly collect their data.",
        ],
        paragraphs_id: &[
            "Situs ini tidak ditujukan untuk anak di bawah 13 tahun dan tidak sengaja mengumpulkan data mereka.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "10. Changes to this policy",
        title_id: "10. Perubahan kebijakan",
        paragraphs_en: &[
            "If this policy changes, the date above changes with it. Significant changes will be announced on the front page.",
        ],
        paragraphs_id: &[
            "Bila kebijakan ini berubah, tanggal pembaruan di atas ikut berubah. Perubahan yang berdampak besar akan diumumkan di halaman depan.",
        ],
        items_en: &[],
        items_id: &[],
    },
];

const TERMS_ACTIONS: [ActionLink; 3] = [
    ActionLink {
        label_en: "Privacy Policy",
        label_id: "Kebijakan Privasi",
        href: "/privacy",
        primary: true,
    },
    ActionLink {
        label_en: "Services & pricing",
        label_id: "Layanan & harga",
        href: "/services",
        primary: false,
    },
    ActionLink {
        label_en: "Contact Irsyads",
        label_id: "Hubungi Irsyads",
        href: "/contact",
        primary: false,
    },
];

/// Faithful institutional legal terms ported from `apps/site/src/i18n/hukum.ts` (1 October 2026).
const TERMS_SECTIONS: [PageSection; 13] = [
    PageSection {
        title_en: "1. About Irsyads",
        title_id: "1. Tentang Irsyads",
        paragraphs_en: &[
            "Irsyads (irsyads.com and its subdomains) is an educational enterprise owned and operated by Muhammad Irsyad Sirojul Khoeir, registered under Business Identification Number (NIB) 2909260082357 (KBLI 85699, Other Educational Support Services), domiciled in Purwakarta Regency, West Java, Republic of Indonesia. By accessing or using Irsyads services, you agree to be bound by these Terms.",
        ],
        paragraphs_id: &[
            "Irsyads (irsyads.com dan subdomainnya) adalah usaha perorangan milik Muhammad Irsyad Sirojul Khoeir, terdaftar dengan Nomor Induk Berusaha 2909260082357 (KBLI 85699, Kegiatan Penunjang Pendidikan Lainnya), berkedudukan di Kabupaten Purwakarta, Jawa Barat. Dengan menggunakan layanan Irsyads, Anda menyetujui syarat ini.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "2. Services",
        title_id: "2. Layanan",
        paragraphs_en: &[
            "Irsyads provides open study materials, online learning courses (Irsyads Academy), computer-based testing services (Irsyads CBT), official letter issuance (Irsyads Letters), digital document verification (Irsyads Verify), and associated productivity tools. Features may be modified, expanded, or discontinued to improve service quality.",
        ],
        paragraphs_id: &[
            "Irsyads menyediakan materi belajar, kelas daring (Irsyads Academy), ujian berbasis komputer (Irsyads CBT), pengajuan surat (Irsyads Letters), pemeriksaan keaslian dokumen (Irsyads Verify), dan aplikasi pendukung. Fitur dapat berubah, ditambah, atau dihentikan untuk perbaikan layanan.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "3. Accounts",
        title_id: "3. Akun",
        paragraphs_en: &[
            "Certain services require an Irsyads ID account. You are solely responsible for maintaining the confidentiality of your account credentials and for all activities that occur under your account. You agree to provide accurate and truthful information. We reserve the right to suspend or terminate accounts subjected to misuse.",
        ],
        paragraphs_id: &[
            "Sebagian layanan memerlukan akun Irsyads ID. Anda bertanggung jawab menjaga kerahasiaan akses akun dan atas semua aktivitas di akun Anda. Data yang Anda berikan harus benar. Kami dapat menangguhkan akun yang disalahgunakan.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "4. Acceptable Use",
        title_id: "4. Penggunaan yang wajar",
        paragraphs_en: &["You agree not to engage in any of the following prohibited activities:"],
        paragraphs_id: &["Anda tidak boleh:"],
        items_en: &[
            "Attempting to gain unauthorized access to data or accounts belonging to other individuals;",
            "Disrupting, overburdening, or conducting unauthorized security penetration testing on our systems;",
            "Engaging in academic dishonesty during examinations, including unauthorized sharing of questions, access tokens, or test participant cards;",
            "Uploading or transmitting content that violates applicable law, infringes upon third-party rights, or breaches public decency.",
        ],
        items_id: &[
            "mencoba mengakses data atau akun orang lain;",
            "mengganggu, membebani, atau menguji keamanan sistem tanpa izin;",
            "berbuat curang dalam ujian, termasuk berbagi soal, token, atau kartu ujian;",
            "mengunggah konten yang melanggar hukum, hak orang lain, atau norma kesusilaan.",
        ],
    },
    PageSection {
        title_en: "5. Examinations (CBT)",
        title_id: "5. Ujian (CBT)",
        paragraphs_en: &[
            "Official assessments may mandate the use of Safe Exam Browser and proctoring mechanisms. Any violation of examination rules may be recorded and reported directly to the presiding examination organizers (schools or instructors), who hold exclusive authority regarding academic grades and disciplinary sanctions.",
        ],
        paragraphs_id: &[
            "Ujian resmi dapat mewajibkan Safe Exam Browser dan pengawasan. Pelanggaran tata tertib ujian dapat dicatat dan dilaporkan kepada penyelenggara ujian (sekolah atau pengajar), yang berwenang atas nilai dan sanksinya.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "6. Intellectual Property & Copyright",
        title_id: "6. Hak cipta",
        paragraphs_en: &[
            "All instructional materials, manuscripts, visual designs, and software developed by Irsyads are protected under copyright law. You are permitted to read, cite with proper attribution, and use these materials for personal non-commercial study. Any reproduction, distribution, or resale requires prior written authorization.",
            "Any work or content you upload remains your intellectual property; you grant Irsyads a limited license to store, process, and display such content strictly as necessary for operating the services.",
        ],
        paragraphs_id: &[
            "Materi, naskah, desain, dan perangkat lunak Irsyads dilindungi hak cipta. Anda boleh membaca, mengutip dengan menyebut sumber, dan menggunakannya untuk belajar pribadi. Menyalin untuk dijual atau diterbitkan ulang memerlukan izin tertulis.",
            "Karya yang Anda unggah tetap milik Anda; Anda memberi Irsyads izin menyimpan dan menampilkannya sebatas untuk menjalankan layanan.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "7. Payments",
        title_id: "7. Pembayaran",
        paragraphs_en: &[
            "All fees are quoted in Indonesian Rupiah (IDR) prior to final transaction confirmation. Payments are processed via QRIS, bank transfer, supported digital wallets (via QRIS), or PayPal.",
            "Always verify the recipient name before finalizing payment: DEIRSYAD (for QRIS transactions) or Muhammad Irsyad Sirojul Khoeir (for bank transfers). We never request payments directed to any other recipient name.",
        ],
        paragraphs_id: &[
            "Harga dicantumkan dalam Rupiah sebelum pembayaran. Pembayaran diproses melalui QRIS, transfer bank, dompet digital (melalui QRIS), atau PayPal.",
            "Periksa nama penerima sebelum membayar: DEIRSYAD (QRIS) atau Muhammad Irsyad Sirojul Khoeir (rekening). Kami tidak pernah meminta pembayaran ke nama lain.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "8. Voluntary Support (Donations)",
        title_id: "8. Dukungan sukarela (donasi)",
        paragraphs_en: &[
            "Financial support provided through our donation facilities is voluntary, confers no entitlement to specialized commercial deliverables, and is dedicated to sustaining open educational materials and Irsyads services. Donations are non-refundable, except in verified cases of erroneous transfer or duplicate payment as set forth in our Refund Policy.",
        ],
        paragraphs_id: &[
            "Dukungan bersifat sukarela, tidak memberi hak atas layanan tertentu, dan digunakan untuk pengembangan materi dan layanan pendidikan Irsyads. Dukungan tidak dapat dikembalikan, kecuali salah transfer atau pembayaran ganda sebagaimana diatur dalam Kebijakan Pengembalian Dana.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "9. Refund Policy",
        title_id: "9. Pengembalian dana",
        paragraphs_en: &[
            "Refunds are governed by the Irsyads Refund Policy (irsyads.com/pengembalian), which constitutes an integral part of these Terms.",
        ],
        paragraphs_id: &[
            "Diatur dalam Kebijakan Pengembalian Dana (irsyads.com/pengembalian), yang merupakan bagian dari syarat ini.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "10. Privacy",
        title_id: "10. Privasi",
        paragraphs_en: &[
            "The processing of personal data is governed by our Privacy Policy (irsyads.com/privasi).",
        ],
        paragraphs_id: &[
            "Pengolahan data pribadi mengikuti Kebijakan Privasi (irsyads.com/privasi).",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "11. Limitation of Liability",
        title_id: "11. Batasan tanggung jawab",
        paragraphs_en: &[
            "Services are provided on an 'as is' and 'as available' basis. While we strive to ensure high reliability and security, uninterrupted service is not warranted. To the maximum extent permitted by applicable law, our aggregate liability for any loss arising from paid services is limited to the amount paid by you for the specific service in question.",
        ],
        paragraphs_id: &[
            "Layanan disediakan sebagaimana adanya. Kami berupaya menjaga layanan tetap tersedia dan aman, tetapi tidak menjamin bebas gangguan. Sejauh diizinkan hukum, tanggung jawab kami atas kerugian yang timbul dari layanan berbayar dibatasi sebesar jumlah yang Anda bayarkan untuk layanan tersebut.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "12. Amendments",
        title_id: "12. Perubahan",
        paragraphs_en: &[
            "These Terms may be revised from time to time; the effective date of the latest update is displayed above. Material modifications will be announced on the website or communicated via account email.",
        ],
        paragraphs_id: &[
            "Syarat ini dapat diperbarui; tanggal pembaruan tercantum di atas. Perubahan penting diumumkan di situs atau lewat email akun.",
        ],
        items_en: &[],
        items_id: &[],
    },
    PageSection {
        title_en: "13. Governing Law & Dispute Resolution",
        title_id: "13. Hukum & sengketa",
        paragraphs_en: &[
            "These Terms shall be governed by and construed in accordance with the laws of the Republic of Indonesia. Any disputes arising hereunder shall first be submitted to good-faith mutual deliberation; failing amicable resolution, the dispute shall be resolved through the District Court of Purwakarta (Pengadilan Negeri Purwakarta).",
        ],
        paragraphs_id: &[
            "Syarat ini tunduk pada hukum Republik Indonesia. Sengketa diselesaikan secara musyawarah terlebih dahulu; bila tidak tercapai, melalui Pengadilan Negeri Purwakarta.",
        ],
        items_en: &[],
        items_id: &[],
    },
];

pub const INSTITUTIONAL_PAGES: [PageContent; 12] = [
    PageContent {
        path: "/about",
        eyebrow_en: "Institutional Profile",
        eyebrow_id: "Profil Institusi",
        title_en: "About IRSYADS",
        title_id: "Tentang IRSYADS",
        summary_en: "IRSYADS is an independent educational, research, and digital knowledge institution developing structured learning services, digital tools, scholarly publishing, and verifiable official records.",
        summary_id: "IRSYADS adalah institusi pendidikan, penelitian, dan pengelolaan pengetahuan digital independen yang mengembangkan layanan pembelajaran terstruktur, alat digital, penerbitan ilmiah, serta verifikasi dokumen resmi.",
        meta_en: Some("Business ID (NIB) 2909260082357 · Institutional portal"),
        meta_id: Some("NIB 2909260082357 · Portal resmi institusi"),
        actions: &ABOUT_ACTIONS,
        highlights_en: [
            "Institution First — irsyads.com serves solely as the official institutional home, separate from the founder's personal academic portfolio.",
            "Academic Rigour — research, publishing, and preservation follow transparent scholarly ethics and verifiable credentials.",
            "Modern Engineering — built on a unified Rust and WebAssembly modular architecture for long-term reliability.",
        ],
        highlights_id: [
            "Institution First — irsyads.com berperan penuh sebagai rumah resmi institusi, terpisah dari portofolio akademik pribadi pendiri.",
            "Ketelitian Akademik — penelitian, penerbitan, dan preservasi mengikuti etika ilmiah yang transparan dan kredensial terverifikasi.",
            "Rekayasa Modern — dibangun di atas arsitektur modular Rust dan WebAssembly untuk keandalan jangka panjang.",
        ],
        table: None,
        sections: &ABOUT_SECTIONS,
        show_ecosystem_directory: false,
        show_contact_composer: false,
        note_en: Some("Institutional correspondence: hello@irsyads.com"),
        note_id: Some("Korespondensi institusi: hello@irsyads.com"),
    },
    PageContent {
        path: "/vision",
        eyebrow_en: "Direction",
        eyebrow_id: "Arah Institusi",
        title_en: "Vision and Mission",
        title_id: "Visi dan Misi",
        summary_en: "Guided by the principle Inquire · Articulate · Empower, IRSYADS advances rigorous inquiry, clear scholarly articulation, and accessible digital tools.",
        summary_id: "Berlandaskan prinsip Inquire · Articulate · Empower, IRSYADS mendorong penyelidikan ilmiah yang cermat, artikulasi pengetahuan yang jernih, dan perangkat digital yang mudah diakses.",
        meta_en: Some("Inquire · Articulate · Empower"),
        meta_id: Some("Inquire · Articulate · Empower"),
        actions: &VISION_ACTIONS,
        highlights_en: [
            "Inquire — cultivate disciplined research, critical reading, and evidence-based inquiry.",
            "Articulate — publish clear, accessible scholarship across journals, books, and open knowledge repositories.",
            "Empower — equip educators, students, schools, and communities with practical, reliable digital tools.",
        ],
        highlights_id: [
            "Inquire — menumbuhkan riset yang disiplin, pembacaan kritis, dan penyelidikan berbasis bukti.",
            "Articulate — menerbitkan karya ilmiah yang jernih melalui jurnal, buku, dan repositori pengetahuan terbuka.",
            "Empower — membekali pendidik, pelajar, sekolah, dan komunitas dengan perangkat digital yang andal.",
        ],
        table: None,
        sections: &VISION_SECTIONS,
        show_ecosystem_directory: false,
        show_contact_composer: false,
        note_en: None,
        note_id: None,
    },
    PageContent {
        path: "/governance",
        eyebrow_en: "Accountability",
        eyebrow_id: "Tata Kelola",
        title_en: "Institutional Governance",
        title_id: "Tata Kelola Institusi",
        summary_en: "Clear separation between institutional stewardship, personal academic identity, data domains, and administrative access control.",
        summary_id: "Pemisahan tegas antara tata kelola institusi, identitas akademik pribadi, isolasi domain data, serta pengendalian akses administratif.",
        meta_en: Some("Unified Governance · Modular Services"),
        meta_id: Some("Tata Kelola Terpadu · Layanan Modular"),
        actions: &GOVERNANCE_ACTIONS,
        highlights_en: [
            "Centralised Identity & RBAC — every platform authenticates through IRSYADS ID with least-privilege permissions.",
            "Logical Data Isolation — personal financial data, examination records, and institutional records are strictly separated.",
            "Auditability — administrative operations are governed through a dedicated console with non-sensitive audit trails.",
        ],
        highlights_id: [
            "Identitas Terpusat & RBAC — seluruh layanan menggunakan IRSYADS ID dengan prinsip hak akses minimum.",
            "Isolasi Data Logis — data keuangan pribadi, catatan ujian, dan data institusi dipisahkan secara ketat.",
            "Akuntabilitas Audit — pengelolaan lintas layanan dijalankan lewat konsol khusus dengan jejak audit.",
        ],
        table: None,
        sections: &GOVERNANCE_SECTIONS,
        show_ecosystem_directory: false,
        show_contact_composer: false,
        note_en: Some("Questions regarding institutional governance or policies: hello@irsyads.com"),
        note_id: Some("Pertanyaan terkait tata kelola atau kebijakan institusi: hello@irsyads.com"),
    },
    PageContent {
        path: "/leadership",
        eyebrow_en: "Organisation",
        eyebrow_id: "Struktur Organisasi",
        title_en: "Leadership and Organisational Structure",
        title_id: "Kepemimpinan dan Struktur Organisasi",
        summary_en: "Institutional stewardship, functional structure, and clear separation between institutional administration and the founder's personal academic portfolio.",
        summary_id: "Pengelolaan institusi, struktur fungsi, dan pemisahan tegas antara administrasi institusi dengan portofolio akademik pribadi pendiri.",
        meta_en: Some("Founder & Steward: Muhammad Irsyad Sirojul Khoeir"),
        meta_id: Some("Pendiri & Pengelola: Muhammad Irsyad Sirojul Khoeir"),
        actions: &LEADERSHIP_ACTIONS,
        highlights_en: [
            "Institutional Stewardship — oversees strategic direction, partnerships, and digital ecosystem governance.",
            "Academic & Editorial Oversight — safeguards curriculum standards, assessment integrity, and publication ethics.",
            "Founder Profile — personal academic biography and CV are maintained independently at portfolio.irsyads.com.",
        ],
        highlights_id: [
            "Pengelolaan Institusi — mengarahkan strategi, kemitraan, dan tata kelola ekosistem digital.",
            "Pengawasan Akademik & Editorial — menjaga standar kurikulum, integritas evaluasi, dan etika publikasi.",
            "Profil Pendiri — biografi akademik dan CV pribadi dikelola terpisah di portfolio.irsyads.com.",
        ],
        table: None,
        sections: &LEADERSHIP_SECTIONS,
        show_ecosystem_directory: false,
        show_contact_composer: false,
        note_en: None,
        note_id: None,
    },
    PageContent {
        path: "/programmes",
        eyebrow_en: "Initiatives",
        eyebrow_id: "Program",
        title_en: "Programmes and Initiatives",
        title_id: "Program dan Inisiatif",
        summary_en: "Core learning, examination, correspondence, and verification initiatives alongside planned academic ecosystem portals.",
        summary_id: "Inisiatif utama di bidang pembelajaran, ujian, korespondensi, dan verifikasi berdampingan dengan portal akademik yang direncanakan.",
        meta_en: Some("Core programme areas · Planned academic portals"),
        meta_id: Some("Bidang program utama · Portal akademik dalam rencana"),
        actions: &PROGRAMMES_ACTIONS,
        highlights_en: [
            "Academy & Curriculum — open courses, classroom management, and structured competency development.",
            "Assessment & Verification — computer-based examinations and publicly checkable official records.",
            "Research, Press & Library — planned standalone academic portals for studies, journals, and open preservation.",
        ],
        highlights_id: [
            "Academy & Kurikulum — kelas terbuka, pengelolaan kelas, dan pengembangan kompetensi terstruktur.",
            "Evaluasi & Verifikasi — ujian berbasis komputer dan dokumen resmi yang dapat diverifikasi publik.",
            "Research, Press & Library — portal akademik mandiri yang direncanakan untuk riset, jurnal, dan preservasi terbuka.",
        ],
        table: None,
        sections: &PROGRAMMES_SECTIONS,
        show_ecosystem_directory: false,
        show_contact_composer: false,
        note_en: None,
        note_id: None,
    },
    PageContent {
        path: "/services",
        eyebrow_en: "Digital Infrastructure",
        eyebrow_id: "Layanan Digital",
        title_en: "Services and Ecosystem",
        title_id: "Layanan dan Ekosistem",
        summary_en: "Irsyads provides educational study resources, online courses, computer-based examination platforms, and document verification. Most services are accessible free of charge.",
        summary_id: "Irsyads menyediakan materi belajar, kelas daring, layanan ujian berbasis komputer, serta verifikasi dokumen. Sebagian besar dapat digunakan tanpa biaya.",
        meta_en: Some("Last updated: 1 October 2026 · Business ID (NIB) 2909260082357"),
        meta_id: Some("Terakhir diperbarui: 1 Oktober 2026 · NIB 2909260082357"),
        actions: &SERVICES_ACTIONS,
        highlights_en: [
            "Learning & Assessment — academy.irsyads.com and cbt.irsyads.com (transitioning to exam.irsyads.com).",
            "Correspondence & Trust — letters.irsyads.com, verify.irsyads.com, and id.irsyads.com.",
            "Knowledge & Tools — open study resources, practical tools, and planned Research, Press, and Library portals.",
        ],
        highlights_id: [
            "Pembelajaran & Evaluasi — academy.irsyads.com dan cbt.irsyads.com (bertransisi ke exam.irsyads.com).",
            "Korespondensi & Verifikasi — letters.irsyads.com, verify.irsyads.com, dan id.irsyads.com.",
            "Pengetahuan & Alat Digital — materi terbuka, utilitas praktis, serta rencana portal Research, Press, dan Library.",
        ],
        table: Some(SERVICES_TABLE),
        sections: &SERVICES_SECTIONS,
        show_ecosystem_directory: true,
        show_contact_composer: false,
        note_en: Some("Questions about services, pricing, or payments: hello@irsyads.com · Purwakarta Regency, West Java"),
        note_id: Some("Pertanyaan tentang layanan, harga, atau pembayaran: hello@irsyads.com · Kabupaten Purwakarta, Jawa Barat"),
    },
    PageContent {
        path: "/partnerships",
        eyebrow_en: "Collaboration",
        eyebrow_id: "Kemitraan",
        title_en: "Institutional Partnerships",
        title_id: "Kemitraan Institusi",
        summary_en: "Open collaboration pathways for schools, madrasahs, universities, and scholarly communities seeking structured learning tools or research exchange.",
        summary_id: "Ruang kolaborasi terbuka bagi sekolah, madrasah, perguruan tinggi, dan komunitas ilmiah untuk perangkat pembelajaran maupun pertukaran riset.",
        meta_en: Some("Open for institutional enquiries · hello@irsyads.com"),
        meta_id: Some("Terbuka untuk penjajakan institusi · hello@irsyads.com"),
        actions: &PARTNERSHIPS_ACTIONS,
        highlights_en: [
            "Schools & Madrasahs — curriculum consulting, teacher support, and digital examination infrastructure.",
            "Universities & Researchers — joint research, co-authoring, and scholarly knowledge exchange.",
            "Community Programmes — seminars, guest lectures, and public speaking or literacy workshops.",
        ],
        highlights_id: [
            "Sekolah & Madrasah — konsultasi kurikulum, dukungan guru, dan infrastruktur ujian digital.",
            "Perguruan Tinggi & Peneliti — riset bersama, penulisan kolaboratif, dan pertukaran pengetahuan ilmiah.",
            "Program Komunitas — seminar, kuliah umum, serta pelatihan komunikasi publik dan literasi.",
        ],
        table: None,
        sections: &PARTNERSHIPS_SECTIONS,
        show_ecosystem_directory: false,
        show_contact_composer: false,
        note_en: None,
        note_id: None,
    },
    PageContent {
        path: "/news",
        eyebrow_en: "Institutional Briefs",
        eyebrow_id: "Berita & Catatan",
        title_en: "News and Institutional Briefs",
        title_id: "Berita dan Catatan Institusi",
        summary_en: "Architecture notes and institutional updates documenting the IRSYADS transition towards a unified Rust and WebAssembly ecosystem.",
        summary_id: "Catatan arsitektur dan pembaruan institusi yang mendokumentasikan transisi IRSYADS menuju ekosistem terpadu berbasis Rust dan WebAssembly.",
        meta_en: Some("Status: No dated press releases published yet · Architecture briefs active"),
        meta_id: Some("Status: Belum ada siaran pers bertanggal · Catatan arsitektur aktif"),
        actions: &NEWS_ACTIONS,
        highlights_en: [
            "Unified Modular Architecture — moving towards a cohesive Rust and WebAssembly ecosystem.",
            "Institutional Separation — irsyads.com dedicated to institutional identity; personal profile separated to portfolio.irsyads.com.",
            "Academic Ecosystem Roadmap — dedicated portals planned for Research, Press, and Library.",
        ],
        highlights_id: [
            "Arsitektur Modular Terpadu — menuju ekosistem yang kohesif berbasis Rust dan WebAssembly.",
            "Pemisahan Identitas — irsyads.com khusus untuk institusi; profil pribadi dipisahkan ke portfolio.irsyads.com.",
            "Peta Jalan Ekosistem Akademik — portal khusus yang direncanakan untuk Research, Press, dan Library.",
        ],
        table: None,
        sections: &NEWS_SECTIONS,
        show_ecosystem_directory: false,
        show_contact_composer: false,
        note_en: None,
        note_id: None,
    },
    PageContent {
        path: "/careers",
        eyebrow_en: "Opportunities",
        eyebrow_id: "Karier",
        title_en: "Career Opportunities",
        title_id: "Peluang Karier",
        summary_en: "Information on institutional openings and future contributor pathways for educators, researchers, editors, and Rust/WebAssembly engineers.",
        summary_id: "Informasi lowongan institusi dan jalur kontribusi di masa depan bagi pendidik, peneliti, editor, dan pengembang Rust/WebAssembly.",
        meta_en: Some("Status: No open formal vacancies at present"),
        meta_id: Some("Status: Belum ada lowongan formal yang dibuka saat ini"),
        actions: &CAREERS_ACTIONS,
        highlights_en: [
            "Academic & Curriculum Contributors — educators passionate about structured, high-integrity learning.",
            "Editorial & Peer Reviewers — scholars committed to ethical academic publishing.",
            "Systems & WebAssembly Engineers — builders working with Rust, Leptos, and Cloudflare Workers.",
        ],
        highlights_id: [
            "Kontributor Akademik & Kurikulum — pendidik yang peduli pada pembelajaran terstruktur dan berintegritas.",
            "Editorial & Mitra Bestari — akademisi yang berkomitmen pada etika penerbitan ilmiah.",
            "Insinyur Sistem & WebAssembly — pengembang Rust, Leptos, dan Cloudflare Workers.",
        ],
        table: None,
        sections: &CAREERS_SECTIONS,
        show_ecosystem_directory: false,
        show_contact_composer: false,
        note_en: Some("General introductions for future collaboration: hello@irsyads.com"),
        note_id: Some("Perkenalan untuk kolaborasi di masa depan: hello@irsyads.com"),
    },
    PageContent {
        path: "/contact",
        eyebrow_en: "Communication",
        eyebrow_id: "Kontak Resmi",
        title_en: "Institutional Contact",
        title_id: "Kontak Institusi",
        summary_en: "For institutional partnerships, adoption of learning services, document verification support, and general correspondence.",
        summary_id: "Untuk kemitraan institusi, penggunaan layanan pembelajaran, dukungan verifikasi dokumen, dan korespondensi umum.",
        meta_en: Some("Replies usually within 1–2 working days · hello@irsyads.com"),
        meta_id: Some("Balasan biasanya dalam 1–2 hari kerja · hello@irsyads.com"),
        actions: &CONTACT_ACTIONS,
        highlights_en: [
            "Institutional Enquiries — email hello@irsyads.com or message WhatsApp Business for partnerships and support.",
            "Credential Verification — validate official documents directly via verify.irsyads.com.",
            "Founder Correspondence — personal academic profile and invitations are maintained at portfolio.irsyads.com.",
        ],
        highlights_id: [
            "Pertanyaan Institusi — kirim email ke hello@irsyads.com atau hubungi WhatsApp Business untuk kemitraan dan bantuan.",
            "Verifikasi Kredensial — periksa keaslian dokumen resmi langsung melalui verify.irsyads.com.",
            "Korespondensi Pendiri — profil akademik dan undangan pribadi dikelola di portfolio.irsyads.com.",
        ],
        table: None,
        sections: &CONTACT_SECTIONS,
        show_ecosystem_directory: false,
        show_contact_composer: true,
        note_en: Some("Irsyads · NIB 2909260082357 · Purwakarta Regency, West Java, Indonesia"),
        note_id: Some("Irsyads · NIB 2909260082357 · Kabupaten Purwakarta, Jawa Barat, Indonesia"),
    },
    PageContent {
        path: "/privacy",
        eyebrow_en: "Privacy Policy",
        eyebrow_id: "Kebijakan Privasi",
        title_en: "Your Data on This Site",
        title_id: "Data Anda di Situs Ini",
        summary_en: "This site is run for academic and educational purposes. Little data is collected, the purpose is clear, and none of it is sold.",
        summary_id: "Situs ini dikelola untuk keperluan akademik dan pendidikan. Datanya sedikit, tujuannya jelas, dan tidak dijual ke siapa pun.",
        meta_en: Some("Last updated: 4 September 2026"),
        meta_id: Some("Terakhir diperbarui: 4 September 2026"),
        actions: &PRIVACY_ACTIONS,
        highlights_en: [
            "Minimal Collection — only data you send yourself (contact messages, comments, or sign-in email).",
            "No Trackers or Ads — no advertising, no third-party analytics, and no selling or trading of data.",
            "Your Rights — request a copy, correction, or deletion of your data at any time via hello@irsyads.com.",
        ],
        highlights_id: [
            "Pengumpulan Minimal — hanya data yang Anda kirimkan sendiri (pesan kontak, komentar, atau email login).",
            "Tanpa Pelacak & Iklan — tidak ada iklan, tidak ada analitik pihak ketiga, dan data tidak pernah dijual.",
            "Hak Anda — minta salinan, perbaikan, atau penghapusan data kapan saja melalui hello@irsyads.com.",
        ],
        table: None,
        sections: &PRIVACY_SECTIONS,
        show_ecosystem_directory: false,
        show_contact_composer: false,
        note_en: Some("Questions or data deletion requests: email hello@irsyads.com. Deletion requests are handled within 30 days."),
        note_id: Some("Pertanyaan atau permintaan penghapusan data: kirim email ke hello@irsyads.com. Permintaan penghapusan data diproses dalam 30 hari."),
    },
    PageContent {
        path: "/terms",
        eyebrow_en: "Terms & Conditions",
        eyebrow_id: "Syarat & Ketentuan",
        title_en: "Terms of Service",
        title_id: "Syarat dan Ketentuan",
        summary_en: "Terms governing the use of irsyads.com and all Irsyads services, including user accounts, examinations, intellectual property, and payments.",
        summary_id: "Ketentuan penggunaan irsyads.com dan seluruh layanan Irsyads, termasuk akun, ujian, hak cipta, dan pembayaran.",
        meta_en: Some("Last updated: 1 October 2026 · Business ID (NIB) 2909260082357"),
        meta_id: Some("Terakhir diperbarui: 1 Oktober 2026 · NIB 2909260082357"),
        actions: &TERMS_ACTIONS,
        highlights_en: [
            "Registered Educational Enterprise — NIB 2909260082357 (KBLI 85699), governed by the laws of the Republic of Indonesia.",
            "Fair Use & Exam Integrity — strict prohibition of unauthorised access, abuse, or cheating in CBT examinations.",
            "Transparent Payments & Refunds — fees quoted in IDR prior to payment; verified recipient DEIRSYAD (QRIS) or Muhammad Irsyad Sirojul Khoeir.",
        ],
        highlights_id: [
            "Usaha Penunjang Pendidikan Terdaftar — NIB 2909260082357 (KBLI 85699), tunduk pada hukum Republik Indonesia.",
            "Penggunaan Wajar & Integritas Ujian — larangan akses tidak sah, penyalahgunaan sistem, atau kecurangan ujian CBT.",
            "Pembayaran & Pengembalian Transparan — harga dalam Rupiah sebelum bayar; penerima resmi DEIRSYAD (QRIS) atau Muhammad Irsyad Sirojul Khoeir.",
        ],
        table: None,
        sections: &TERMS_SECTIONS,
        show_ecosystem_directory: false,
        show_contact_composer: false,
        note_en: Some("Questions about these terms, payments, or refunds: hello@irsyads.com · Irsyads, Purwakarta Regency, West Java"),
        note_id: Some("Pertanyaan tentang syarat ini, pembayaran, atau pengembalian dana: hello@irsyads.com · Irsyads, Kabupaten Purwakarta, Jawa Barat"),
    },
];

#[must_use]
pub fn find_page(path: &str) -> Option<PageContent> {
    INSTITUTIONAL_PAGES.into_iter().find(|p| p.path == path)
}
