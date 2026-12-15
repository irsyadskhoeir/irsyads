use super::HomeLocale;
use js_sys::{Array, Function, JSON, Object, Reflect};
use leptos::prelude::{document, on_cleanup, window};
use send_wrapper::SendWrapper;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Element, Event, EventTarget, HtmlDialogElement, KeyboardEvent, MouseEvent};

mod reel;

pub(crate) fn mount(root: Element, locale: HomeLocale) {
    let Some(reel) = reel::Reel::new(&root, locale) else { return };
    let Some(dialog) = root.query_selector("[data-lb]").ok().flatten()
        .and_then(|element| element.dyn_into::<HtmlDialogElement>().ok()) else { return };
    if let Ok(Some(control)) = root.query_selector(".ikon-tema-gerak > button:nth-child(2)") {
        let _ = control.set_attribute("data-preview-motion", "");
        let _ = control.remove_attribute("disabled");
    }
    let motion = window().local_storage().ok().flatten()
        .and_then(|storage| storage.get_item("irsyads-preview-motion").ok().flatten())
        .and_then(|value| value.parse::<usize>().ok()).filter(|value| *value < 3).unwrap_or(0);
    let state = Rc::new(RefCell::new(State {
        locale,
        motion,
        gallery: Gallery { dialog, items: Vec::new(), selected: 0, zoom: 0, opener: None },
        carousel: Carousel::new(&root),
        reel,
        root: root.clone(),
        touch_y: None,
        reveals: nodes(&root, "[data-about-reveal]"),
        counters: nodes(&root, "[data-naik]").into_iter().filter_map(Counter::new).collect(),
    }));
    let mut listeners = Vec::new();

    listen(&mut listeners, root.as_ref(), "click", &state, |state, event| {
        let Some(target) = event.target().and_then(|value| value.dyn_into::<Element>().ok()) else { return };
        if state.carousel.as_mut().is_some_and(|carousel| {
            if closest(&target, ".kar-stage").is_some() && carousel.dragged {
                carousel.dragged = false;
                true
            } else { false }
        }) {
            event.prevent_default();
        } else if let Some(trigger) = closest(&target, "[data-profile-intro-replay]") {
            state.reel.open(Some(trigger));
        } else if closest(&target, ".pb-lewati").is_some() {
            state.reel.close();
        } else if let Some(trigger) = closest(&target, "[data-sertifikat]") {
            if event.dyn_ref::<MouseEvent>().is_some_and(|click| {
                click.button() == 0 && !click.meta_key() && !click.ctrl_key() && !click.shift_key() && !click.alt_key()
            }) && !event.default_prevented() && state.gallery.open(trigger) {
                event.prevent_default();
            }
        } else if let Some(button) = closest(&target, "[data-kar]") {
            if let Some(carousel) = &mut state.carousel {
                carousel.step(button.get_attribute("data-kar").and_then(|step| step.parse().ok()).unwrap_or(0.0), true);
            }
        } else if state.gallery.dialog.open() {
            state.gallery.click(&target);
        } else if closest(&target, "[data-preview-motion]").is_some() {
            state.motion = (state.motion + 1) % 3;
            if let Ok(Some(storage)) = window().local_storage() {
                let _ = storage.set_item("irsyads-preview-motion", &state.motion.to_string());
            }
            state.motion_changed();
        }
    });
    listen(&mut listeners, root.as_ref(), "keydown", &state, |state, event| {
        let Some(key) = event.dyn_ref::<KeyboardEvent>() else { return };
        if state.reel.dialog.open() {
            match key.key().as_str() {
                "Tab" => { event.prevent_default(); state.reel.focus_skip(); }
                "ArrowDown" | "PageDown" => { event.prevent_default(); state.reel.seek(1000.0); }
                "ArrowUp" | "PageUp" => { event.prevent_default(); state.reel.seek(-1000.0); }
                _ => {}
            }
        } else if state.gallery.dialog.open() {
            state.gallery.key(key);
        } else if let Some(carousel) = &mut state.carousel
            && event.target().and_then(|target| target.dyn_into::<Element>().ok())
                .as_ref().and_then(|target| closest(target, "[data-kartu-3d]")).is_some()
        {
            let direction = match key.key().as_str() { "ArrowRight" => 1.0, "ArrowLeft" => -1.0, _ => return };
            event.prevent_default();
            carousel.step(direction, true);
        }
    });
    let reel_dialog = state.borrow().reel.dialog.clone();
    listen(&mut listeners, reel_dialog.as_ref(), "cancel", &state, |state, event| {
        event.prevent_default();
        state.reel.close();
    });
    listen(&mut listeners, reel_dialog.as_ref(), "wheel", &state, |state, event| {
        event.prevent_default();
        let scale = if number(event.as_ref(), "deltaMode") == 1.0 { 32.0 } else { 1.0 };
        state.reel.seek(number(event.as_ref(), "deltaY") * scale * 6.0);
    });
    listen(&mut listeners, reel_dialog.as_ref(), "touchstart", &state, |state, event| {
        state.touch_y = touch_y(event);
    });
    listen(&mut listeners, reel_dialog.as_ref(), "touchmove", &state, |state, event| {
        if let Some(y) = touch_y(event) {
            if let Some(previous) = state.touch_y.replace(y) {
                event.prevent_default();
                state.reel.seek((previous - y) * 12.0);
            }
        }
    });
    let certificate_dialog = state.borrow().gallery.dialog.clone();
    listen(&mut listeners, certificate_dialog.as_ref(), "close", &state, |state, _| state.gallery.restore());

    if let Some(stage) = root.query_selector(".kar-stage").ok().flatten() {
        listen(&mut listeners, stage.as_ref(), "pointerdown", &state, |state, event| {
            if let Some(carousel) = &mut state.carousel {
                carousel.drag_start = Some(number(event.as_ref(), "clientX"));
                carousel.dragged = false;
            }
        });
        listen(&mut listeners, stage.as_ref(), "wheel", &state, |state, event| {
            let horizontal = number(event.as_ref(), "deltaX");
            if horizontal.abs() <= number(event.as_ref(), "deltaY").abs() { return; }
            event.prevent_default();
            if let Some(carousel) = &mut state.carousel {
                carousel.wheel(horizontal);
            }
        });
    }
    listen(&mut listeners, window().as_ref(), "pointerup", &state, |state, event| {
        if let Some(carousel) = &mut state.carousel
            && let Some(start) = carousel.drag_start.take()
        {
            let delta = number(event.as_ref(), "clientX") - start;
            if delta.abs() > 30.0 {
                carousel.dragged = true;
                carousel.step(-delta.signum(), true);
            }
        }
    });
    listen(&mut listeners, window().as_ref(), "pointercancel", &state, |state, _| {
        if let Some(carousel) = &mut state.carousel { carousel.drag_start = None; }
    });

    if let Some(hero) = root.query_selector("[data-editorial]").ok().flatten() {
        let hero_for_move = hero.clone();
        listen(&mut listeners, hero.as_ref(), "pointermove", &state, move |_, event| {
            if reduced() || string(event.as_ref(), "pointerType").as_deref() != Some("mouse") { return; }
            let rect = bounds(&hero_for_move);
            let x = (number(event.as_ref(), "clientX") - number(&rect, "left")) / number(&rect, "width").max(1.0);
            let y = (number(event.as_ref(), "clientY") - number(&rect, "top")) / number(&rect, "height").max(1.0);
            let _ = hero_for_move.set_attribute("style", &format!("--mx:{:.3};--my:{:.3}", x * 2.0 - 1.0, y * 2.0 - 1.0));
        });
        let hero_for_leave = hero.clone();
        listen(&mut listeners, hero.as_ref(), "pointerleave", &state, move |_, _| {
            let _ = hero_for_leave.remove_attribute("style");
        });
    }

    listen(&mut listeners, window().as_ref(), "scroll", &state, |state, _| state.reveal());
    listen(&mut listeners, window().as_ref(), "resize", &state, |state, _| {
        if let Some(carousel) = &state.carousel { carousel.paint(); }
        state.reveal();
    });
    listen(&mut listeners, document().as_ref(), "visibilitychange", &state, |state, _| state.reel.visibility());
    if let Some(media) = motion_media().and_then(|value| value.dyn_into::<EventTarget>().ok()) {
        listen(&mut listeners, &media, "change", &state, |state, _| state.motion_changed());
    }

    let timer_state = state.clone();
    let tick = Closure::<dyn FnMut()>::new(move || {
        if let Ok(mut state) = timer_state.try_borrow_mut() { state.tick(); }
    });
    let timer = window().set_interval_with_callback_and_timeout_and_arguments_0(tick.as_ref().unchecked_ref(), 16).ok();
    {
        let mut active = state.borrow_mut();
        if let Some(carousel) = &active.carousel { carousel.paint(); }
        active.motion_changed();
        active.reel.autoplay();
        active.reveal();
    }
    let resource = SendWrapper::new((listeners, tick, state));
    on_cleanup(move || {
        if let Some(timer) = timer { window().clear_interval_with_handle(timer); }
        let (_listeners, _tick, state) = resource.take();
        let mut state = state.borrow_mut();
        state.reel.close();
        state.gallery.dialog.close();
    });
}

