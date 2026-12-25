use rune::Color;
use rune::tok::{self, Theme};

/// Colours for one appearance: Rune's neutral theme tokens plus the few semantic
/// colours TrackWeight needs. Text colours hold at least 4.5:1 contrast on both
/// the window background and the card surface.
pub struct Paint {
    pub t: Theme,
    pub accent: Color,
    /// Accent dark enough to read as small text (the regular accent is for lines,
    /// dots and other non-text marks).
    pub accent_text: Color,
    pub success: Color,
    pub warn: Color,
    /// One device pixel, for hairlines.
    pub hair: f32,
}

pub fn paint(dark: bool, scale: f32) -> Paint {
    let t = tok::theme(dark);
    let accent = tok::accent(0, dark);
    let hair = 1.0 / scale.max(1.0);
    if dark {
        Paint {
            t,
            accent,
            accent_text: accent,
            // 9.7:1 and 10.7:1 on the card surface.
            success: Color::srgb_u8(74, 222, 128),
            warn: Color::srgb_u8(255, 196, 102),
            hair,
        }
    } else {
        Paint {
            t,
            accent,
            // 6.3:1 on the card and 5.7:1 on the window background.
            accent_text: Color::srgb_u8(28, 92, 190),
            // 5.1:1 and 5.0:1 on the card surface.
            success: Color::srgb_u8(26, 127, 55),
            warn: Color::srgb_u8(146, 84, 0),
            hair,
        }
    }
}
