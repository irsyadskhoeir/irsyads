//! Interactive owl mascot (pointer tracking, click reactions, support popover)
//! ported from pilot 3002 (`home/mascot.rs`). Sprite frames & timings adapted from nilbuild/page-mascot (MIT).

use leptos::{
    leptos_dom::helpers::{
        AnimationFrameRequestHandle, TimeoutHandle, request_animation_frame_with_handle,
        set_timeout_with_handle,
    },
    prelude::*,
};
use send_wrapper::SendWrapper;
use std::{cell::RefCell, rc::Rc, time::Duration};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Element, Event, EventTarget, MediaQueryList, PointerEvent};

const CLOCKWISE: [u8; 8] = [5, 8, 7, 6, 3, 0, 1, 2];
const PAYOFF: [u8; 3] = [1, 2, 8];
const SECTOR: f64 = std::f64::consts::FRAC_PI_4;

pub(crate) fn mount(page: &Element) {
    let Ok(Some(owl)) = page.query_selector("a.fab-menyingkir > [data-mascot=owl]") else {
        return;
    };
    let Some(link) = owl.parent_element() else {
        return;
    };
    let Some((button, panel)) = setup_support(&link, &owl) else {
        return;
    };
    let state = Rc::new(RefCell::new(Mascot {
        owl,
        fine: window()
            .match_media("(hover: hover) and (pointer: fine)")
            .ok()
            .flatten(),
        reduced: window()
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten(),
        pointer: None,
        sector: None,
        frame: None,
        payoff: None,
        finish: None,
        clicks: 0,
        last_click: None,
    }));
    let mut listeners = vec![];
    let window_target: EventTarget = window().into();
    listen(&mut listeners, &window_target, "pointermove", {
        let state = state.clone();
        move |event| {
            let Some(event) = event.dyn_ref::<PointerEvent>() else {
                return;
            };
            if event.pointer_type() == "touch" || !state.borrow().can_aim() {
                return;
            }
            state.borrow_mut().pointer = Some((event.client_x().into(), event.client_y().into()));
            schedule_aim(&state);
        }
    });
    listen(&mut listeners, &window_target, "scroll", {
        let state = state.clone();
        move |_| schedule_aim(&state)
    });
    listen(&mut listeners, button.as_ref(), "click", {
        let state = state.clone();
        move |_| react(&state)
    });
    let preferences = [state.borrow().fine.clone(), state.borrow().reduced.clone()];
    for preference in preferences.into_iter().flatten() {
        let state = state.clone();
        listen(&mut listeners, preference.as_ref(), "change", move |_| {
            state.borrow_mut().reset()
        });
    }
    let document_target: EventTarget = document().into();
    listen(&mut listeners, &document_target, "visibilitychange", {
        let state = state.clone();
        move |_| {
            if document().hidden() {
                state.borrow_mut().reset();
            }
        }
    });
    let cleanup = SendWrapper::new((listeners, state, link, button, panel));
    on_cleanup(move || {
        let (listeners, state, link, button, panel) = cleanup.take();
        drop(listeners);
        let mut state = state.borrow_mut();
        state.reset();
        panel.remove();
        if let Some(parent) = button.parent_node() {
            let _ = link.append_child(&state.owl);
            let _ = parent.replace_child(&link, &button);
        }
    });
}

fn setup_support(link: &Element, owl: &Element) -> Option<(Element, Element)> {
    let parent = link.parent_node()?;
    let href = link.get_attribute("href")?;
    let label = link.get_attribute("aria-label")?;
    let doc = document();
    let panel = doc.create_element("div").ok()?;
    let contact = doc.create_element("a").ok()?;
    let button = doc.create_element("button").ok()?;
    panel.set_attribute("id", "mascot-support").ok()?;
    panel.set_attribute("class", "mascot-support").ok()?;
    panel.set_attribute("popover", "auto").ok()?;
    panel.set_attribute("aria-label", &label).ok()?;
    contact.set_attribute("href", &href).ok()?;
    contact.set_text_content(Some("WhatsApp Business"));
    panel.append_child(&contact).ok()?;
    button.set_attribute("type", "button").ok()?;
    button.set_attribute("aria-label", &label).ok()?;
    button.set_attribute("class", &link.class_name()).ok()?;
    button
        .set_attribute("popovertarget", "mascot-support")
        .ok()?;
    parent.insert_before(&panel, Some(link)).ok()?;
    parent.replace_child(&button, link).ok()?;
    button.append_child(owl).ok()?;
    Some((button, panel))
}

struct Listener {
    target: EventTarget,
    kind: &'static str,
    callback: Closure<dyn FnMut(Event)>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self
            .target
            .remove_event_listener_with_callback(self.kind, self.callback.as_ref().unchecked_ref());
    }
}