struct Listener {
    target: EventTarget,
    kind: &'static str,
    callback: Closure<dyn FnMut(Event)>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback(self.kind, self.callback.as_ref().unchecked_ref());
    }
}

fn listen(
    listeners: &mut Vec<Listener>, target: &EventTarget, kind: &'static str,
    state: &Rc<RefCell<State>>, handler: impl Fn(&mut State, &Event) + 'static,
) {
    let state = state.clone();
    let callback = Closure::<dyn FnMut(Event)>::new(move |event| {
        if let Ok(mut state) = state.try_borrow_mut() { handler(&mut state, &event); }
    });
    if target.add_event_listener_with_callback(kind, callback.as_ref().unchecked_ref()).is_ok() {
        listeners.push(Listener { target: target.clone(), kind, callback });
    }
}

struct State {
    locale: HomeLocale,
    motion: usize,
    gallery: Gallery,
    carousel: Option<Carousel>,
    reel: reel::Reel,
    root: Element,
    touch_y: Option<f64>,
    reveals: Vec<Element>,
    counters: Vec<Counter>,
}

impl State {
    fn tick(&mut self) {
        let now = js_sys::Date::now();
        self.reel.tick(now);
        if document().hidden() { return; }
        if let Some(carousel) = &mut self.carousel { carousel.tick(now); }
        for counter in &mut self.counters { counter.tick(now); }
    }

