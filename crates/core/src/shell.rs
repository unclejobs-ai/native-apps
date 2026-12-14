//! The app shell: one themed window per app.

use gpui_kit::{
    App, Bounds, Entity, Render, TitlebarOptions, Window, WindowBounds, WindowOptions,
    assets::Assets, point, px, size,
};
use native_ds::{AppTheme, Mode};

use crate::settings::Appearance;

/// What an app tells the shell.
#[derive(Debug, Clone, Copy)]
pub struct AppSpec {
    pub theme: &'static AppTheme,
    pub title: &'static str,
    pub width: f32,
    pub height: f32,
}

/// Resolve an appearance setting against the system's.
pub fn mode_for(appearance: Appearance, system: Mode) -> Mode {
    match appearance {
        Appearance::Light => Mode::Light,
        Appearance::Dark => Mode::Dark,
        Appearance::Auto => system,
    }
}

/// Window options every app uses.
pub fn window_options(spec: &AppSpec) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(64.), px(64.)),
            size: size(px(spec.width), px(spec.height)),
        })),
        titlebar: Some(TitlebarOptions {
            title: Some(spec.title.into()),
            ..Default::default()
        }),
        window_min_size: Some(size(px(720.), px(480.))),
        ..Default::default()
    }
}

/// Install the app's theme in `mode` (logged, not fatal, when it fails).
pub fn theme(spec: &AppSpec, mode: Mode, cx: &mut App) {
    if let Err(e) = native_ds::install(spec.theme, mode, cx) {
        log::error!("theme {} did not install: {e}", spec.theme.id);
    }
}

/// Run the app: init gpui-kit, theme it and open one window
/// (`gpui_kit::open_window` wraps the view in gpui-kit's `Root`).
pub fn run<V: Render + 'static>(
    spec: AppSpec,
    appearance: Appearance,
    build: impl FnOnce(Mode, &mut Window, &mut App) -> Entity<V> + 'static,
) {
    gpui_kit::application().with_assets(Assets).run(move |cx| {
        gpui_kit::init(cx);
        let system = match cx.window_appearance() {
            gpui_kit::WindowAppearance::Dark | gpui_kit::WindowAppearance::VibrantDark => {
                Mode::Dark
            }
            _ => Mode::Light,
        };
        let mode = mode_for(appearance, system);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        theme(&spec, mode, cx);
        let opening = gpui_kit::open_window(window_options(&spec), cx, move |window, cx| {
            build(mode, window, cx)
        });
        cx.spawn(async move |cx| {
            if opening.await.is_err() {
                log::error!("the window did not open");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}

/// The empty themed window apps show until their own screens land: the
/// ground with one panel holding the app name.
#[derive(Debug)]
pub struct Blank {
    pub theme: &'static AppTheme,
    pub mode: Mode,
}

impl Render for Blank {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut gpui_kit::Context<Self>,
    ) -> impl gpui_kit::IntoElement {
        use gpui_kit::{ParentElement as _, Styled as _, div};
        let p = self.theme.palette(self.mode);
        let m = self.theme.metrics;
        div().size_full().bg(p.ground.hsla()).p(px(m.gap)).child(
            div()
                .size_full()
                .rounded(px(m.panel_radius))
                .bg(p.panel.hsla())
                .flex()
                .items_center()
                .justify_center()
                .text_color(p.ink3.hsla())
                .text_size(px(native_ds::base::H2.size))
                .child(self.theme.name),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appearance_resolves() {
        assert_eq!(mode_for(Appearance::Auto, Mode::Dark), Mode::Dark);
        assert_eq!(mode_for(Appearance::Auto, Mode::Light), Mode::Light);
        assert_eq!(mode_for(Appearance::Light, Mode::Dark), Mode::Light);
        assert_eq!(mode_for(Appearance::Dark, Mode::Light), Mode::Dark);
    }
}
