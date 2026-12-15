//! Arabic and Mandarin institutional contact and privacy copy.
//!
//! Privacy text follows apps/site/src/i18n/privacy.ts. Contact copy follows
//! the institutional scope and local email-draft workflow of this application.

use irsyads_core::Locale;

#[derive(Clone, Copy)]
pub(crate) struct LocalSection {
    pub title: &'static str,
    pub paragraphs: &'static [&'static str],
    pub items: &'static [&'static str],
}

pub(crate) struct LocalPage {
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub meta: &'static str,
    pub highlights: [&'static str; 3],
    pub sections: &'static [LocalSection],
    pub note: &'static str,
    pub note_title: Option<&'static str>,
}

pub(crate) fn page(path: &str, locale: Locale) -> Option<&'static LocalPage> {
    match (path, locale) {
        ("/contact", Locale::Ar) => Some(&CONTACT_AR),
        ("/contact", Locale::Zh) => Some(&CONTACT_ZH),
        ("/privacy", Locale::Ar) => Some(&PRIVACY_AR),
        ("/privacy", Locale::Zh) => Some(&PRIVACY_ZH),
        _ => None,
    }
}

pub(crate) fn action_label(href: &str, locale: Locale) -> Option<&'static str> {
    let (ar, zh) = match href {
        "mailto:hello@irsyads.com" => ("راسل hello@irsyads.com", "发送邮件至 hello@irsyads.com"),
        "https://wa.me/6285798887027" => ("واتساب للأعمال", "WhatsApp 商务版"),
        "https://verify.irsyads.com" => ("تحقق من وثيقة", "验证文件"),
        "https://portfolio.irsyads.com" => ("الملف الشخصي للمؤسس", "创始人作品集"),
        "/terms" => ("شروط الخدمة", "服务条款"),
        "/services" => ("الخدمات والأسعار", "服务与价格"),
        _ => return None,
    };
    match locale {
        Locale::Ar => Some(ar),
        Locale::Zh => Some(zh),
        _ => None,
    }
}

const CONTACT_AR_SECTIONS: &[LocalSection] = &[
    LocalSection {
        title: "القنوات الرسمية للمؤسسة",
        paragraphs: &[
            "يُرسَل الرد عادةً خلال يوم إلى يومَي عمل. يُرجى استخدام القنوات الرسمية أدناه للمراسلات المؤسسية، والاستفادة من الخدمات التعليمية، والحصول على الدعم المتعلق بالوثائق:",
        ],
        items: &[
            "البريد الإلكتروني: hello@irsyads.com (القناة الرئيسية للاستفسارات المؤسسية والشراكات وطلبات البيانات أو استرداد الأموال).",
            "واتساب للأعمال: +62 857-9888-7027 (wa.me/6285798887027).",
            "طلبات الوثائق الرسمية: letters.irsyads.com/sign.",
            "التحقق من أصالة الوثائق: verify.irsyads.com.",
            "الموطن المسجَّل: Irsyads (رقم تعريف الأعمال NIB 2909260082357) · محافظة بورواكارتا، جاوة الغربية، إندونيسيا.",
        ],
    },
    LocalSection {
        title: "الموضوعات المؤسسية الشائعة",
        paragraphs: &[],
        items: &[
            "الشراكات المؤسسية والاستفادة من خدمات Academy أو اختبارات CBT.",
            "الاستشارات في المناهج وتقنيات التعليم في المدارس الدينية.",
            "التعاون البحثي العلمي، والتأليف المشترك، والمصادر التعليمية المفتوحة.",
            "دعوات الندوات والمحاضرات العامة والتدريب على التواصل العام.",
            "أسئلة حول شروط الخدمة والأسعار والخصوصية أو التحقق من الوثائق.",
        ],
    },
    LocalSection {
        title: "المراسلات الأكاديمية الشخصية",
        paragraphs: &[
            "للاطلاع على الملف الأكاديمي الشخصي لمحمد إرشاد سيرجول خوير، وقائمة منشوراته البحثية، وروابط Google Scholar/ORCID، أو لتنزيل سيرته الذاتية، يُرجى زيارة portfolio.irsyads.com.",
        ],
        items: &[],
    },
];