    fn reveal(&mut self) {
        if document().hidden() || reduced() || self.reel.dialog.open() { return; }
        self.reveals.retain(|element| {
            if !visible(element, 0.08) { return true; }
            let _ = animate(element, r#"[{"transform":"translateY(12px)","opacity":0.35},{"transform":"none","opacity":1}]"#, 0.0, 400.0, "cubic-bezier(.2,.7,.3,1)", "none");
            false
        });
        for counter in &mut self.counters {
            if counter.start.is_none() && !counter.done && visible(&counter.element, 0.4) {
                counter.start = Some(js_sys::Date::now());
            }
        }
    }

    fn motion_changed(&mut self) {
        set_motion(self.motion == 2);
        let label = self.locale.select([
            ["Motion: Follow device", "Motion: Full motion", "Motion: Reduced motion"],
            ["Gerak: Ikuti perangkat", "Gerak: Gerak penuh", "Gerak: Gerak dikurangi"],
            ["الحركة: حسب الجهاز", "الحركة: حركة كاملة", "الحركة: حركة مخففة"],
            ["动画: 跟随设备", "动画: 完整动画", "动画: 减少动画"],
        ])[self.motion];
        for button in nodes(&self.root, "[data-preview-motion]") {
            let _ = button.set_attribute("aria-pressed", if reduced() { "true" } else { "false" });
            let _ = button.set_attribute("aria-label", label);
            let _ = button.set_attribute("title", label);
        }
        if reduced() {
            if self.reel.dialog.open() { self.reel.close(); }
            if let Some(carousel) = &mut self.carousel {
                carousel.position = carousel.target;
                carousel.paint();
            }
            for counter in &mut self.counters { counter.finish(); }
            if let Ok(Some(profile)) = self.root.query_selector("[data-about-profile]") {
                if let Some(animations) = call(profile.as_ref(), "getAnimations", &Array::of1(&object(&[("subtree", true.into())]))) {
                    for animation in Array::from(&animations).iter() { call(&animation, "cancel", &Array::new()); }
                }
            }
        }
    }
}


struct Counter {
    element: Element,
    value: f64,
    final_text: String,
    start: Option<f64>,
    done: bool,
}

impl Counter {
    fn new(element: Element) -> Option<Self> {
        let value = element.get_attribute("data-naik")?.parse().ok()?;
        let final_text = element.text_content().unwrap_or_default();
        Some(Self { element, value, final_text, start: None, done: false })
    }