fn listen(
    listeners: &mut Vec<Listener>,
    target: &EventTarget,
    kind: &'static str,
    handler: impl FnMut(Event) + 'static,
) {
    let callback = Closure::wrap(Box::new(handler) as Box<dyn FnMut(Event)>);
    if target
        .add_event_listener_with_callback(kind, callback.as_ref().unchecked_ref())
        .is_ok()
    {
        listeners.push(Listener {
            target: target.clone(),
            kind,
            callback,
        });
    }
}

struct Mascot {
    owl: Element,
    fine: Option<MediaQueryList>,
    reduced: Option<MediaQueryList>,
    pointer: Option<(f64, f64)>,
    sector: Option<usize>,
    frame: Option<AnimationFrameRequestHandle>,
    payoff: Option<TimeoutHandle>,
    finish: Option<TimeoutHandle>,
    clicks: usize,
    last_click: Option<f64>,
}

impl Mascot {
    fn motion_enabled(&self) -> bool {
        !document().hidden()
            && !self.reduced.as_ref().is_some_and(MediaQueryList::matches)
            && !document()
                .document_element()
                .is_some_and(|root| root.get_attribute("data-motion").as_deref() == Some("reduce"))
    }

    fn can_aim(&self) -> bool {
        self.motion_enabled() && self.fine.as_ref().is_some_and(MediaQueryList::matches)
    }

    fn aim(&mut self) {
        self.frame = None;
        if !self.can_aim() {
            return;
        }
        let Some((x, y)) = self.pointer else { return };
        let rect = self.owl.get_bounding_client_rect();
        let dx = x - rect.x() - rect.width() / 2.0;
        let dy = y - rect.y() - rect.height() / 2.0;
        if dx.hypot(dy) < 70.0 {
            self.sector = None;
            let _ = self.owl.remove_attribute("data-mascot-direction");
            return;
        }
        let angle = dy.atan2(dx);
        if let Some(sector) = self.sector {
            let difference = angle - sector as f64 * SECTOR;
            if difference.sin().atan2(difference.cos()).abs() < SECTOR / 2.0 + 0.12 {
                return;
            }
        }
        let sector = ((angle / SECTOR).round() as i32).rem_euclid(8) as usize;
        self.sector = Some(sector);
        let _ = self
            .owl
            .set_attribute("data-mascot-direction", &CLOCKWISE[sector].to_string());
    }

    fn show_reaction(&self, frame: u8) {
        let _ = self
            .owl
            .set_attribute("data-mascot-reaction", &frame.to_string());
    }

    fn clear_reaction(&mut self) {
        for handle in [self.payoff.take(), self.finish.take()]
            .into_iter()
            .flatten()
        {
            handle.clear();
        }
        let _ = self.owl.remove_attribute("data-mascot-reaction");
        let _ = self.owl.remove_attribute("data-mascot-bounce");
    }

    fn reset(&mut self) {
        if let Some(frame) = self.frame.take() {
            frame.cancel();
        }
        self.clear_reaction();
        self.pointer = None;
        self.sector = None;
        self.clicks = 0;
        self.last_click = None;
        let _ = self.owl.remove_attribute("data-mascot-direction");
    }
}

fn schedule_aim(state: &Rc<RefCell<Mascot>>) {
    let mut mascot = state.borrow_mut();
    if mascot.frame.is_none() && mascot.pointer.is_some() && mascot.can_aim() {
        let next = state.clone();
        mascot.frame = request_animation_frame_with_handle(move || next.borrow_mut().aim()).ok();
    }
}

fn react(state: &Rc<RefCell<Mascot>>) {
    let mut mascot = state.borrow_mut();
    if !mascot.motion_enabled() {
        return;
    }
    mascot.clear_reaction();
    let now = window()
        .performance()
        .map_or_else(js_sys::Date::now, |clock| clock.now());
    let clicks = if mascot.last_click.is_some_and(|last| now - last < 1600.0) {
        mascot.clicks + 1
    } else {
        1
    };
    mascot.last_click = Some(now);
    mascot.clicks = if clicks == 4 { 0 } else { clicks };
    let _ = mascot.owl.get_bounding_client_rect();
    let _ = mascot.owl.set_attribute("data-mascot-bounce", "");
    let duration = if clicks == 4 {
        mascot.show_reaction(7);
        1100
    } else {
        mascot.show_reaction(0);
        let next = state.clone();
        mascot.payoff = set_timeout_with_handle(
            move || {
                let mascot = next.borrow();
                if mascot.motion_enabled() {
                    mascot.show_reaction(PAYOFF[clicks - 1]);
                }
            },
            Duration::from_millis(120),
        )
        .ok();
        560
    };
    let next = state.clone();
    mascot.finish = set_timeout_with_handle(
        move || next.borrow_mut().clear_reaction(),
        Duration::from_millis(duration),
    )
    .ok();
}
