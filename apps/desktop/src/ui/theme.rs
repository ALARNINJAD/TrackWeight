use rune::{Color, El, el};

use crate::app::ThemeMode;

pub struct Pal {
    pub bg_top: Color,
    pub bg_bottom: Color,
    pub card: Color,
    pub card_border: Color,
    pub elevated: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub accent: Color,
    pub accent_alt: Color,
    pub accent_soft: Color,
    pub success: Color,
    pub warn: Color,
}

pub fn palette(dark: bool) -> Pal {
    if dark {
        Pal {
            bg_top: Color::srgb_u8(23, 27, 40),
            bg_bottom: Color::srgb_u8(10, 12, 19),
            card: Color::srgba_u8(255, 255, 255, 12),
            card_border: Color::srgba_u8(255, 255, 255, 28),
            elevated: Color::srgba_u8(255, 255, 255, 22),
            text: Color::srgb_u8(246, 248, 253),
            muted: Color::srgb_u8(164, 173, 194),
            faint: Color::srgb_u8(112, 121, 142),
            accent: Color::srgb_u8(108, 166, 255),
            accent_alt: Color::srgb_u8(122, 224, 255),
            accent_soft: Color::srgba_u8(108, 166, 255, 34),
            success: Color::srgb_u8(92, 220, 172),
            warn: Color::srgb_u8(255, 196, 104),
        }
    } else {
        Pal {
            bg_top: Color::srgb_u8(243, 246, 252),
            bg_bottom: Color::srgb_u8(224, 231, 243),
            card: Color::srgba_u8(255, 255, 255, 235),
            card_border: Color::srgba_u8(15, 23, 42, 26),
            elevated: Color::srgba_u8(15, 23, 42, 14),
            text: Color::srgb_u8(17, 24, 39),
            muted: Color::srgb_u8(82, 94, 115),
            faint: Color::srgb_u8(128, 140, 160),
            accent: Color::srgb_u8(48, 110, 240),
            accent_alt: Color::srgb_u8(0, 166, 226),
            accent_soft: Color::srgba_u8(48, 110, 240, 30),
            success: Color::srgb_u8(16, 158, 118),
            warn: Color::srgb_u8(190, 122, 18),
        }
    }
}

pub fn theme_icon(pal: &Pal, mode: ThemeMode) -> El {
    match mode {
        ThemeMode::System => el()
            .size(14.0, 14.0)
            .child(
                el().size(12.0, 12.0)
                    .radius(6.0)
                    .border(1.5, pal.muted)
                    .absolute(1.0, 1.0),
            )
            .child(
                el().size(4.0, 8.0)
                    .radius(2.0)
                    .fill(pal.muted)
                    .absolute(6.0, 3.0),
            ),
        ThemeMode::Light => el()
            .size(14.0, 14.0)
            .child(
                el().size(6.0, 6.0)
                    .radius(3.0)
                    .fill(pal.muted)
                    .absolute(4.0, 4.0),
            )
            .child(
                el().size(1.5, 3.0)
                    .radius(0.75)
                    .fill(pal.muted)
                    .absolute(6.25, 0.0),
            )
            .child(
                el().size(1.5, 3.0)
                    .radius(0.75)
                    .fill(pal.muted)
                    .absolute(6.25, 11.0),
            )
            .child(
                el().size(3.0, 1.5)
                    .radius(0.75)
                    .fill(pal.muted)
                    .absolute(0.0, 6.25),
            )
            .child(
                el().size(3.0, 1.5)
                    .radius(0.75)
                    .fill(pal.muted)
                    .absolute(11.0, 6.25),
            ),
        ThemeMode::Dark => el()
            .size(14.0, 14.0)
            .child(
                el().size(11.0, 11.0)
                    .radius(5.5)
                    .fill(pal.muted)
                    .absolute(1.5, 2.0),
            )
            .child(
                el().size(9.0, 9.0)
                    .radius(4.5)
                    .fill(pal.elevated)
                    .absolute(5.0, 0.0),
            ),
    }
}
