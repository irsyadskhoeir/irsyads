use crate::portfolio::HomeLocale;
use js_sys::{Array, Function, Object, Promise, Reflect};
use leptos::leptos_dom::helpers::request_animation_frame;
use leptos::prelude::{document, on_cleanup, window};
use send_wrapper::SendWrapper;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Element, Event, HtmlLinkElement, MouseEvent, ScrollBehavior, ScrollIntoViewOptions,
    ScrollLogicalPosition, ScrollToOptions,
};

type QrStyleListener = (HtmlLinkElement, Closure<dyn FnMut(Event)>);

pub(crate) fn mount(root: Element, locale: HomeLocale) {
    let back_uses_history = configure_back(&root, locale);
    let on_click = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        let Some(mouse) = event.dyn_ref::<MouseEvent>() else { return };
        let Some(control) = event_control(&event) else { return };
        if control.has_attribute("data-cv-print") {
            print();
        } else if control.has_attribute("data-cv-copy") {
            copy_link(control, locale);
        } else if plain_click(mouse) && control.has_attribute("data-cv-format") {
            if let Some(href) = control.get_attribute("href") {
                event.prevent_default();
                let _ = window().location().replace(&href);
            }
        } else if plain_click(mouse) && control.has_attribute("data-cv-back") && back_uses_history {
            if let Ok(history) = window().history() {
                event.prevent_default();
                let _ = history.back();
            }
        }
    });
    let _ = root.add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref());
    let _ = root.set_attribute("data-cv-controls-ready", "");
    let embedded = root.query_selector("#kertas-cv").ok().flatten().map(FrameResize::new);
    let qr_style_listener = align_open_qr(&root);
    let installed = SendWrapper::new((root, on_click, embedded, qr_style_listener));
    on_cleanup(move || {
        let (root, on_click, _frame, qr_style_listener) = installed.take();
        let _ = root.remove_event_listener_with_callback("click", on_click.as_ref().unchecked_ref());
        if let Some((stylesheet, on_load)) = qr_style_listener {
            let _ = stylesheet.remove_event_listener_with_callback("load", on_load.as_ref().unchecked_ref());
        }
    });
}

fn align_open_qr(root: &Element) -> Option<QrStyleListener> {
    let qr = root.query_selector("#cv-qr[open] .cvm-qr-code").ok().flatten()?;
    let stylesheet = document().get_element_by_id("irsyads-page-design")?.dyn_into::<HtmlLinkElement>().ok()?;
    let loaded_href = stylesheet.sheet().and_then(|sheet| sheet.href().ok().flatten());

    // The router can scroll to the fragment while the previous locale's styles still apply.
    if loaded_href.as_deref() == Some(stylesheet.href().as_str()) {
        scroll_to_open_qr(qr);
        return None;
    }

    let on_load = Closure::<dyn FnMut(Event)>::new(move |_: Event| scroll_to_open_qr(qr.clone()));
    stylesheet.add_event_listener_with_callback("load", on_load.as_ref().unchecked_ref()).ok()?;
    Some((stylesheet, on_load))
}

fn scroll_to_open_qr(qr: Element) {
    request_animation_frame(move || {
        if !qr.is_connected()
            || !window().location().hash().is_ok_and(|hash| hash == "#cv-qr")
            || qr.closest("#cv-qr[open]").ok().flatten().is_none()
        {
            return;
        }

        let options = ScrollIntoViewOptions::new();
        options.set_behavior(ScrollBehavior::Instant);
        options.set_block(ScrollLogicalPosition::Center);
        options.set_inline(ScrollLogicalPosition::Nearest);
        qr.scroll_into_view_with_scroll_into_view_options(&options);

        if let Ok(Some(toolbar)) = document().query_selector(".cv-surface .pemilih-cv") {
            let overlap = toolbar.get_bounding_client_rect().bottom() + 8.0
                - qr.get_bounding_client_rect().top();
            if overlap > 0.0 {
                let adjustment = ScrollToOptions::new();
                adjustment.set_top(-overlap);
                adjustment.set_behavior(ScrollBehavior::Instant);
                window().scroll_by_with_scroll_to_options(&adjustment);
            }
        }
    });
}

#[allow(dead_code)]
pub(crate) fn standalone_print() {
    let Some(root) = document().document_element() else { return };
    if root.has_attribute("data-cv-print-ready") { return; }
    let _ = root.set_attribute("data-cv-print-ready", "");
    if get(window().as_ref(), "top").is_some_and(|top| !Object::is(&top, window().as_ref())) {
        let _ = root.class_list().add_1("tertanam");
    }
    let callback = Closure::<dyn FnMut(Event)>::new(|event: Event| {
        if event_control(&event).is_some_and(|control| control.has_attribute("data-cv-print")) {
            print();
        }
    });
    if root.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref()).is_ok() {
        callback.forget();
    }
}

fn event_control(event: &Event) -> Option<Element> {
    event.target()?.dyn_into::<Element>().ok()?.closest(
        "[data-cv-print], [data-cv-copy], [data-cv-format], [data-cv-back]",
    ).ok().flatten()
}

fn plain_click(event: &MouseEvent) -> bool {
    !event.default_prevented() && event.button() == 0 && !event.meta_key()
        && !event.ctrl_key() && !event.shift_key() && !event.alt_key()
}

fn print() {
    call(window().as_ref(), "print", &Array::new());
}