    fn tick(&mut self, now: f64) {
        if self.done { return; }
        let Some(start) = self.start else { return };
        let progress = ((now - start) / 1100.0).min(1.0);
        if progress >= 1.0 { self.finish(); return; }
        let value = (self.value * (1.0 - (1.0 - progress).powi(3))).round();
        let locale = document().document_element().and_then(|root| root.get_attribute("lang")).unwrap_or_else(|| "en".to_owned());
        let formatter = js_sys::Intl::NumberFormat::new(&Array::of1(&locale.into()), &Object::new());
        let formatted = formatter.format().call1(&JsValue::UNDEFINED, &value.into()).ok()
            .and_then(|value| value.as_string()).unwrap_or_else(|| value.to_string());
        self.element.set_text_content(Some(&formatted));
    }

    fn finish(&mut self) {
        self.element.set_text_content(Some(&self.final_text));
        self.done = true;
    }
}

struct Carousel {
    root: Element,
    cards: Vec<Element>,
    captions: Vec<Element>,
    dots: Vec<Element>,
    position: f64,
    target: f64,
    last_frame: f64,
    last_auto: f64,
    manual: bool,
    drag_start: Option<f64>,
    dragged: bool,
    wheel_delta: f64,
    wheel_until: f64,
}

impl Carousel {
    fn new(page: &Element) -> Option<Self> {
        let root = page.query_selector("[data-kartu-3d]").ok()??;
        let cards = nodes(&root, ".kar-card");
        if cards.is_empty() { return None; }
        let _ = root.set_attribute("tabindex", "0");
        Some(Self {
            captions: nodes(&root, ".kar-cap"), dots: nodes(&root, ".kar-dots span"), root, cards,
            position: 0.0, target: 0.0, last_frame: 0.0, last_auto: js_sys::Date::now(),
            manual: false, drag_start: None, dragged: false, wheel_delta: 0.0, wheel_until: 0.0,
        })
    }

    fn step(&mut self, direction: f64, manual: bool) {
        self.manual |= manual;
        self.target = self.target.round() + direction;
        if reduced() { self.position = self.target; self.paint(); }
    }

    fn wheel(&mut self, delta: f64) {
        let now = js_sys::Date::now();
        if now < self.wheel_until { return; }
        self.wheel_delta += delta;
        if self.wheel_delta.abs() > 16.0 {
            self.step(self.wheel_delta.signum(), true);
            self.wheel_delta = 0.0;
            self.wheel_until = now + 260.0;
        }
    }

    fn tick(&mut self, now: f64) {
        if now - self.last_auto >= 2600.0 {
            self.last_auto = now;
            if !self.manual && !reduced() && visible(&self.root, 0.0) { self.step(1.0, false); }
        }
        let delta = self.target - self.position;
        if delta == 0.0 { self.last_frame = now; return; }
        let seconds = ((now - self.last_frame) / 1000.0).clamp(0.0, 0.05);
        self.last_frame = now;
        self.position = if delta.abs() < 0.0005 { self.target } else { self.position + delta * (1.0 - (-8.8 * seconds).exp()) };
        self.paint();
    }

    fn paint(&self) {
        let count = self.cards.len() as f64;
        let width = number(self.cards[0].as_ref(), "offsetWidth");
        let active = self.position.round().rem_euclid(count) as usize;
        for (index, card) in self.cards.iter().enumerate() {
            let offset = (index as f64 - self.position + count / 2.0).rem_euclid(count) - count / 2.0;
            let distance = offset.abs();
            let curve = distance.powf(0.68);
            let style = format!(
                "transform:translateX(-50%) translateX({}px) translateZ({}px) rotateY({}deg) scale({});opacity:{};z-index:{}",
                offset * width * 0.68, -width * 0.4 * curve, -(35.0 * curve).min(74.0) * offset.signum(),
                1.0 - (distance * 0.018).min(0.075), (1.0 - distance * 0.12).max(0.5), 500 - (distance * 100.0).round() as i32,
            );
            let _ = card.set_attribute("style", &style);
            if let Ok(Some(link)) = card.query_selector("a") {
                let _ = link.set_attribute("tabindex", if index == active { "0" } else { "-1" });
            }
        }
        for (index, caption) in self.captions.iter().enumerate() {
            let _ = caption.toggle_attribute_with_force("hidden", index != active);
        }
        for (index, dot) in self.dots.iter().enumerate() {
            let _ = dot.class_list().toggle_with_force("on", index == active);
        }
    }
}


struct Gallery {
    dialog: HtmlDialogElement,
    items: Vec<Element>,
    selected: usize,
    zoom: i32,
    opener: Option<Element>,
}

impl Gallery {
    fn open(&mut self, trigger: Element) -> bool {
        let Some(group) = closest(&trigger, "[data-sertifikat-galeri]") else { return false };
        let items = nodes(&group, "[data-sertifikat]");
        let Some(index) = items.iter().position(|item| item.is_same_node(Some(&trigger))) else { return false };
        self.items = items;
        self.opener = Some(trigger);
        self.show(index as i32);
        if self.dialog.show_modal().is_err() { return false; }
        if let Ok(Some(close)) = self.dialog.query_selector("[data-lb-close]") { focus(&close); }
        true
    }

