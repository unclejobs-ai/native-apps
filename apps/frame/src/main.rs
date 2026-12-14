//! `frame [doc-id | frame://doc/<id>]`: open one Crewboard Library item.

use frame::{SPEC, view::FrameView};
use gpui_kit::AppContext as _;
use native_core::{
    api::Client,
    deeplink::{self, Action},
    keychain,
    settings::{Settings, default_path},
    shell,
};

fn main() {
    let settings = default_path(SPEC.title)
        .map(|p| Settings::load(&p))
        .unwrap_or_default();
    let doc_id = std::env::args()
        .nth(1)
        .map(|arg| match deeplink::parse(&arg) {
            Ok(link) => match link.action {
                Action::OpenDoc(id) => id,
                other => {
                    eprintln!("frame: {other:?} is not handled yet; opening the last document");
                    settings.last_doc.clone().unwrap_or_default()
                }
            },
            Err(_) => arg,
        })
        .or_else(|| settings.last_doc.clone())
        .unwrap_or_default();
    let token = keychain::read_token()
        .map_err(|e| eprintln!("frame: {e}"))
        .ok();
    let client = Client::new(settings.crewboard_url.clone(), token);
    shell::run(SPEC, settings.appearance, move |mode, window, cx| {
        cx.new(|cx| FrameView::new(SPEC.theme, mode, client, doc_id, window, cx))
    });
}
