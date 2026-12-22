use gpui::{Div, Rgba, Svg, div, prelude::*, px, rgb, svg};

pub(super) trait AlignStart: gpui::Styled + Sized {
    fn self_start(mut self) -> Self {
        self.style().align_self = Some(gpui::AlignItems::FlexStart);
        self
    }
}
impl<T: gpui::Styled> AlignStart for T {}

pub(super) fn icon(path: &'static str, color: Rgba) -> Svg {
    svg()
        .path(path)
        .size(px(17.))
        .text_color(color)
        .flex_shrink_0()
}

pub(super) fn icon_bytes(path: &str) -> Option<&'static [u8]> {
    macro_rules! outline {
        ($content:literal) => {
            concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">"#, $content, "</svg>").as_bytes()
        };
    }
    Some(match path {
        "calculator" => outline!(
            r#"<rect x="5" y="2.8" width="14" height="18.4" rx="3"/><path d="M8.5 7h7m-7 4h1m5 0h1m-7 4h1m5 0h1m-7 3h1m5 0h1"/>"#
        ),
        "convert" => outline!(r#"<path d="M3 8h17m-4-4 4 4-4 4m5 4H4m4-4-4 4 4 4"/>"#),
        "swap" => outline!(r#"<path d="M8 4v16m-4-4 4 4 4-4m4 4V4m-4 4 4-4 4 4"/>"#),
        "binary" => outline!(
            r#"<rect x="3.5" y="4" width="17" height="16" rx="3"/><path d="M7.5 9h3v6h-3zM14 10l2-1v6"/>"#
        ),
        "graph" => outline!(r#"<path d="M4 4v16h16M6 15c4 1 4-7 8-7 3 0 3 3 6 3"/>"#),
        "formulas" => outline!(
            r#"<path d="M16 4h-3c-2 0-3 2-3.5 5L8 17c-.3 2-1 3-3 3H3m4-10h7m0 5 5 5m0-5-5 5"/>"#
        ),
        "notes" => outline!(
            r#"<rect x="4" y="3" width="16" height="18" rx="2"/><path d="M8 8h8M8 12h8M8 16h3m4 0h1"/>"#
        ),
        "dates" => outline!(
            r#"<rect x="3" y="5" width="18" height="16" rx="3"/><path d="M7 3v4m10-4v4M3 10h18M7 14h3m4 0h3m-10 4h3"/>"#
        ),
        "updates" => outline!(
            r#"<path d="M20 10a8 8 0 0 0-14-4l-2 2m0-5v5h5m-5 6a8 8 0 0 0 14 4l2-2m0 5v-5h-5"/>"#
        ),
        "currency" => outline!(
            r#"<circle cx="12" cy="12" r="9"/><path d="M15 8c-1-2-6-2-6 1s6 2 6 5-5 3-6 1m3-9v12"/>"#
        ),
        "burst" => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><path fill="white" d="M50 3 C56 3 58 15 64 18 C70 20 79 11 84 16 C89 21 80 30 82 36 C85 42 97 44 97 50 C97 56 85 58 82 64 C80 70 89 79 84 84 C79 89 70 80 64 82 C58 85 56 97 50 97 C44 97 42 85 36 82 C30 80 21 89 16 84 C11 79 20 70 18 64 C15 58 3 56 3 50 C3 44 15 42 18 36 C20 30 11 21 16 16 C21 11 30 20 36 18 C42 15 44 3 50 3Z"/></svg>"#,
        "settings" => outline!(r#"<path d="M5 6h14M5 12h14M5 18h14m-9-14v4m5 2v4m-7 2v4"/>"#),
        "info" => outline!(
            r#"<circle cx="12" cy="12" r="9"/><path d="M12 16v-4m0-4h.01"/>"#
        ),
        "github" => outline!(
            r#"<path d="M9 19c-4.5 1.4-4.5-2.3-6-2.8m12 5v-3.5a3.1 3.1 0 0 0-.9-2.4c3-.3 6.1-1.5 6.1-6.7a5.2 5.2 0 0 0-1.4-3.6 4.8 4.8 0 0 0-.1-3.6s-1.1-.4-3.7 1.4a12.7 12.7 0 0 0-6.8 0C5.6 1.9 4.5 2.3 4.5 2.3a4.8 4.8 0 0 0-.1 3.6A5.2 5.2 0 0 0 3 9.5c0 5.2 3.1 6.4 6.1 6.7a3.1 3.1 0 0 0-.9 2.4V22"/>"#
        ),
        "code" => outline!(r#"<path d="m16 18 6-6-6-6M8 6l-6 6 6 6"/>"#),
        "globe" => outline!(
            r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a13.5 13.5 0 0 0 0 18 13.5 13.5 0 0 0 0-18Z"/>"#
        ),
        "help" => outline!(
            r#"<circle cx="12" cy="12" r="9"/><path d="M9.5 9.5a2.5 2.5 0 1 1 4.1 1.9C12.5 12.4 12 13 12 14m0 3h.01"/>"#
        ),
        "pin" => outline!(
            r#"<path d="M12 17v5M9 4h6l-1 6 3 3v2H7v-2l3-3-1-6z"/>"#
        ),
        "expand" => outline!(
            r#"<path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/>"#
        ),
        "compact" => outline!(
            r#"<path d="M4 14h6v6M20 10h-6V4M14 10l7-7M10 14l-7 7"/>"#
        ),
        "history" => outline!(
            r#"<path d="M3 12a9 9 0 1 0 3-6.7L3 8m0-5v5h5m4-1v5l3 2"/>"#
        ),
        "check" => outline!(r#"<path d="M5 13l4 4L19 7"/>"#),
        "wallet" => outline!(
            r#"<rect x="3" y="6" width="18" height="13" rx="2.5"/><path d="M16 12.5h3.5M4.5 6l12-2.5v2.5"/>"#
        ),
        "trending" => outline!(r#"<path d="M3 17l6-6 4 4 8-8m-6 0h6v6"/>"#),
        "percent" => outline!(
            r#"<path d="M19 5 5 19"/><circle cx="7" cy="7" r="2.2"/><circle cx="17" cy="17" r="2.2"/>"#
        ),
        "receipt" => outline!(
            r#"<path d="M6 3v18l3-2 3 2 3-2 3 2V3l-3 2-3-2-3 2-3-2Zm3 6h6M9 13h4"/>"#
        ),
        "car" => outline!(
            r#"<path d="M5 11l2-5h10l2 5M4 11h16v6H4z"/><circle cx="7.5" cy="17" r="1.5"/><circle cx="16.5" cy="17" r="1.5"/>"#
        ),
        "clock" => outline!(r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3.5 2"/>"#),
        "bolt" => outline!(r#"<path d="M13 2 4 14h7l-1 8 9-12h-7l1-8Z"/>"#),
        "heart" => outline!(
            r#"<path d="M12 20s-7-4.5-8.5-9A4.8 4.8 0 0 1 12 6.5 4.8 4.8 0 0 1 20.5 11c-1.5 4.5-8.5 9-8.5 9Z"/>"#
        ),
        "plus" => outline!(r#"<path d="M12 5v14M5 12h14"/>"#),
        "edit" => outline!(
            r#"<path d="M15 4 20 9 9 20H4v-5L15 4Zm-2 2 5 5"/>"#
        ),
        "trash" => outline!(
            r#"<path d="M4 7h16m-10 4v6m4-6v6M6 7l1 13h10l1-13M9 7V4h6v3"/>"#
        ),
        "upload" => outline!(r#"<path d="M12 16V4m-5 5 5-5 5 5M4 20h16"/>"#),
        "download" => outline!(r#"<path d="M12 4v12m-5-5 5 5 5-5M4 20h16"/>"#),
        "sparkles" => outline!(
            r#"<path d="M12 3l1.6 4.4L18 9l-4.4 1.6L12 15l-1.6-4.4L6 9l4.4-1.6L12 3Zm6.5 12 .8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8.8-2.2Z"/>"#
        ),
        _ => return None,
    })
}

pub(super) const DEFAULT_SEED: u32 = 0x0078d4;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Palette {
    pub high_contrast: bool,
    pub bg: Rgba,
    pub rail: Rgba,
    pub panel: Rgba,
    pub key: Rgba,
    pub line: Rgba,
    pub text: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    pub accent_text: Rgba,
    pub hero: Rgba,
    pub hero_text: Rgba,
    pub selected: Rgba,
    pub selected_text: Rgba,
    pub tertiary: Rgba,
    pub tertiary_text: Rgba,
    pub danger: Rgba,
    pub inverse_bg: Rgba,
    pub inverse_text: Rgba,
    pub inverse_accent: Rgba,
    pub curves: [Rgba; 3],
}

impl Palette {
    pub fn new(light: bool, high: bool) -> Self {
        Self::personalized(light, high, None, calculator_rs::model::ColorStyle::Tonal)
    }

    pub fn personalized(
        light: bool,
        high: bool,
        seed: Option<u32>,
        style: calculator_rs::model::ColorStyle,
    ) -> Self {
        if high {
            return Self {
                high_contrast: true,
                bg: rgb(0),
                rail: rgb(0),
                panel: rgb(0),
                key: rgb(0),
                line: rgb(0xffffff),
                text: rgb(0xffffff),
                muted: rgb(0xffffff),
                accent: rgb(0xffff00),
                accent_text: rgb(0),
                hero: rgb(0),
                hero_text: rgb(0xffffff),
                selected: rgb(0x262600),
                selected_text: rgb(0xffff00),
                tertiary: rgb(0x262600),
                tertiary_text: rgb(0xffffff),
                danger: rgb(0xffa0a0),
                inverse_bg: rgb(0xffffff),
                inverse_text: rgb(0x000000),
                inverse_accent: rgb(0x0000ff),
                curves: [rgb(0xffff00), rgb(0x80ffff), rgb(0xffa0ff)],
            };
        }
        use gpui_kit_material_color::{
            ColorRole as Role,
            dynamic::{SeedScheme, Variant},
        };
        let variant = match style {
            calculator_rs::model::ColorStyle::Tonal => Variant::TonalSpot,
            calculator_rs::model::ColorStyle::Neutral => Variant::Neutral,
            calculator_rs::model::ColorStyle::Expressive => Variant::Expressive,
        };
        let scheme = SeedScheme::new(seed.unwrap_or(DEFAULT_SEED))
            .variant(variant)
            .dark(!light)
            .scheme();
        let color = |role| {
            let c = scheme.get(role);
            gpui::rgba((c.to_argb() << 8) | 0xff)
        };
        let mix = |a: Rgba, b: Rgba, t: f32| Rgba {
            r: a.r + (b.r - a.r) * t,
            g: a.g + (b.g - a.g) * t,
            b: a.b + (b.b - a.b) * t,
            a: 1.,
        };
        let hero = color(Role::PRIMARY_CONTAINER);
        let accent = color(Role::PRIMARY);
        let (surface_tint, key_tint) = match style {
            calculator_rs::model::ColorStyle::Tonal => (0.14, 0.22),
            calculator_rs::model::ColorStyle::Neutral => (0.04, 0.08),
            calculator_rs::model::ColorStyle::Expressive => (0.18, 0.26),
        };
        let raw_bg = color(Role::SURFACE);
        let bg = if !light {
            // Lift dark background above AMOLED #000000 and tint with selected seed palette.
            let lifted = mix(raw_bg, rgb(0x1b2028), 0.45);
            mix(lifted, hero, surface_tint)
        } else {
            mix(raw_bg, hero, surface_tint * 0.45)
        };
        let rail = mix(
            if !light {
                mix(color(Role::SURFACE_CONTAINER_LOW), rgb(0x212731), 0.38)
            } else {
                color(Role::SURFACE_CONTAINER_LOW)
            },
            hero,
            surface_tint * 0.75,
        );
        let panel = mix(
            if !light {
                mix(color(Role::SURFACE_CONTAINER), rgb(0x262d38), 0.35)
            } else {
                color(Role::SURFACE_CONTAINER)
            },
            hero,
            surface_tint * 0.9,
        );
        let key = mix(
            if !light {
                mix(color(Role::SURFACE_CONTAINER_HIGH), rgb(0x2e3643), 0.3)
            } else {
                color(Role::SURFACE_CONTAINER_HIGH)
            },
            hero,
            key_tint,
        );
        let (tertiary, tertiary_text) = match style {
            calculator_rs::model::ColorStyle::Expressive => (
                color(Role::TERTIARY_CONTAINER),
                color(Role::ON_TERTIARY_CONTAINER),
            ),
            calculator_rs::model::ColorStyle::Tonal => (
                mix(color(Role::SECONDARY_CONTAINER), hero, 0.42),
                color(Role::ON_SECONDARY_CONTAINER),
            ),
            calculator_rs::model::ColorStyle::Neutral => (
                color(Role::SECONDARY_CONTAINER),
                color(Role::ON_SECONDARY_CONTAINER),
            ),
        };
        Self {
            high_contrast: false,
            bg,
            rail,
            panel,
            key,
            line: color(Role::OUTLINE_VARIANT),
            text: color(Role::ON_SURFACE),
            muted: color(Role::ON_SURFACE_VARIANT),
            accent,
            accent_text: color(Role::ON_PRIMARY),
            hero,
            hero_text: color(Role::ON_PRIMARY_CONTAINER),
            selected: color(Role::SECONDARY_CONTAINER),
            selected_text: color(Role::ON_SECONDARY_CONTAINER),
            tertiary,
            tertiary_text,
            danger: color(Role::ERROR),
            inverse_bg: color(Role::INVERSE_SURFACE),
            inverse_text: color(Role::INVERSE_ON_SURFACE),
            inverse_accent: color(Role::INVERSE_PRIMARY),
            curves: [
                color(Role::PRIMARY),
                color(Role::SECONDARY),
                color(Role::TERTIARY),
            ],
        }
    }
    pub fn card(self) -> Div {
        column()
            .bg(self.panel)
            .rounded(px(28.))
            .when(self.high_contrast, |c| c.border_1().border_color(self.line))
    }

    pub fn label(self, text: impl Into<gpui::SharedString>) -> Div {
        div().text_sm().text_color(self.muted).child(text.into())
    }
}

pub(super) fn row() -> Div {
    div().flex().flex_row().items_center()
}

pub(super) fn column() -> Div {
    div().flex().flex_col()
}

/// Prevents inner scroll-wheel events from bubbling into parent scrollers (GPUI 0.2.2
/// `overflow_y_scroll` listens in `DispatchPhase::Bubble` without stopping propagation).
pub(super) fn contain_scroll(child: impl IntoElement) -> Div {
    div()
        .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
        .child(child)
}

pub(super) fn icon_badge(
    glyph: &'static str,
    size_px: f32,
    icon_px: f32,
    bg: Rgba,
    fg: Rgba,
) -> Div {
    div()
        .size(px(size_px))
        .flex_shrink_0()
        .rounded(px(size_px * 0.5))
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .child(icon(glyph, fg).size(px(icon_px)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use calculator_rs::model::ColorStyle;

    #[test]
    fn styles_and_seed_change_the_palette_without_changing_high_contrast() {
        let purple = Palette::personalized(false, false, Some(0x6750a4), ColorStyle::Tonal);
        let green = Palette::personalized(false, false, Some(0x00aa77), ColorStyle::Tonal);
        let expressive =
            Palette::personalized(false, false, Some(0x6750a4), ColorStyle::Expressive);
        assert!(purple != green);
        assert!(purple != expressive);
        assert!(
            Palette::personalized(false, true, Some(0x00aa77), ColorStyle::Neutral)
                == Palette::new(false, true)
        );
    }

    #[test]
    fn color_preferences_survive_a_notebook_round_trip() {
        let mut book = calculator_rs::model::Notebook::default();
        book.color_seed = Some(0x008877);
        book.color_style = ColorStyle::Neutral;
        let saved = ron::to_string(&book).unwrap();
        let restored: calculator_rs::model::Notebook = ron::from_str(&saved).unwrap();
        assert_eq!(restored.color_seed, Some(0x008877));
        assert_eq!(restored.color_style, ColorStyle::Neutral);
    }
}
