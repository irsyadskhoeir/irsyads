//! WASM entrypoint mounting the IRSYADS institutional Leptos application.

use irsyads_website::App;
use leptos::mount::mount_to_body;

fn main() {
    mount_to_body(App);
}
