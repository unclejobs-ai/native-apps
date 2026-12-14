//! The shared base every app builds on: names re-exported from
//! [`crate::generated`] (the 1:1 port of Crewboard's `tokens.css` / Quiet /
//! `motion.ts`, see `TOKENS-MAP.md`) plus the CRITERIA values still pending a
//! tokens.css variable. Nothing here is hand-typed except [`crate::tokens::pending`].

use crate::Palette;
use crate::generated::{dark, light, scale};
use crate::tokens::pending;

/// 4-grid spacing (CRITERIA §3).
pub const SPACE_0H: f32 = pending::SPACE_0H;
pub const SPACE_1: f32 = scale::SPACE_1;
pub const SPACE_1H: f32 = pending::SPACE_1H;
pub const SPACE_2: f32 = scale::SPACE_2;
pub const SPACE_3: f32 = scale::SPACE_3;
pub const SPACE_4: f32 = scale::SPACE_4;
pub const SPACE_5: f32 = scale::SPACE_5;

/// A type step: size and line height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    pub size: f32,
    pub line: f32,
}

/// Type scale (CRITERIA §2): three heading sizes, body, row, label.
pub const H1: Step = Step {
    size: scale::FS_TITLE,
    line: pending::LH_TITLE,
};
pub const H2: Step = Step {
    size: pending::H2.0,
    line: pending::H2.1,
};
pub const H3: Step = Step {
    size: pending::H3.0,
    line: pending::H3.1,
};
pub const BODY: Step = Step {
    size: scale::FS_BODY,
    line: pending::LH_BODY,
};
pub const ROW: Step = Step {
    size: scale::FS_META,
    line: scale::LH_META,
};
pub const LABEL: Step = Step {
    size: scale::FS_LABEL,
    line: pending::LH_LABEL,
};

pub const PILL: f32 = scale::R_PILL;
pub const DOT: f32 = scale::STATUS_DOT_SIZE;

/// Motion durations in ms (tokens.css; `motion.ts` differs, see TOKENS-MAP.md).
pub const FAST_MS: u64 = scale::DURATION_FAST_MS;
pub const BASE_MS: u64 = scale::DURATION_BASE_MS;
pub const ENTER_MS: u64 = scale::DURATION_ENTER_MS;
pub const EXIT_MS: u64 = scale::DURATION_EXIT_MS;
pub const LOADER_DELAY_MS: u64 = pending::LOADER_DELAY_MS;
pub const LOADER_MIN_MS: u64 = pending::LOADER_MIN_MS;

/// Quiet light with the brick key accent.
pub const QUIET_LIGHT: Palette = Palette {
    ground: light::SURFACE_TRAY,
    panel: light::SURFACE_SHELL,
    card: light::SURFACE_CARD,
    overlay: light::SURFACE_OVERLAY,
    ink: light::INK_1,
    ink2: light::INK_2,
    ink3: light::INK_3,
    hair: light::BORDER_HAIR,
    line: light::BORDER_LINE,
    accent: light::ACCENT_KEY,
    accent_fg: light::ACCENT_KEY_FG,
    accent_ink: light::ACCENT_KEY_INK,
    accent_soft: light::ACCENT_KEY_SOFT,
    success: light::STATUS_EMERALD,
    warning: light::STATUS_AMBER,
    danger: light::STATUS_CRIMSON,
    info: light::STATUS_COBALT,
    mesh: [
        light::COPILOT_MESH_WARM.with_alpha(0.30),
        light::COPILOT_MESH_ROSE.with_alpha(0.22),
        light::COPILOT_MESH_VIOLET.with_alpha(0.20),
    ],
};

/// Quiet dark with the brick key accent.
pub const QUIET_DARK: Palette = Palette {
    ground: dark::SURFACE_TRAY,
    panel: dark::SURFACE_SHELL,
    card: dark::SURFACE_CARD,
    overlay: dark::SURFACE_OVERLAY,
    ink: dark::INK_1,
    ink2: dark::INK_2,
    ink3: dark::INK_3,
    hair: dark::BORDER_HAIR,
    line: dark::BORDER_LINE,
    accent: dark::ACCENT_KEY,
    accent_fg: dark::ACCENT_KEY_FG,
    accent_ink: dark::ACCENT_KEY_INK,
    accent_soft: dark::ACCENT_KEY_SOFT,
    success: dark::STATUS_EMERALD,
    warning: dark::STATUS_AMBER,
    danger: dark::STATUS_CRIMSON,
    info: dark::STATUS_COBALT,
    mesh: [
        dark::COPILOT_MESH_WARM.with_alpha(0.24),
        dark::COPILOT_MESH_ROSE.with_alpha(0.16),
        dark::COPILOT_MESH_VIOLET.with_alpha(0.16),
    ],
};