const CONTACT_ZH_SECTIONS: &[LocalSection] = &[
    LocalSection {
        title: "机构官方渠道",
        paragraphs: &[
            "通常会在1–2个工作日内回复。机构往来、学习服务采用及文件支持事宜，请使用以下官方渠道：",
        ],
        items: &[
            "电子邮件：hello@irsyads.com（机构咨询、合作伙伴关系以及数据或退款申请的主要渠道）。",
            "WhatsApp Business：+62 857-9888-7027（wa.me/6285798887027）。",
            "官方文件申请：letters.irsyads.com/sign。",
            "文件真伪核验：verify.irsyads.com。",
            "注册地址：Irsyads（NIB 2909260082357）· 印度尼西亚西爪哇省普尔瓦卡尔塔县。",
        ],
    },
    LocalSection {
        title: "常见机构事务",
        paragraphs: &[],
        items: &[
            "机构合作，以及采用 Academy 或 CBT 考试服务。",
            "课程与伊斯兰学校（madrasah）教育技术咨询。",
            "科研合作、合作撰写及开放教育资源。",
            "研讨会、公开讲座及公共沟通培训邀请。",
            "有关服务条款、价格、隐私或文件核验的问题。",
        ],
    },
    LocalSection {
        title: "个人学术往来",
        paragraphs: &[
            "如需了解 Muhammad Irsyad Sirojul Khoeir 的个人学术简介、已发表研究文献目录、Google Scholar/ORCID 链接，或下载其简历，请访问 portfolio.irsyads.com。",
        ],
        items: &[],
    },
];

const CONTACT_AR: LocalPage = LocalPage {
    eyebrow: "اتصل بنا",
    title: "التواصل المؤسسي",
    summary: "للشراكات المؤسسية، والاستفادة من الخدمات التعليمية، ودعم التحقق من الوثائق، والمراسلات العامة.",
    meta: "الرد عادةً خلال يوم إلى يومَي عمل · hello@irsyads.com",
    note: "Irsyads · رقم تعريف الأعمال NIB 2909260082357 · محافظة بورواكارتا، جاوة الغربية، إندونيسيا",
    highlights: ["للاستفسارات والشراكات المؤسسية، راسل hello@irsyads.com أو استخدم واتساب للأعمال.", "تحقق من أصالة الوثائق الرسمية مباشرةً عبر verify.irsyads.com.", "الملف الأكاديمي للمؤسس والمراسلات الشخصية متاحة عبر portfolio.irsyads.com."],
    sections: CONTACT_AR_SECTIONS,
    note_title: None,
};

