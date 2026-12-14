//! gpui-kit theme mapping: an [`AppTheme`] becomes two gpui-kit
//! `ThemeConfig`s (light and dark), so stock gpui-kit components pick up the
//! app's colours, radius and font size.

use std::rc::Rc;

use gpui_kit::App;
use gpui_kit::component::{Theme, ThemeConfig, ThemeMode};
use serde_json::{Value, json};

use crate::{AppTheme, Mode, base};

/// The gpui-kit theme file (one theme) for `theme` in `mode`.
pub fn theme_config(theme: &AppTheme, mode: Mode) -> Value {
    let p = theme.palette(mode);
    let m = &theme.metrics;
    let colors: [(&str, crate::Color); 47] = [
        ("background", p.panel),
        ("foreground", p.ink),
        ("border", p.line),
        ("input.border", p.line),
        ("ring", p.accent),
        ("caret", p.accent),
        ("selection.background", p.accent_soft),
        ("primary.background", p.accent),
        ("primary.foreground", p.accent_fg),
        ("primary.hover.background", p.accent_ink),
        ("primary.active.background", p.accent_ink),
        ("secondary.background", p.card),
        ("secondary.foreground", p.ink),
        ("secondary.hover.background", p.hair),
        ("secondary.active.background", p.line),
        ("muted.background", p.card),
        ("muted.foreground", p.ink3),
        ("accent.background", p.accent_soft),
        ("accent.foreground", p.accent_ink),
        ("popover.background", p.overlay),
        ("popover.foreground", p.ink),
        ("group_box.background", p.card),
        ("group_box.foreground", p.ink),
        ("sidebar.background", p.ground),
        ("sidebar.foreground", p.ink2),
        ("sidebar.border", p.ground),
        ("sidebar.accent.background", p.accent_soft),
        ("sidebar.accent.foreground", p.accent_ink),
        ("sidebar.primary.background", p.accent),
        ("sidebar.primary.foreground", p.accent_fg),
        ("title_bar.background", p.ground),
        ("title_bar.border", p.ground),
        ("list.background", p.panel),
        ("list.active.background", p.accent_soft),
        ("list.hover.background", p.hair),
        ("link", p.accent_ink),
        ("link.hover", p.accent),
        ("link.active", p.accent),
        ("success.background", p.success),
        ("warning.background", p.warning),
        ("danger.background", p.danger),
        ("info.background", p.info),
        ("skeleton.background", p.card),
        ("scrollbar.background", p.panel.alpha(0)),
        ("scrollbar.thumb.background", p.ink3.alpha(0x59)),
        ("scrollbar.thumb.hover.background", p.ink3.alpha(0x8C)),
        ("window.border", p.ground),
    ];
    let colors: serde_json::Map<String, Value> = colors
        .iter()
        .map(|(k, v)| ((*k).to_owned(), Value::String(v.css())))
        .collect();
    json!({
        "name": format!("{} {}", theme.name, if mode == Mode::Dark { "Dark" } else { "Light" }),
        "mode": if mode == Mode::Dark { "dark" } else { "light" },
        "font.size": base::BODY.size,
        "radius": radius(m.control_radius),
        "radius.lg": radius(m.card_radius),
        "shadow": false,
        "colors": colors,
    })
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "radii are small positive whole pixels"
)]
fn radius(px: f32) -> usize {
    px.round() as usize
}

/// Install `theme` into gpui-kit and switch to `mode`.
///
/// # Errors
/// Returns the serde error if the generated theme file does not parse (a bug
/// in [`theme_config`], caught by the tests).
pub fn install(theme: &AppTheme, mode: Mode, cx: &mut App) -> Result<(), serde_json::Error> {
    let light: ThemeConfig = serde_json::from_value(theme_config(theme, Mode::Light))?;
    let dark: ThemeConfig = serde_json::from_value(theme_config(theme, Mode::Dark))?;
    Theme::update(cx, |t| {
        t.light_theme = Rc::new(light);
        t.dark_theme = Rc::new(dark);
    });
    Theme::change(
        match mode {
            Mode::Light => ThemeMode::Light,
            Mode::Dark => ThemeMode::Dark,
        },
        None,
        cx,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_file_parses_and_keeps_its_colours() {
        for theme in crate::ALL {
            for mode in [Mode::Light, Mode::Dark] {
                let value = theme_config(theme, mode);
                let parsed: ThemeConfig = serde_json::from_value(value.clone()).unwrap();
                let back = serde_json::to_value(&parsed).unwrap();
                assert_eq!(
                    back["colors"]["background"], value["colors"]["background"],
                    "{}",
                    theme.id
                );
                assert_eq!(
                    back["colors"]["primary.background"],
                    value["colors"]["primary.background"]
                );
                assert_eq!(back["radius"], value["radius"]);
            }
        }
    }
}
