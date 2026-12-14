//! inkwake: an empty themed window in this tracer.

use gpui_kit::AppContext as _;
use native_core::{
    settings::{Settings, default_path},
    shell::{self, AppSpec, Blank},
};

const SPEC: AppSpec = AppSpec {
    theme: &native_ds::INKWAKE,
    title: "Inkwake",
    width: 1200.0,
    height: 800.0,
};

fn main() {
    let settings = default_path(SPEC.title)
        .map(|p| Settings::load(&p))
        .unwrap_or_default();
    shell::run(SPEC, settings.appearance, |mode, _, cx| {
        cx.new(|_| Blank {
            theme: SPEC.theme,
            mode,
        })
    });
}
