//! Design tokens for the native apps.
//!
//! One shared base (spacing, type, radii, motion, the Quiet surfaces) and one
//! [`AppTheme`] per app with its own light and dark palette and its own control
//! metrics. Screens take every colour and size from here; no screen holds a
//! colour literal. Values cite `crewboard-ds-1214/CRITERIA.md` (shared base).
//! Per-app accents are placeholders until `CRITERIA-APPS.md` lands; each
//! placeholder is marked with [`AppTheme::placeholder`].

pub mod base;
pub mod generated;
mod kit;
pub mod tokens;

pub use kit::{install, theme_config};
pub use tokens::Color;

/// Every colour a screen may use, for one mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// L0 window ground, behind panels and the left list.
    pub ground: Color,
    /// L1 panel: the page.
    pub panel: Color,
    /// L2 card inside a panel.
    pub card: Color,
    /// L3 float (menus, pills).
    pub overlay: Color,
    pub ink: Color,
    pub ink2: Color,
    pub ink3: Color,
    /// Hairline rule inside a card.
    pub hair: Color,
    /// Control outline.
    pub line: Color,
    /// The one meaning "yours to act on / where you are typing".
    pub accent: Color,
    pub accent_fg: Color,
    /// Text on the soft accent wash.
    pub accent_ink: Color,
    /// Selected row, text selection.
    pub accent_soft: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub info: Color,
    /// Three blooms for the one mesh surface per screen (large, non-text).
    pub mesh: [Color; 3],
}

/// Control and layout sizes, in logical pixels. These differ per app on purpose
/// (owner 12-14: 「버튼이나 규격도 조금씩 다르게」).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub control_h: f32,
    pub control_radius: f32,
    pub row_h: f32,
    pub panel_radius: f32,
    pub card_radius: f32,
    pub row_radius: f32,
    pub title_row: f32,
    pub left_list: f32,
    pub column: f32,
    pub gap: f32,
}

/// One app's theme: identity, both palettes and metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppTheme {
    pub id: &'static str,
    pub name: &'static str,
    pub light: Palette,
    pub dark: Palette,
    pub metrics: Metrics,
    /// `true` while the accent and surfaces are placeholders awaiting `CRITERIA-APPS.md`.
    pub placeholder: bool,
}

/// Light or dark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    Light,
    Dark,
}

impl AppTheme {
    pub const fn palette(&self, mode: Mode) -> &Palette {
        match mode {
            Mode::Light => &self.light,
            Mode::Dark => &self.dark,
        }
    }
}

/// Frame: an Explorer-like reading app. Arc/Dia mood (cool ground, violet
/// accent, rose–periwinkle–lavender mesh) on large non-text surfaces only,
/// over the Quiet base. Compact controls (28) with an 8 radius.
/// PLACEHOLDER accent and ground until `CRITERIA-APPS.md` lands.
pub const FRAME: AppTheme = AppTheme {
    id: "frame",
    name: "Frame",
    light: Palette {
        ground: Color::hex(0xECEDF3),
        card: Color::hex(0xF5F5F9),
        accent: Color::hex(0x5348C7),
        accent_ink: Color::hex(0x3E3499),
        accent_soft: Color::hex(0x5348C7).with_alpha(0.12),
        mesh: [
            Color::hex(0xF2B8CF).with_alpha(0.35),
            Color::hex(0xB6C6F4).with_alpha(0.30),
            Color::hex(0xC9B6F2).with_alpha(0.28),
        ],
        ..base::QUIET_LIGHT
    },
    dark: Palette {
        ground: Color::hex(0x1E1E26),
        panel: Color::hex(0x16161C),
        card: Color::hex(0x25252F),
        accent: Color::hex(0xA79CF5),
        accent_fg: Color::hex(0x16161C),
        accent_ink: Color::hex(0xC3BBFA),
        accent_soft: Color::hex(0xA79CF5).with_alpha(0.15),
        mesh: [
            Color::hex(0xB0577A).with_alpha(0.24),
            Color::hex(0x4F63A8).with_alpha(0.24),
            Color::hex(0x6E55B0).with_alpha(0.22),
        ],
        ..base::QUIET_DARK
    },
    metrics: Metrics {
        control_h: 28.0,
        control_radius: 8.0,
        row_h: 28.0,
        panel_radius: 20.0,
        card_radius: 14.0,
        row_radius: 10.0,
        title_row: 48.0,
        left_list: 240.0,
        column: 680.0,
        gap: 8.0,
    },
    placeholder: true,
};

