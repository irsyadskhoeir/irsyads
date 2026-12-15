use super::*;

const DURATION: f64 = 15_000.0;
const SESSION_KEY: &str = "irsyads-founder-showreel-session-v1";
const EASE: &str = "cubic-bezier(.16,1,.3,1)";

pub(super) struct Reel {
    pub(super) dialog: HtmlDialogElement,
    root: Element,
    locale: HomeLocale,
    animations: Vec<JsValue>,
    return_focus: Option<Element>,
    hint: Option<Element>,
    scrub_until: Option<f64>,
    static_until: Option<f64>,
}

impl Reel {
    pub(super) fn new(root: &Element, locale: HomeLocale) -> Option<Self> {
        let dialog = root.query_selector("[data-showreel]").ok()??.dyn_into::<HtmlDialogElement>().ok()?;
        let _ = dialog.set_attribute("data-installed", "true");
        for trigger in nodes(root, "[data-profile-intro-replay]") { let _ = trigger.remove_attribute("hidden"); }
        Some(Self {
            dialog, root: root.clone(), locale, animations: Vec::new(), return_focus: None,
            hint: None, scrub_until: None, static_until: None,
        })
    }

    pub(super) fn autoplay(&mut self) {
        let seen = window().session_storage().ok().flatten()
            .and_then(|storage| storage.get_item(SESSION_KEY).ok().flatten()).is_some();
        if !seen && !reduced() { self.open(None); }
    }

    pub(super) fn open(&mut self, trigger: Option<Element>) {
        if self.dialog.open() { return; }
        self.return_focus = trigger.or_else(|| self.root.query_selector("#founder-title").ok().flatten());
        if self.dialog.show_modal().is_err() { return; }
        if let Some(html) = document().document_element() { let _ = html.class_list().add_1("sinema"); }
        if let Ok(Some(storage)) = window().session_storage() { let _ = storage.set_item(SESSION_KEY, "1"); }
        self.focus_skip();
        if reduced() {
            let _ = self.dialog.set_attribute("data-static", "true");
            self.static_until = Some(js_sys::Date::now() + 32.0);
            return;
        }
        let _ = self.dialog.remove_attribute("data-static");
        self.choreograph();
        if self.animations.is_empty() { self.close(); return; }
        self.visibility();
        if let Ok(hint) = document().create_element("p") {
            hint.set_class_name("reel-petunjuk");
            hint.set_text_content(Some(self.locale.select([
                "Scroll to move through the reel", "Gulir untuk menggerakkan", "مرِّر للتحكم في العرض", "滚动以控制播放",
            ])));
            if self.dialog.append_child(&hint).is_ok() { self.hint = Some(hint); }
        }
    }