const PRIVACY_AR: LocalPage = LocalPage {
    eyebrow: "سياسة الخصوصية",
    title: "بياناتك في هذا الموقع",
    summary: "يدير هذا الموقع شخص واحد لأغراض أكاديمية. البيانات المجموعة قليلة، والغرض منها واضح، ولا تُباع لأحد.",
    meta: "آخر تحديث: ٤ سبتمبر ٢٠٢٦",
    note: "راسل العنوان أدناه. وتُعالَج طلبات الحذف خلال ثلاثين يومًا.",
    highlights: ["جمع محدود للبيانات — نحتفظ فقط بما ترسله بنفسك، مثل رسائل التواصل والتعليقات وبريد تسجيل الدخول.", "لا أدوات تتبع أو إعلانات — لا تحليلات من جهات خارجية ولا بيع للبيانات.", "يمكنك طلب نسخة من بياناتك أو تصحيحها أو حذفها عبر hello@irsyads.com."],
    note_title: Some("الأسئلة وطلبات حذف البيانات"),
    sections: &[
        LocalSection {
            title: "من يدير هذا الموقع",
            paragraphs: &["موقع irsyads.com مملوك ومُدار شخصيًا من محمد إرشاد سراج الخير. لا تشارك في إدارته أي شركة أو فريق تسويق أو طرف ثالث."],
            items: &[],
        },
        LocalSection {
            title: "البيانات التي تُجمع",
            paragraphs: &["فقط ما ترسله أنت بنفسك:"],
            items: &["نموذج التواصل — اسمك وبريدك الإلكتروني ونص رسالتك.", "التعليقات — اسمك ونص التعليق. تُراجَع التعليقات قبل ظهورها.", "الحساب وتسجيل الدخول — بريدك الإلكتروني. وإذا سجّلت الدخول عبر Google، يستقبل الموقع اسمك وبريدك وصورة ملفك الشخصي من Google. ولا يستقبل كلمة مرورك أبدًا."],
        },
        LocalSection {
            title: "ما لا يحدث هنا",
            paragraphs: &[],
            items: &["لا إعلانات ولا أدوات تتبّع إعلانية.", "لا خدمات تحليلات خارجية — لا Google Analytics ولا ما شابهها.", "لا تُباع بياناتك ولا تُؤجَّر ولا تُتبادل مع أي جهة.", "لا رسائل تسويقية. الردود تُرسل فقط للإجابة عن رسالتك."],
        },
        LocalSection {
            title: "كيف تُستخدم البيانات",
            paragraphs: &[],
            items: &["للرد على أسئلتك أو طلباتك.", "لعرض التعليقات التي تمت الموافقة عليها.", "للتعرّف عليك عند تسجيل الدخول وتحديد المواد المتاحة لك."],
        },
        LocalSection {
            title: "أين تُحفظ البيانات",
            paragraphs: &["تُحفظ البيانات في قاعدة بيانات Supabase (PostgreSQL) بقواعد وصول على مستوى الصف، ويُقدَّم الموقع عبر Cloudflare. وكلاهما مزوّد بنية تحتية يعالج البيانات نيابة عن هذا الموقع لا لمصلحته الخاصة.", "الوصول إلى البيانات الشخصية قراءةً وكتابةً مقصور على حساب مالك الموقع."],
            items: &[],
        },
        LocalSection {
            title: "ملفات تعريف الارتباط وتخزين المتصفح",
            paragraphs: &["لا يستخدم هذا الموقع ملفات تتبّع. يخزّن متصفحك فقط علامة جلسة الدخول وتفضيلات العرض مثل السمة الداكنة/الفاتحة واللغة. ويزول ذلك كله عند تسجيل الخروج أو مسح بيانات المتصفح."],
            items: &[],
        },
        LocalSection {
            title: "مدة الحفظ",
            paragraphs: &["تُحفظ الرسائل والتعليقات ما دامت سجلًّا مفيدًا للمحادثة، وتُحفظ بيانات الحساب ما دام حسابك نشطًا. ويمكنك طلب الحذف في أي وقت."],
            items: &[],
        },
        LocalSection {
            title: "حقوقك",
            paragraphs: &[],
            items: &["طلب نسخة من بياناتك المحفوظة.", "طلب تصحيح البيانات غير الدقيقة.", "طلب حذف حسابك والبيانات المرتبطة به.", "سحب إذن الدخول عبر Google في أي وقت من إعدادات حسابك في Google."],
        },
        LocalSection {
            title: "الأطفال",
            paragraphs: &["هذا الموقع غير موجَّه للأطفال دون سن الثالثة عشرة ولا يجمع بياناتهم عن قصد."],
            items: &[],
        },
        LocalSection {
            title: "تغييرات السياسة",
            paragraphs: &["إذا تغيّرت هذه السياسة، يتغيّر تاريخ التحديث أعلاه معها. وتُعلَن التغييرات الجوهرية في الصفحة الرئيسية."],
            items: &[],
        },
    ],
};

const CONTACT_ZH: LocalPage = LocalPage {
    eyebrow: "联系我们",
    title: "机构联系",
    summary: "如需洽谈机构合作、采用学习服务、获取文件核验支持或进行一般沟通，欢迎与我们联系。",
    meta: "通常在 1–2 个工作日内回复 · hello@irsyads.com",
    note: "Irsyads · NIB 2909260082357 · 印度尼西亚西爪哇省普尔瓦卡尔塔县",
    highlights: [
        "机构咨询与合作请发送邮件至 hello@irsyads.com，或使用 WhatsApp 商务版。",
        "请通过 verify.irsyads.com 直接核验官方文件。",
        "创始人的学术履历及个人联络方式见 portfolio.irsyads.com。",
    ],
    sections: CONTACT_ZH_SECTIONS,
    note_title: None,
};