/// Inkwake: a warm paper sheet with the pen-green reply ink, from the Go
/// source's `theme.go` palette (paper and dark). Pill controls, 32 high.
pub const INKWAKE: AppTheme = AppTheme {
    id: "inkwake",
    name: "Inkwake",
    light: Palette {
        ground: Color::hex(0xF0EDE5),
        panel: Color::hex(0xFDFCF9),
        card: Color::hex(0xF5F2EB),
        overlay: Color::hex(0xFDFCF9),
        ink: Color::hex(0x22201C),
        ink2: Color::hex(0x54504A),
        ink3: Color::hex(0x6E6960),
        hair: Color::hex(0x22201C).with_alpha(0.10),
        line: Color::hex(0x22201C).with_alpha(0.15),
        accent: Color::hex(0x1F5C4B),
        accent_fg: Color::hex(0xFDFCF9),
        accent_ink: Color::hex(0x1F5C4B),
        accent_soft: Color::hex(0xD5E6DC),
        success: generated::light::STATUS_EMERALD,
        warning: generated::light::STATUS_AMBER,
        danger: Color::hex(0x983F30),
        info: generated::light::STATUS_COBALT,
        mesh: [
            Color::hex(0xEDF3EE),
            Color::hex(0xF6E6DB),
            Color::hex(0xF5F2EB),
        ],
    },
    dark: Palette {
        ground: Color::hex(0x151412),
        panel: Color::hex(0x1E1D1A),
        card: Color::hex(0x272522),
        overlay: Color::hex(0x272522),
        ink: Color::hex(0xECE7DD),
        ink2: Color::hex(0xB8B2A6),
        ink3: Color::hex(0x9A9489),
        hair: Color::hex(0xECE7DD).with_alpha(0.10),
        line: Color::hex(0xECE7DD).with_alpha(0.15),
        accent: Color::hex(0x9AD6BD),
        accent_fg: Color::hex(0x1E1D1A),
        accent_ink: Color::hex(0x9AD6BD),
        accent_soft: Color::hex(0x2C3F37),
        success: Color::hex(0x6CC79A),
        warning: Color::hex(0xE0B45C),
        danger: Color::hex(0xFFA99D),
        info: Color::hex(0x8FB1E2),
        mesh: [
            Color::hex(0x222B27),
            Color::hex(0x3A2C25),
            Color::hex(0x272522),
        ],
    },
    metrics: Metrics {
        control_h: 32.0,
        control_radius: 999.0,
        row_h: 28.0,
        panel_radius: 20.0,
        card_radius: 14.0,
        row_radius: 10.0,
        title_row: 48.0,
        left_list: 240.0,
        column: 680.0,
        gap: 8.0,
    },
    placeholder: true,
};

/// Folio: the Quiet surfaces with the cobalt status accent; roomier 36
/// controls, radius 10. PLACEHOLDER accent until `CRITERIA-APPS.md` lands.
pub const FOLIO: AppTheme = AppTheme {
    id: "folio",
    name: "Folio",
    light: Palette {
        accent: generated::light::STATUS_COBALT,
        accent_ink: generated::light::STATUS_COBALT_INK,
        accent_soft: generated::light::STATUS_COBALT_SOFT,
        ..base::QUIET_LIGHT
    },
    dark: Palette {
        accent: generated::dark::STATUS_COBALT,
        accent_ink: generated::dark::STATUS_COBALT_INK,
        accent_soft: generated::dark::STATUS_COBALT_SOFT,
        ..base::QUIET_DARK
    },
    metrics: Metrics {
        control_h: 36.0,
        control_radius: 10.0,
        row_h: 32.0,
        panel_radius: 20.0,
        card_radius: 14.0,
        row_radius: 10.0,
        title_row: 48.0,
        left_list: 240.0,
        column: 680.0,
        gap: 8.0,
    },
    placeholder: true,
};

/// Every app theme, for checks that walk them all.
pub const ALL: [&AppTheme; 3] = [&FRAME, &INKWAKE, &FOLIO];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_and_controls_meet_contrast() {
        for theme in ALL {
            for mode in [Mode::Light, Mode::Dark] {
                let p = theme.palette(mode);
                let id = theme.id;
                assert!(p.ink.contrast(p.panel) >= 4.5, "{id} {mode:?} ink");
                assert!(
                    p.ink3.contrast(p.panel) >= 4.5,
                    "{id} {mode:?} ink3 on panel"
                );
                assert!(
                    p.ink3.contrast(p.ground) >= 4.5,
                    "{id} {mode:?} ink3 on ground"
                );
                assert!(
                    p.accent_fg.contrast(p.accent) >= 4.5,
                    "{id} {mode:?} primary button text"
                );
                assert!(
                    p.accent.contrast(p.panel) >= 3.0,
                    "{id} {mode:?} focus ring"
                );
            }
        }
    }

    #[test]
    fn every_app_looks_different() {
        for (i, a) in ALL.iter().enumerate() {
            for b in &ALL[i + 1..] {
                assert_ne!(a.light.accent, b.light.accent, "{} vs {}", a.id, b.id);
                assert_ne!(a.dark.accent, b.dark.accent, "{} vs {}", a.id, b.id);
                assert_ne!(
                    a.metrics.control_h, b.metrics.control_h,
                    "{} vs {}",
                    a.id, b.id
                );
                assert_ne!(
                    a.metrics.control_radius, b.metrics.control_radius,
                    "{} vs {}",
                    a.id, b.id
                );
            }
        }
    }

    #[test]
    fn settled_shell_sizes_hold() {
        for theme in ALL {
            let m = theme.metrics;
            assert_eq!(
                (m.panel_radius, m.card_radius, m.row_radius),
                (20.0, 14.0, 10.0)
            );
            assert_eq!((m.title_row, m.left_list, m.column), (48.0, 240.0, 680.0));
            assert!(m.panel_radius > m.card_radius && m.card_radius > m.row_radius);
        }
    }
}