    fn choreograph(&mut self) {
        self.animate(".reel-pen path", r#"[{"strokeDasharray":"1","strokeDashoffset":"1","fillOpacity":0},{"strokeDasharray":"1","strokeDashoffset":"0","fillOpacity":1}]"#, 0.0, 1500.0, EASE);
        self.animate(".reel-mark", r#"[{"opacity":1,"transform":"scale(1)"},{"opacity":0,"transform":"scale(1.7) rotate(-8deg)"}]"#, 1600.0, 400.0, EASE);
        for (index, element) in nodes(self.dialog.as_ref(), ".reel-shapes i").into_iter().enumerate() {
            let angle = index * 45;
            let frames = format!(
                r#"[{{"opacity":0,"transform":"rotate({angle}deg) translateX(0) scale(0)"}},{{"opacity":0.8,"offset":0.35,"transform":"rotate({angle}deg) translateX(min(26vw,250px)) scale(1)"}},{{"opacity":0,"transform":"rotate({angle}deg) translateX(min(45vw,500px)) scale(.2)"}}]"#,
            );
            self.add(&element, &frames, 1500.0, 1000.0, "cubic-bezier(.2,.8,.2,1)");
        }
        self.animate(".reel-orbit", r#"[{"transform":"scale(.6)","opacity":0},{"transform":"scale(1)","opacity":0.65,"offset":0.2},{"transform":"scale(1.6)","opacity":0}]"#, 0.0, 2500.0, EASE);
        self.animate(".reel-name", r#"[{"opacity":0},{"opacity":1,"offset":0.1},{"opacity":1,"offset":0.86},{"opacity":0}]"#, 2000.0, 4000.0, "linear");
        for (index, word) in nodes(self.dialog.as_ref(), ".reel-word").into_iter().enumerate() {
            let transform = if index % 2 == 0 { "translate(40%,115%) rotate(8deg) scale(1.3)" } else { "translate(-40%,-115%) rotate(-8deg) scale(1.3)" };
            let frames = format!(r#"[{{"opacity":0,"transform":"{transform}"}},{{"opacity":1,"transform":"none"}}]"#);
            self.add(&word, &frames, 2000.0 + index as f64 * 110.0, 800.0, EASE);
        }
        self.animate(".reel-role", r#"[{"transform":"translateY(24px)","opacity":0},{"transform":"none","opacity":1}]"#, 3500.0, 600.0, EASE);
        self.animate(".reel-name-lines", r#"[{"transform":"scale(1)"},{"transform":"scale(1.04)"}]"#, 3300.0, 2100.0, "linear");
        self.animate(".reel-facts", r#"[{"opacity":1},{"opacity":1}]"#, 6000.0, 4000.0, "linear");
        for (index, fact) in nodes(self.dialog.as_ref(), ".reel-fact").into_iter().enumerate() {
            self.add(&fact, r#"[{"opacity":0,"transform":"translateX(12%) scale(.94)","clipPath":"inset(0 100% 0 0)"},{"opacity":1,"transform":"none","clipPath":"inset(0)","offset":0.2},{"opacity":1,"transform":"none","clipPath":"inset(0)","offset":0.82},{"opacity":0,"transform":"translateX(-8%)","clipPath":"inset(0 0 0 100%)"}]"#, 6000.0 + index as f64 * 1300.0, 1400.0, "linear");
        }
        self.animate(".reel-portrait", r#"[{"opacity":0},{"opacity":1,"offset":0.1},{"opacity":1,"offset":0.88},{"opacity":0}]"#, 10_000.0, 3000.0, "linear");
        self.animate(".reel-photo-mask", r#"[{"clipPath":"inset(100% 0 0 0 round 48%)","transform":"rotate(-6deg)"},{"clipPath":"inset(0 round 0%)","transform":"none"}]"#, 10_000.0, 900.0, EASE);
        self.animate(".reel-photo", r#"[{"transform":"scale(1.04) translateY(1%)"},{"transform":"scale(1) translateY(-1%)"}]"#, 10_000.0, 3000.0, "linear");
        self.animate(".reel-photo-copy", r#"[{"transform":"translateY(30px)","opacity":0},{"transform":"none","opacity":1}]"#, 10_400.0, 700.0, EASE);
        self.animate(".reel-finale", r#"[{"opacity":0},{"opacity":1}]"#, 13_000.0, 400.0, EASE);
        for (index, word) in nodes(self.dialog.as_ref(), ".reel-slogan span").into_iter().enumerate() {
            self.add(&word, r#"[{"opacity":0,"transform":"translateY(28px)"},{"opacity":1,"transform":"none"}]"#, 13_000.0 + index as f64 * 250.0, 500.0, EASE);
        }
        if let Ok(Some(seal)) = self.dialog.query_selector(".reel-seal") {
            let seal_rect = bounds(&seal);
            let (dx, dy) = self.root.query_selector("#founder-title").ok().flatten().map(|hero| {
                let hero = bounds(&hero);
                let x = number(&hero, "left") + (number(&hero, "width") / 2.0).min(100.0);
                let y = (number(&hero, "top") + number(&hero, "height") / 2.0)
                    .min(number(window().as_ref(), "innerHeight") - 120.0).max(120.0);
                (x - number(&seal_rect, "left") - number(&seal_rect, "width") / 2.0,
                 y - number(&seal_rect, "top") - number(&seal_rect, "height") / 2.0)
            }).unwrap_or((0.0, -100.0));
            let frames = format!(r#"[{{"transform":"none","opacity":1}},{{"transform":"translate({dx}px,{dy}px) scale(.32)","opacity":0}}]"#);
            self.add(&seal, &frames, 14_250.0, 750.0, EASE);
        }
        for selector in [".reel-art", ".reel-paper"] {
            self.animate(selector, r#"[{"opacity":1},{"opacity":0}]"#, 14_500.0, 500.0, EASE);
        }
        self.animate(".reel-progress", r#"[{"transform":"scaleX(0)"},{"transform":"scaleX(1)"}]"#, 0.0, DURATION, "linear");
    }

    fn animate(&mut self, selector: &str, frames: &str, delay: f64, length: f64, easing: &str) {
        for element in nodes(self.dialog.as_ref(), selector) {
            self.add(&element, frames, delay, length, easing);
        }
    }

    fn add(&mut self, element: &Element, frames: &str, delay: f64, length: f64, easing: &str) {
        if let Some(animation) = animate(element, frames, delay, length, easing, "both") {
            self.animations.push(animation);
        }
    }

    pub(super) fn visibility(&self) {
        let pause = document().hidden() || self.scrub_until.is_some();
        for animation in &self.animations {
            if string(animation, "playState").as_deref() == Some("finished") && !pause { continue; }
            call(animation, if pause { "pause" } else { "play" }, &Array::new());
        }
    }

    pub(super) fn seek(&mut self, delta: f64) {
        let Some(clock) = self.animations.last() else { return };
        let time = (number(clock, "currentTime") + delta).clamp(0.0, DURATION);
        if time >= DURATION - 20.0 { self.close(); return; }
        for animation in &self.animations {
            call(animation, "pause", &Array::new());
            set(animation, "currentTime", &time.into());
        }
        self.scrub_until = Some(js_sys::Date::now() + 1400.0);
        let _ = self.dialog.set_attribute("data-scrub", "true");
    }

    pub(super) fn tick(&mut self, now: f64) {
        if self.static_until.is_some_and(|until| now >= until) {
            self.close();
            return;
        }
        if self.scrub_until.is_some_and(|until| now >= until) {
            self.scrub_until = None;
            let _ = self.dialog.remove_attribute("data-scrub");
            self.visibility();
        }
        if self.animations.last().is_some_and(|clock| {
            self.scrub_until.is_none() && string(clock, "playState").as_deref() == Some("finished")
        }) {
            self.close();
        }
    }

    pub(super) fn focus_skip(&self) {
        if let Ok(Some(button)) = self.dialog.query_selector(".pb-lewati") { focus(&button); }
    }

    pub(super) fn close(&mut self) {
        self.scrub_until = None;
        self.static_until = None;
        let _ = self.dialog.remove_attribute("data-scrub");
        let _ = self.dialog.remove_attribute("data-static");
        if let Some(hint) = self.hint.take() { hint.remove(); }
        for animation in self.animations.drain(..) { call(&animation, "cancel", &Array::new()); }
        if self.dialog.open() { self.dialog.close(); }
        if let Some(html) = document().document_element() { let _ = html.class_list().remove_1("sinema"); }
        if let Some(opener) = self.return_focus.take() { focus(&opener); }
    }
}