    fn show(&mut self, index: i32) {
        let count = self.items.len() as i32;
        if count == 0 { return; }
        self.selected = index.rem_euclid(count) as usize;
        self.set_zoom(0);
        let item = &self.items[self.selected];
        let source = item.get_attribute("data-src").or_else(|| item.get_attribute("href")).unwrap_or_default();
        if let Ok(Some(image)) = self.dialog.query_selector("[data-lb-img]") {
            for (attribute, original) in [("width", "data-w"), ("height", "data-h"), ("alt", "data-alt")] {
                if let Some(value) = item.get_attribute(original) {
                    let _ = image.set_attribute(attribute, &value);
                } else { let _ = image.remove_attribute(attribute); }
            }
            let _ = image.set_attribute("src", &source);
        }
        if let Ok(Some(link)) = self.dialog.query_selector("[data-lb-original]") {
            let _ = link.set_attribute("href", &source);
        }
        for (selector, attr) in [("[data-lb-title]", "data-judul"), ("[data-lb-meta]", "data-meta")] {
            if let Ok(Some(label)) = self.dialog.query_selector(selector) {
                label.set_text_content(item.get_attribute(attr).as_deref());
            }
        }
        if let Ok(Some(label)) = self.dialog.query_selector("[data-lb-counter]") {
            let template = self.dialog.get_attribute("data-counter").unwrap_or_else(|| "{i} / {n}".to_owned());
            label.set_text_content(Some(&template.replace("{i}", &(self.selected + 1).to_string()).replace("{n}", &count.to_string())));
        }
        for selector in ["[data-lb-prev]", "[data-lb-next]"] {
            if let Ok(Some(control)) = self.dialog.query_selector(selector) {
                let _ = control.toggle_attribute_with_force("hidden", count < 2);
            }
        }
    }

    fn set_zoom(&mut self, level: i32) {
        self.zoom = level.clamp(0, 3);
        let _ = self.dialog.set_attribute("data-zoomed", if self.zoom > 0 { "true" } else { "false" });
        if let Ok(Some(image)) = self.dialog.query_selector("[data-lb-img]") {
            if self.zoom == 0 { let _ = image.remove_attribute("style"); }
            else {
                let scale = [100, 150, 200, 300][self.zoom as usize];
                let _ = image.set_attribute("style", &format!("width:{scale}%;max-width:none;max-height:none"));
            }
        }
        for (selector, disabled) in [
            ("[data-lb-zin]", self.zoom == 3), ("[data-lb-zout]", self.zoom == 0), ("[data-lb-zreset]", self.zoom == 0),
        ] {
            if let Ok(Some(control)) = self.dialog.query_selector(selector) {
                let _ = control.toggle_attribute_with_force("disabled", disabled);
            }
        }
        if self.zoom == 0 && let Ok(Some(pane)) = self.dialog.query_selector("[data-lb-pane]") {
            set(pane.as_ref(), "scrollLeft", &0.into());
            set(pane.as_ref(), "scrollTop", &0.into());
        }
    }

    fn click(&mut self, target: &Element) {
        if target.is_same_node(Some(self.dialog.as_ref())) || closest(target, "[data-lb-close]").is_some() {
            self.dialog.close();
        } else if closest(target, "[data-lb-prev]").is_some() { self.show(self.selected as i32 - 1); }
        else if closest(target, "[data-lb-next]").is_some() { self.show(self.selected as i32 + 1); }
        else if closest(target, "[data-lb-zin]").is_some() { self.set_zoom(self.zoom + 1); }
        else if closest(target, "[data-lb-zout]").is_some() { self.set_zoom(self.zoom - 1); }
        else if closest(target, "[data-lb-zreset]").is_some() { self.set_zoom(0); }
        else if closest(target, "[data-lb-img]").is_some() { self.set_zoom(if self.zoom == 0 { 2 } else { 0 }); }
    }