const PRIVACY_ZH: LocalPage = LocalPage {
    eyebrow: "隐私政策",
    title: "您在本网站上的个人数据",
    summary: "本网站由个人独立运营并用于学术交流。收集极少数据，用途透明公开，绝不出售或转让给任何第三方。",
    meta: "最后更新于：2026年9月4日",
    note: "请发送邮件至下方联系地址。数据删除申请将在 30 天内受理并完成处理。",
    highlights: ["仅收集您主动提供的数据，例如联系留言、评论及登录邮箱。", "无跟踪器、广告或第三方分析，也不会出售数据。", "可通过 hello@irsyads.com 请求查阅、更正或删除您的数据。"],
    note_title: Some("咨询或申请删除个人数据"),
    sections: &[
        LocalSection {
            title: "网站运营方",
            paragraphs: &["irsyads.com 由 Muhammad Irsyad Sirojul Khoeir 个人拥有并运营。无任何商业公司、营销团队或第三方参与管理运营。"],
            items: &[],
        },
        LocalSection {
            title: "收集的数据范围",
            paragraphs: &["仅收集您主动提交的数据："],
            items: &["联系表单——您的姓名、电子邮箱地址以及留言内容。", "评论留言——您的姓名与评论内容。评论在公开发布前须经过审核。", "账户与登录——您的电子邮箱。若您使用 Google 账号登录，本站仅获取您的 Google 账户姓名、邮箱及头像。本站绝不会获取您的 Google 密码。"],
        },
        LocalSection {
            title: "我们不会进行的操作",
            paragraphs: &[],
            items: &["不投放广告，不存在广告追踪器。", "不使用第三方数据分析服务（无 Google Analytics 等追踪程序）。", "绝不出售、出租或与任何第三方交换您的个人数据。", "不发送商业营销邮件。仅针对您的来信进行必要回复。"],
        },
        LocalSection {
            title: "数据使用目的",
            paragraphs: &[],
            items: &["回复您通过表单提交的咨询或请求。", "展示已审核通过的读者评论。", "在您登录时识别身份，并管理您对特定课程或学习资料的访问权限。"],
        },
        LocalSection {
            title: "数据存储位置",
            paragraphs: &["数据存储于采用行级安全策略 (RLS) 的 Supabase (PostgreSQL) 数据库中，并通过 Cloudflare 提供全球访问服务。二者均为基础设施服务商，代表本站处理数据，而非出于其自身商业目的。", "个人数据的读写权限严格限制于网站所有者本人的管理员账户。"],
            items: &[],
        },
        LocalSection {
            title: "Cookie 与本地存储说明",
            paragraphs: &["本站不使用任何追踪性 Cookie。浏览器中仅存储：用于免重复登录的会话凭证，以及深色/浅色主题和语言偏好等界面设置。这些记录会在您退出登录或清理浏览器缓存时清除。"],
            items: &[],
        },
        LocalSection {
            title: "数据留存期限",
            paragraphs: &["留言消息与评论在具备对话归档价值的期间内保留。账户信息在账户活跃期内留存。您可以随时申请彻底删除您的数据。"],
            items: &[],
        },
        LocalSection {
            title: "您的合法权利",
            paragraphs: &[],
            items: &["申请调阅所保存的您的个人数据副本。", "申请更正有误或不完整的个人数据。", "申请注销账户并彻底删除关联的所有个人数据。", "随时在您的 Google 账户安全设置中撤销本站的登录授权。"],
        },
        LocalSection {
            title: "未成年人隐私保护",
            paragraphs: &["本站不面向 13 岁以下未成年人，亦不主动收集未成年人的个人信息。"],
            items: &[],
        },
        LocalSection {
            title: "政策更新通知",
            paragraphs: &["若本隐私政策发生修订，上方更新日期将同步变更。重大调整将在网站首页显要位置进行公告。"],
            items: &[],
        },
    ],
};