fn configure_back(root: &Element, locale: HomeLocale) -> bool {
    let Ok(Some(back)) = root.query_selector("[data-cv-back]") else { return false };
    let Ok(origin) = window().location().origin() else { return false };
    let referrer = document().referrer();
    let Some(link) = referrer.strip_prefix(&origin).filter(|p| p.starts_with('/') && !p.starts_with("//")) else { return false };
    let mut pathname = link.split(['?', '#']).next().unwrap_or("/");
    if let Some(language) = pathname.split('/').nth(1).filter(|value| matches!(*value, "id" | "en" | "ar" | "zh")) {
        pathname = pathname.get(language.len()+1..).filter(|value| !value.is_empty()).unwrap_or("/");
    }
    let is_section = |section: &str| pathname == section || pathname.strip_prefix(section).is_some_and(|rest| rest.starts_with('/'));
    if is_section("/cv") { return false; }

    let labels = if pathname == "/" {
        ["Home", "Beranda", "الرئيسية", "首页"]
    } else if is_section("/about") {
        ["Profile", "Profil", "النبذة", "个人资料"]
    } else if is_section("/library") {
        ["Library", "Khazanah", "الخزانة", "文库"]
    } else if is_section("/contact") {
        ["Contact", "Kontak", "اتصل", "联系"]
    } else if is_section("/courses") || is_section("/kelas") {
        ["Courses", "Kelas", "الدروس", "课程"]
    } else if is_section("/apps") {
        ["Apps", "Aplikasi", "التطبيقات", "应用"]
    } else {
        ["Back", "Kembali", "رجوع", "返回"]
    };
    let _ = back.set_attribute("href", link);
    if let Ok(Some(label)) = back.query_selector("span") { label.set_text_content(Some(locale.select(labels))); }
    window().history().and_then(|history| history.length()).is_ok_and(|length| length > 1)
}

fn copy_link(control: Element, locale: HomeLocale) {
    let Ok(href) = window().location().href() else { return };
    let Some(clipboard) = get(window().as_ref(), "navigator").and_then(|navigator| get(&navigator, "clipboard")) else { return };
    let Some(promise) = call(&clipboard, "writeText", &Array::of1(&href.into())).and_then(|value| value.dyn_into::<Promise>().ok()) else { return };
    leptos::task::spawn_local(async move {
        if JsFuture::from(promise).await.is_err() || !control.is_connected() { return; }
        if control.has_attribute("data-copy-confirmed") { return; }
        let _ = control.set_attribute("data-copy-confirmed", "");
        let label = control.query_selector("span").ok().flatten();
        let original_label = label.as_ref().and_then(|label| label.text_content());
        let icon = control.query_selector("svg").ok().flatten();
        let original_icon = icon.as_ref().map(|icon| icon.inner_html());
        if let Some(label) = &label {
            label.set_text_content(Some(locale.select(["Copied", "Tersalin", "تم النسخ", "已复制"])));
        }
        if let Some(icon) = &icon {
            icon.set_inner_html(r#"<path d="M20 6 9 17l-5-5"/>"#);
            let _ = icon.class_list().add_1("text-[var(--color-accent-ink)]");
        }
        let restore = Closure::once_into_js(move || {
            if let Some(label) = label { label.set_text_content(original_label.as_deref()); }
            if let Some(icon) = icon {
                if let Some(original_icon) = original_icon { icon.set_inner_html(&original_icon); }
                let _ = icon.class_list().remove_1("text-[var(--color-accent-ink)]");
            }
            let _ = control.remove_attribute("data-copy-confirmed");
        });
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(restore.unchecked_ref(), 2200);
    });
}

struct FrameResize {
    frame: Element,
    on_load: Closure<dyn FnMut()>,
    observer: Option<JsValue>,
    _on_resize: Closure<dyn FnMut()>,
}

impl FrameResize {
    fn new(frame: Element) -> Self {
        let sizing_frame = frame.clone();
        let on_resize = Closure::<dyn FnMut()>::new(move || resize_frame(&sizing_frame));
        let observer = get(window().as_ref(), "ResizeObserver").and_then(|value| value.dyn_into::<Function>().ok())
            .and_then(|ctor| Reflect::construct(&ctor, &Array::of1(on_resize.as_ref())).ok());
        let inspect = frame.clone();
        let watcher = observer.clone();
        let on_load = Closure::<dyn FnMut()>::new(move || observe_frame(&inspect, watcher.as_ref()));
        let _ = frame.add_event_listener_with_callback("load", on_load.as_ref().unchecked_ref());
        observe_frame(&frame, observer.as_ref());
        Self { frame, on_load, observer, _on_resize: on_resize }
    }
}

impl Drop for FrameResize {
    fn drop(&mut self) {
        let _ = self.frame.remove_event_listener_with_callback("load", self.on_load.as_ref().unchecked_ref());
        if let Some(observer) = &self.observer { call(observer, "disconnect", &Array::new()); }
    }
}

fn frame_body(frame: &Element) -> Option<JsValue> {
    get(frame.as_ref(), "contentDocument").and_then(|document| get(&document, "body"))
}

fn observe_frame(frame: &Element, observer: Option<&JsValue>) {
    if let Some(observer) = observer {
        call(observer, "disconnect", &Array::new());
        if let Some(body) = frame_body(frame) { call(observer, "observe", &Array::of1(&body)); }
    }
    resize_frame(frame);
}

fn resize_frame(frame: &Element) {
    let height = frame_body(frame).and_then(|body| get(&body, "scrollHeight")).and_then(|value| value.as_f64());
    if let Some(height) = height.filter(|height| *height >= 100.0) {
        let _ = frame.set_attribute("style", &format!("height:{}px", height.ceil()));
    }
}

fn get(value: &JsValue, name: &str) -> Option<JsValue> {
    Reflect::get(value, &name.into()).ok().filter(|value| !value.is_null() && !value.is_undefined())
}

fn call(value: &JsValue, method: &str, arguments: &Array) -> Option<JsValue> {
    get(value, method)?.dyn_into::<Function>().ok()?.apply(value, arguments).ok()
}

