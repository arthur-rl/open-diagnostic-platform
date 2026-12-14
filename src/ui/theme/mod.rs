//! App-wide colours. Registered as a GPUI global; read with `cx.global::<Theme>()`.

use gpui_kit::{App, Global, Hsla, rgb};

/// Font used for codes, addresses and other fixed-width values.
pub const MONO_FONT: &str = "Consolas";

#[derive(Clone)]
pub struct Theme {
    pub bg: Hsla,      // sidebar / app chrome
    pub panel: Hsla,   // content panels
    pub surface: Hsla, // cards, hover
    pub raised: Hsla,  // selected rows, badges
    pub border: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla, // text drawn on the accent colour
    pub ok: Hsla,
    pub warn: Hsla,
    pub danger: Hsla,
}

impl Global for Theme {}

impl Theme {
    pub fn dark() -> Self {
        fn c(hex: u32) -> Hsla {
            rgb(hex).into()
        }
        Self {
            bg: c(0x14171C),
            panel: c(0x171A20),
            surface: c(0x1B1F26),
            raised: c(0x252B35),
            border: c(0x2C323D),
            text: c(0xE6E9EE),
            muted: c(0x8A93A3),
            accent: c(0x4FB8C4),
            on_accent: c(0x0B1A1D),
            ok: c(0x5FBF8A),
            warn: c(0xE5A93C),
            danger: c(0xE5645A),
        }
    }
}

/// Call once at startup.
pub fn init(cx: &mut App) {
    cx.set_global(Theme::dark());
}
