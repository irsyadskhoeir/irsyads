//! WASM entrypoint mounting the IRSYADS Personal Portfolio Leptos application.

use irsyads_portfolio::App;
use leptos::mount::mount_to_body;

fn main() {
    #[cfg(all(feature = "staging", target_arch = "wasm32"))]
    if web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.body())
        .is_some_and(|body| body.has_attribute("data-irsyads-print"))
    {
        irsyads_portfolio::activate_print_document();
        return;
    }
    mount_to_body(App);
}
