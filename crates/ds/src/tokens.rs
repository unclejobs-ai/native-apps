//! Token value types: [`Color`], [`Bezier`], [`Spring`], and the CRITERIA
//! values that have no `tokens.css` variable yet ([`pending`]).

/// An sRGB colour with alpha, stored as `0xRRGGBBAA`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color(pub u32);

impl Color {
    /// An opaque colour from `0xRRGGBB` (the form `generated.rs` uses).
    pub const fn hex(rgb: u32) -> Self {
        Self((rgb << 8) | 0xFF)
    }

    /// Alias of [`Color::hex`].
    pub const fn rgb(rgb: u32) -> Self {
        Self::hex(rgb)
    }

    /// The same colour at another alpha byte (0–255).
    pub const fn alpha(self, alpha: u8) -> Self {
        Self((self.0 & !0xFF) | alpha as u32)
    }

    /// The same colour at another alpha (0.0–1.0), as CSS `rgb(… / a)` writes it.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "alpha is clamped to 0..=255 first"
    )]
    pub const fn with_alpha(self, alpha: f32) -> Self {
        let byte = (alpha * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        self.alpha(byte)
    }

    /// `#RRGGBBAA`, the form gpui-kit theme files parse.
    pub fn css(self) -> String {
        format!("#{:08X}", self.0)
    }

    /// Red, green, blue and alpha bytes.
    pub const fn channels(self) -> [u8; 4] {
        self.0.to_be_bytes()
    }

    /// The gpui colour.
    pub fn hsla(self) -> gpui_kit::Hsla {
        gpui_kit::rgba(self.0).into()
    }

    /// The opaque colour seen when this one sits over an opaque `under`.
    #[must_use]
    pub fn over(self, under: Self) -> Self {
        let [r, g, b, a] = self.channels();
        let [ur, ug, ub, _] = under.channels();
        let a = f64::from(a) / 255.0;
        let mix = |top: u8, bottom: u8| -> u32 {
            let v = f64::from(top).mul_add(a, f64::from(bottom) * (1.0 - a));
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "clamped to 0..=255"
            )]
            let byte = v.round().clamp(0.0, 255.0) as u32;
            byte
        };
        Self::hex((mix(r, ur) << 16) | (mix(g, ug) << 8) | mix(b, ub))
    }

    /// WCAG relative luminance of the opaque colour.
    pub fn luminance(self) -> f64 {
        let [r, g, b, _] = self.channels();
        let linear = |v: u8| {
            let c = f64::from(v) / 255.0;
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    }

    /// WCAG contrast ratio between two opaque colours.
    pub fn contrast(self, other: Self) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a > b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }
}

/// A CSS `cubic-bezier(x1, y1, x2, y2)` curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bezier(pub [f32; 4]);

/// A framer-motion spring (`src/lib/motion.ts`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}

/// CRITERIA values marked **(new)**: no `tokens.css` var yet (DS-DECISIONS).
/// Move each into tokens.css, regenerate, and delete it here.
pub mod pending {
    pub const SPACE_0H: f32 = 4.0;
    pub const SPACE_1H: f32 = 12.0;
    pub const LH_BODY: f32 = 26.0;
    pub const LH_TITLE: f32 = 32.0;
    pub const LH_LABEL: f32 = 16.0;
    pub const H2: (f32, f32) = (20.0, 28.0);
    pub const H3: (f32, f32) = (17.0, 24.0);
    pub const COLUMN_W: f32 = 680.0;
    /// Loader appears after this many ms and stays at least [`LOADER_MIN_MS`].
    pub const LOADER_DELAY_MS: u64 = 200;
    pub const LOADER_MIN_MS: u64 = 300;
    pub const FONT_UI: &str = "Geist";
    pub const FONT_MONO: &str = "Geist Mono";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_helpers() {
        assert_eq!(Color::hex(0xAD5A30).css(), "#AD5A30FF");
        assert_eq!(Color::hex(0xAD5A30).alpha(0x1F).css(), "#AD5A301F");
        assert_eq!(Color::hex(0xAD5A30).with_alpha(0.12).css(), "#AD5A301F");
        assert!((Color::hex(0xFFFFFF).contrast(Color::hex(0x000000)) - 21.0).abs() < 1e-9);
        assert_eq!(
            Color::hex(0xAD5A30)
                .with_alpha(0.12)
                .over(Color::hex(0xFFFFFF)),
            Color::hex(0xF5EBE6)
        );
    }
}