    fn key(&mut self, event: &KeyboardEvent) {
        if event.ctrl_key() || event.alt_key() || event.meta_key() { return; }
        let direction = if attribute_is(self.dialog.as_ref(), "dir", "rtl") { -1 } else { 1 };
        match event.key().as_str() {
            "ArrowRight" => self.show(self.selected as i32 + direction),
            "ArrowLeft" => self.show(self.selected as i32 - direction),
            "=" | "+" => self.set_zoom(self.zoom + 1),
            "-" | "_" => self.set_zoom(self.zoom - 1),
            "0" => self.set_zoom(0),
            _ => return,
        }
        event.prevent_default();
    }

    fn restore(&mut self) {
        if let Ok(Some(image)) = self.dialog.query_selector("[data-lb-img]") { let _ = image.remove_attribute("src"); }
        if let Some(opener) = self.opener.take() { focus(&opener); }
    }
}

fn touch_y(event: &Event) -> Option<f64> {
    let touches = get(event.as_ref(), "touches")?;
    get(&touches, "0").and_then(|touch| get(&touch, "clientY")).and_then(|y| y.as_f64())
}

fn nodes(root: &Element, selector: &str) -> Vec<Element> {
    let Ok(list) = root.query_selector_all(selector) else { return Vec::new(); };
    (0..list.length()).filter_map(|index| list.item(index)?.dyn_into().ok()).collect()
}

fn closest(element: &Element, selector: &str) -> Option<Element> {
    element.closest(selector).ok().flatten()
}

fn attribute_is(element: &Element, name: &str, value: &str) -> bool {
    element.get_attribute(name).as_deref() == Some(value)
}

fn get(value: &JsValue, name: &str) -> Option<JsValue> {
    Reflect::get(value, &name.into()).ok().filter(|result| !result.is_undefined() && !result.is_null())
}

fn set(value: &JsValue, name: &str, target: &JsValue) {
    let _ = Reflect::set(value, &name.into(), target);
}

fn number(value: &JsValue, name: &str) -> f64 {
    get(value, name).and_then(|value| value.as_f64()).unwrap_or_default()
}

fn string(value: &JsValue, name: &str) -> Option<String> {
    get(value, name).and_then(|value| value.as_string())
}

fn call(value: &JsValue, method: &str, arguments: &Array) -> Option<JsValue> {
    let function = get(value, method)?.dyn_into::<Function>().ok()?;
    function.apply(value, arguments).ok()
}

fn object(properties: &[(&str, JsValue)]) -> JsValue {
    let object = Object::new();
    for (name, value) in properties { set(object.as_ref(), name, value); }
    object.into()
}

fn bounds(element: &Element) -> JsValue {
    call(element.as_ref(), "getBoundingClientRect", &Array::new()).unwrap_or(JsValue::NULL)
}

fn visible(element: &Element, threshold: f64) -> bool {
    let rect = bounds(element);
    let height = number(&rect, "height");
    let shown = number(&rect, "bottom").min(number(window().as_ref(), "innerHeight")) - number(&rect, "top").max(0.0);
    height > 0.0 && shown > 0.0 && shown >= height * threshold
}

fn motion_media() -> Option<JsValue> {
    call(window().as_ref(), "matchMedia", &Array::of1(&"(prefers-reduced-motion: reduce)".into()))
}

fn reduced() -> bool {
    document().document_element().is_some_and(|root| attribute_is(&root, "data-motion", "reduce"))
        || motion_media().is_some_and(|media| get(&media, "matches").and_then(|value| value.as_bool()) == Some(true))
}

fn set_motion(reduce: bool) {
    if let Some(root) = document().document_element() {
        if reduce { let _ = root.set_attribute("data-motion", "reduce"); }
        else { let _ = root.remove_attribute("data-motion"); }
    }
}

fn focus(element: &Element) {
    if element.is_connected() {
        call(element.as_ref(), "focus", &Array::of1(&object(&[("preventScroll", true.into())])));
    }
}

fn animate(element: &Element, frames: &str, delay: f64, duration: f64, easing: &str, fill: &str) -> Option<JsValue> {
    let frames = JSON::parse(frames).ok()?;
    let timing = object(&[("delay", delay.into()), ("duration", duration.into()), ("easing", easing.into()), ("fill", fill.into())]);
    call(element.as_ref(), "animate", &Array::of2(&frames, &timing))
}
