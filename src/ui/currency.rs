use super::{
    app::Calc,
    m3,
    theme::{AlignStart, column, icon, row},
    workspaces::conversion_text,
};
use gpui::prelude::*;
use gpui::{
    AnyElement, Context, Div, FontWeight, Rgba, SharedString, div, px, relative, rems, rgb,
};

fn currency_symbol(code: &str) -> SharedString {
    match code {
        "AUD" => SharedString::new_static("A$"),
        "BRL" => SharedString::new_static("R$"),
        "CAD" => SharedString::new_static("C$"),
        "CHF" => SharedString::new_static("Fr"),
        "CNY" | "JPY" => SharedString::new_static("¥"),
        "CZK" => SharedString::new_static("Kč"),
        "DKK" | "ISK" | "NOK" | "SEK" => SharedString::new_static("kr"),
        "EUR" => SharedString::new_static("€"),
        "GBP" => SharedString::new_static("£"),
        "HKD" => SharedString::new_static("HK$"),
        "HUF" => SharedString::new_static("Ft"),
        "IDR" => SharedString::new_static("Rp"),
        "ILS" => SharedString::new_static("₪"),
        "INR" => SharedString::new_static("₹"),
        "KRW" => SharedString::new_static("₩"),
        "MXN" => SharedString::new_static("MX$"),
        "MYR" => SharedString::new_static("RM"),
        "NZD" => SharedString::new_static("NZ$"),
        "PHP" => SharedString::new_static("₱"),
        "PLN" => SharedString::new_static("zł"),
        "RON" => SharedString::new_static("lei"),
        "SGD" => SharedString::new_static("S$"),
        "THB" => SharedString::new_static("฿"),
        "TRY" => SharedString::new_static("₺"),
        "USD" => SharedString::new_static("$"),
        "ZAR" => SharedString::new_static("R"),
        _ => code.to_owned().into(),
    }
}

#[derive(Clone, Copy)]
enum FlagStyle {
    H2(u32, u32),
    H3(u32, u32, u32),
    H3Dot(u32, u32, u32, u32),
    V3(u32, u32, u32),
    Cross(u32, u32, Option<u32>),
    CenteredCross(u32, u32, u32),
    Swiss,
    Disc(u32, u32),
    Canton(u32, u32, u32),
    Union(u32, u32),
    Eu,
}

fn flag_style(code: &str) -> FlagStyle {
    match code {
        "AUD" => FlagStyle::Union(0x012169, 0xFFFFFF),
        "BRL" => FlagStyle::Disc(0x009B3A, 0xFEDF00),
        "CAD" => FlagStyle::V3(0xD80621, 0xFFFFFF, 0xD80621),
        "CHF" => FlagStyle::Swiss,
        "CNY" => FlagStyle::Canton(0xDE2910, 0xFFDE00, 0xDE2910),
        "CZK" => FlagStyle::H3Dot(0xFFFFFF, 0xD7141A, 0xD7141A, 0x11457E),
        "DKK" => FlagStyle::Cross(0xC60C30, 0xFFFFFF, None),
        "EUR" => FlagStyle::Eu,
        "GBP" => FlagStyle::CenteredCross(0x012169, 0xFFFFFF, 0xC8102E),
        "HKD" => FlagStyle::Disc(0xDE2910, 0xFFFFFF),
        "HUF" => FlagStyle::H3(0xCE2939, 0xFFFFFF, 0x477050),
        "IDR" => FlagStyle::H2(0xFF0000, 0xFFFFFF),
        "ILS" => FlagStyle::H3Dot(0x0038B8, 0xFFFFFF, 0x0038B8, 0x0038B8),
        "INR" => FlagStyle::H3Dot(0xFF9933, 0xFFFFFF, 0x138808, 0x000080),
        "ISK" => FlagStyle::Cross(0x02529C, 0xFFFFFF, Some(0xDC1E35)),
        "JPY" => FlagStyle::Disc(0xFFFFFF, 0xBC002D),
        "KRW" => FlagStyle::Disc(0xFFFFFF, 0x0047A0),
        "MXN" => FlagStyle::V3(0x006847, 0xFFFFFF, 0xCE1126),
        "MYR" => FlagStyle::Canton(0x010066, 0xCC0001, 0xFFFFFF),
        "NOK" => FlagStyle::Cross(0xBA0C2F, 0xFFFFFF, Some(0x00205B)),
        "NZD" => FlagStyle::Union(0x00247D, 0xCC142B),
        "PHP" => FlagStyle::H3Dot(0x0038A8, 0xFCD116, 0xCE1126, 0xFFFFFF),
        "PLN" => FlagStyle::H2(0xFFFFFF, 0xDC143C),
        "RON" => FlagStyle::V3(0x002B7F, 0xFCD116, 0xCE1126),
        "SEK" => FlagStyle::Cross(0x006AA7, 0xFECC00, None),
        "SGD" => FlagStyle::H2(0xEF3340, 0xFFFFFF),
        "THB" => FlagStyle::H3Dot(0xA51931, 0xF4F5F8, 0xA51931, 0x2D2A4A),
        "TRY" => FlagStyle::Disc(0xE30A17, 0xFFFFFF),
        "USD" => FlagStyle::Canton(0x3C3B6E, 0xB22234, 0xFFFFFF),
        "ZAR" => FlagStyle::H3Dot(0xE03C31, 0x007749, 0x001489, 0xFFB81C),
        _ => FlagStyle::Eu,
    }
}

/// Crisp vector geometric currency flag rendered with zero external assets or emojis.
fn currency_flag(code: &str, border: Rgba) -> Div {
    let base = div()
        .w(px(24.))
        .h(px(17.))
        .flex_shrink_0()
        .rounded(px(4.))
        .overflow_hidden()
        .border_1()
        .border_color(border)
        .relative();
    match flag_style(code) {
        FlagStyle::H2(top, bot) => base
            .flex()
            .flex_col()
            .child(div().flex_1().w_full().bg(rgb(top)))
            .child(div().flex_1().w_full().bg(rgb(bot))),
        FlagStyle::H3(top, mid, bot) => base
            .flex()
            .flex_col()
            .child(div().flex_1().w_full().bg(rgb(top)))
            .child(div().flex_1().w_full().bg(rgb(mid)))
            .child(div().flex_1().w_full().bg(rgb(bot))),
        FlagStyle::H3Dot(top, mid, bot, dot) => base
            .flex()
            .flex_col()
            .child(div().flex_1().w_full().bg(rgb(top)))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .bg(rgb(mid))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().size(px(5.)).rounded(m3::RADIUS_FULL).bg(rgb(dot))),
            )
            .child(div().flex_1().w_full().bg(rgb(bot))),
        FlagStyle::V3(left, mid, right) => base
            .flex()
            .flex_row()
            .child(div().flex_1().h_full().bg(rgb(left)))
            .child(div().flex_1().h_full().bg(rgb(mid)))
            .child(div().flex_1().h_full().bg(rgb(right))),
        FlagStyle::Cross(bg, cross, inner) => base
            .bg(rgb(bg))
            .child(
                div()
                    .absolute()
                    .left(px(6.))
                    .top_0()
                    .bottom_0()
                    .w(px(4.))
                    .bg(rgb(cross)),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(6.))
                    .h(px(4.))
                    .bg(rgb(cross)),
            )
            .when_some(inner, |d, c| {
                d.child(
                    div()
                        .absolute()
                        .left(px(7.))
                        .top_0()
                        .bottom_0()
                        .w(px(2.))
                        .bg(rgb(c)),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(7.))
                        .h(px(2.))
                        .bg(rgb(c)),
                )
            }),
        FlagStyle::CenteredCross(bg, outer, inner) => base
            .bg(rgb(bg))
            .child(
                div()
                    .absolute()
                    .left(px(9.))
                    .top_0()
                    .bottom_0()
                    .w(px(5.))
                    .bg(rgb(outer)),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(5.5))
                    .h(px(5.))
                    .bg(rgb(outer)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(10.))
                    .top_0()
                    .bottom_0()
                    .w(px(3.))
                    .bg(rgb(inner)),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(6.5))
                    .h(px(3.))
                    .bg(rgb(inner)),
            ),
        FlagStyle::Swiss => base
            .bg(rgb(0xD52B1E))
            .flex()
            .items_center()
            .justify_center()
            .child(div().w(px(9.)).h(px(3.)).bg(rgb(0xFFFFFF)))
            .child(div().absolute().w(px(3.)).h(px(9.)).bg(rgb(0xFFFFFF))),
        FlagStyle::Disc(bg, dot) => base
            .bg(rgb(bg))
            .flex()
            .items_center()
            .justify_center()
            .child(div().size(px(8.)).rounded(m3::RADIUS_FULL).bg(rgb(dot))),
        FlagStyle::Canton(canton, a, b) => base
            .flex()
            .flex_col()
            .child(div().flex_1().w_full().bg(rgb(a)))
            .child(div().flex_1().w_full().bg(rgb(b)))
            .child(div().flex_1().w_full().bg(rgb(a)))
            .child(div().flex_1().w_full().bg(rgb(b)))
            .child(div().flex_1().w_full().bg(rgb(a)))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(11.))
                    .h(px(9.))
                    .bg(rgb(canton))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().size(px(3.5)).rounded(m3::RADIUS_FULL).bg(rgb(b))),
            ),
        FlagStyle::Union(bg, accent) => base
            .bg(rgb(bg))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(11.))
                    .h(px(9.))
                    .bg(rgb(0x012169))
                    .child(
                        div()
                            .absolute()
                            .left(px(4.5))
                            .top_0()
                            .bottom_0()
                            .w(px(2.))
                            .bg(rgb(0xC8102E)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(px(3.5))
                            .h(px(2.))
                            .bg(rgb(0xC8102E)),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .right(px(4.))
                    .bottom(px(4.))
                    .size(px(4.))
                    .rounded(m3::RADIUS_FULL)
                    .bg(rgb(accent)),
            ),
        FlagStyle::Eu => base
            .bg(rgb(0x003399))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .size(px(9.))
                    .rounded(m3::RADIUS_FULL)
                    .border_1()
                    .border_color(rgb(0xFFCC00)),
            ),
    }
}

fn currency_name(code: &str) -> &'static str {
    match code {
        "AUD" => "Australian Dollar",
        "BRL" => "Brazilian Real",
        "CAD" => "Canadian Dollar",
        "CHF" => "Swiss Franc",
        "CNY" => "Chinese Yuan",
        "CZK" => "Czech Koruna",
        "DKK" => "Danish Krone",
        "EUR" => "Euro",
        "GBP" => "British Pound",
        "HKD" => "Hong Kong Dollar",
        "HUF" => "Hungarian Forint",
        "IDR" => "Indonesian Rupiah",
        "ILS" => "Israeli New Shekel",
        "INR" => "Indian Rupee",
        "ISK" => "Icelandic Króna",
        "JPY" => "Japanese Yen",
        "KRW" => "South Korean Won",
        "MXN" => "Mexican Peso",
        "MYR" => "Malaysian Ringgit",
        "NOK" => "Norwegian Krone",
        "NZD" => "New Zealand Dollar",
        "PHP" => "Philippine Peso",
        "PLN" => "Polish Złoty",
        "RON" => "Romanian Leu",
        "SEK" => "Swedish Krona",
        "SGD" => "Singapore Dollar",
        "THB" => "Thai Baht",
        "TRY" => "Turkish Lira",
        "USD" => "US Dollar",
        "ZAR" => "South African Rand",
        _ => "",
    }
}

fn currency_label(code: &str) -> String {
    let name = currency_name(code);
    if name.is_empty() {
        code.to_owned()
    } else {
        format!("{code}  ·  {name}")
    }
}

impl Calc {
    pub fn currency_converter(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(convert_input) = &self.convert else {
            return div().into_any_element();
        };
        let p = self.palette;
        let amount = convert_input.read(cx).value();
        let parsed = self.notebook.evaluate(&amount).map_err(|e| e.message);
        let converted = parsed
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|(_, value)| {
                self.notes
                    .rates
                    .convert(value.number, &self.currency[0], &self.currency[1])
            });
        let total_codes = self.notes.rates.codes().count();
        let selector = |index: usize, cx: &mut Context<Self>| {
            let menu = index + 3;
            let open = self.unit_menu == Some(menu);
            let current = &self.currency[index];
            let symbol = currency_symbol(current);
            let chevron = if open { "▴" } else { "▾" };
            let trigger = self
                .control(
                    ("currency-select", index),
                    row()
                        .w_full()
                        .justify_between()
                        .gap_2()
                        .child(
                            row()
                                .flex_1()
                                .min_w_0()
                                .gap_2()
                                .child(currency_flag(current, p.line))
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .px(px(7.))
                                        .py(px(1.))
                                        .rounded(m3::RADIUS_FULL)
                                        .bg(if open { p.accent } else { p.hero })
                                        .text_color(if open { p.accent_text } else { p.hero_text })
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .child(symbol),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .child(currency_label(current)),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_color(if open { p.selected_text } else { p.muted })
                                .child(chevron),
                        ),
                    open,
                    cx,
                    move |app, _, _| {
                        app.unit_menu = if app.unit_menu == Some(menu) {
                            None
                        } else {
                            Some(menu)
                        };
                    },
                )
                .w_full()
                .min_w_0()
                .overflow_hidden();
            let menu_codes: Vec<String> = if open {
                self.notes.rates.codes().map(str::to_owned).collect()
            } else {
                Vec::new()
            };
            column().gap_2().child(trigger).when(open, |column| {
                column.child(
                    super::theme::contain_scroll(
                        div()
                            .id(("currency-dropdown", index))
                            .max_h(px(230.))
                            .overflow_y_scroll()
                            .rounded(m3::RADIUS_EXTRA_LARGE)
                            .border_1()
                            .border_color(p.line)
                            .bg(p.panel)
                            .p_2()
                            .child(super::theme::column().gap_1().children(
                                menu_codes.into_iter().enumerate().map(|(i, code)| {
                                    let selected = self.currency[index] == code;
                                    let name = currency_name(&code);
                                    let sym = currency_symbol(&code);
                                    let pick = code.clone();
                                    m3::tile_corners(
                                        self.control(
                                            ("currency-code", i),
                                            row()
                                                .w_full()
                                                .min_w_0()
                                                .justify_between()
                                                .gap_2()
                                                .child(
                                                    row()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .gap_2()
                                                        .child(currency_flag(&code, p.line))
                                                        .child(
                                                            div()
                                                                .min_w(rems(2.5))
                                                                .flex_shrink_0()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .child(code),
                                                        )
                                                        .child(
                                                            div()
                                                                .px(px(6.))
                                                                .py(px(1.))
                                                                .rounded(m3::RADIUS_FULL)
                                                                .bg(if selected {
                                                                    p.accent
                                                                } else {
                                                                    p.key
                                                                })
                                                                .text_color(if selected {
                                                                    p.accent_text
                                                                } else {
                                                                    p.muted
                                                                })
                                                                .text_xs()
                                                                .flex_shrink_0()
                                                                .child(sym),
                                                        )
                                                        .when(!name.is_empty(), |r| {
                                                            r.child(
                                                                div()
                                                                    .flex_1()
                                                                    .min_w_0()
                                                                    .overflow_hidden()
                                                                    .text_sm()
                                                                    .text_color(if selected {
                                                                        p.selected_text
                                                                    } else {
                                                                        p.muted
                                                                    })
                                                                    .child(name),
                                                            )
                                                        }),
                                                )
                                                .when(selected, |r| {
                                                    r.child(icon("check", p.selected_text))
                                                }),
                                            selected,
                                            cx,
                                            move |app, _, _| {
                                                app.currency[index].clone_from(&pick);
                                                app.unit_menu = None;
                                            },
                                        )
                                        .w_full()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .px_3()
                                        .py_2(),
                                        m3::list_corners(i, total_codes),
                                        selected,
                                    )
                                }),
                            )),
                    )
                    .w_full()
                    .min_w_0(),
                )
            })
        };
        let swap_divider = row()
            .w_full()
            .gap_3()
            .child(div().flex_1().h(px(1.)).bg(p.line))
            .child(
                self.accent_button(
                    "swap-currencies",
                    row()
                        .gap_2()
                        .child(icon("swap", p.accent_text))
                        .child(self.tr("Swap")),
                    cx,
                    |app, _, _| {
                        app.currency.swap(0, 1);
                        app.unit_menu = None;
                    },
                )
                .px_4(),
            )
            .child(div().flex_1().h(px(1.)).bg(p.line));
        let converter_card = p
            .card()
            .p_5()
            .gap_3()
            .child(
                row()
                    .justify_between()
                    .gap_2()
                    .child(p.label(self.tr("From")))
                    .child(
                        div()
                            .flex_shrink_0()
                            .px_2()
                            .py(px(2.))
                            .rounded(m3::RADIUS_FULL)
                            .bg(p.key)
                            .text_xs()
                            .text_color(p.muted)
                            .child(format!(
                                "{}  ·  {}",
                                currency_symbol(&self.currency[0]),
                                self.currency[0]
                            )),
                    ),
            )
            .child(self.entry(convert_input))
            .child(selector(0, cx))
            .child(swap_divider)
            .child(p.label(self.tr("To")))
            .child(selector(1, cx))
            .child(match converted {
                Ok(value) => {
                    let target_code = &self.currency[1];
                    let sym = currency_symbol(target_code);
                    let rendered = format!("{sym} {}", conversion_text(&self.notebook, value));
                    let len = rendered.chars().count();
                    let font = if self.narrow_layout && len > 12 {
                        1.25
                    } else if len > 18 {
                        1.5
                    } else if len > 11 {
                        1.85
                    } else {
                        2.15
                    };
                    column()
                        .w_full()
                        .rounded(m3::RADIUS_EXTRA_LARGE)
                        .bg(p.hero)
                        .p_4()
                        .gap_2()
                        .when(p.high_contrast, |d| d.border_1().border_color(p.line))
                        .child(
                            row()
                                .gap_2()
                                .justify_between()
                                .child(
                                    row()
                                        .flex_1()
                                        .min_w_0()
                                        .gap_2()
                                        .child(currency_flag(target_code, p.line))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(p.hero_text)
                                                .child(currency_label(target_code)),
                                        ),
                                )
                                .child(self.copy_decimal("copy-currency", value, cx)),
                        )
                        .child(
                            div()
                                .w_full()
                                .min_w_0()
                                .overflow_hidden()
                                .line_height(rems(font * 1.15))
                                .text_size(rems(font))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.hero_text)
                                .child(rendered),
                        )
                        .into_any_element()
                }
                Err(error) => div()
                    .text_color(p.danger)
                    .child(self.tr(error))
                    .into_any_element(),
            });
        let comparison_card =
            parsed.ok().map(|(_, value)| {
                p.card()
                    .p_4()
                    .gap_2()
                    .child(p.label(self.tr("All currencies")))
                    .child(
                        column().gap(px(3.)).children(
                            self.notes
                                .rates
                                .codes()
                                .enumerate()
                                .filter_map(|(i, code)| {
                                    let rate = self
                                        .notes
                                        .rates
                                        .convert(value.number, &self.currency[0], code)
                                        .ok()?;
                                    let selected = self.currency[1] == code;
                                    let pick = code.to_owned();
                                    let sym = currency_symbol(code);
                                    let amount_text =
                                        format!("{sym} {}", conversion_text(&self.notebook, rate));
                                    let content = if self.narrow_layout || self.wide_layout {
                                        column()
                                            .w_full()
                                            .min_w_0()
                                            .items_start()
                                            .gap_1()
                                            .child(
                                                row()
                                                    .w_full()
                                                    .min_w_0()
                                                    .gap_2()
                                                    .child(currency_flag(code, p.line))
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .overflow_hidden()
                                                            .text_sm()
                                                            .child(currency_label(code)),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .w_full()
                                                    .min_w_0()
                                                    .overflow_hidden()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(if selected {
                                                        p.selected_text
                                                    } else {
                                                        p.accent
                                                    })
                                                    .child(amount_text),
                                            )
                                            .into_any_element()
                                    } else {
                                        row()
                                            .w_full()
                                            .min_w_0()
                                            .justify_between()
                                            .gap_3()
                                            .child(
                                                row()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .gap_2()
                                                    .child(currency_flag(code, p.line))
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .overflow_hidden()
                                                            .whitespace_nowrap()
                                                            .child(currency_label(code)),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex_shrink_0()
                                                    .max_w(relative(0.55))
                                                    .overflow_hidden()
                                                    .whitespace_nowrap()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(if selected {
                                                        p.selected_text
                                                    } else {
                                                        p.accent
                                                    })
                                                    .child(amount_text),
                                            )
                                            .into_any_element()
                                    };
                                    Some(m3::tile_corners(
                                        self.control(
                                            ("currency-row", i),
                                            content,
                                            selected,
                                            cx,
                                            move |app, _, cx| {
                                                app.currency[1].clone_from(&pick);
                                                app.unit_menu = None;
                                                let _ = cx;
                                            },
                                        )
                                        .w_full()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .px_3()
                                        .py_2(),
                                        m3::list_corners(i, total_codes),
                                        selected,
                                    ))
                                }),
                        ),
                    )
            });
        let rate_badge = div()
            .flex_shrink_0()
            .whitespace_nowrap()
            .px_3()
            .py(px(5.))
            .rounded(m3::RADIUS_FULL)
            .bg(p.panel)
            .text_xs()
            .text_color(p.muted)
            .when(p.high_contrast, |d| d.border_1().border_color(p.line))
            .child(if self.notes.refresh.is_some() {
                format!(
                    "Frankfurter · {} · {}",
                    self.notes.rates.date(),
                    self.tr("Updating…")
                )
            } else {
                format!("Frankfurter · {}", self.notes.rates.date())
            });
        let body: AnyElement = if self.wide_layout {
            row()
                .items_start()
                .gap_4()
                .child(converter_card.flex_1().min_w_0())
                .when_some(comparison_card, |r, list| r.child(list.flex_1().min_w_0()))
                .into_any_element()
        } else {
            column()
                .gap_4()
                .child(converter_card)
                .when_some(comparison_card, Div::child)
                .into_any_element()
        };
        let header: AnyElement = if self.narrow_layout {
            column()
                .gap_2()
                .child(self.page_header("currency", "Currency"))
                .child(rate_badge.self_start())
                .into_any_element()
        } else {
            row()
                .flex_wrap()
                .justify_between()
                .gap_2()
                .child(self.page_header("currency", "Currency"))
                .child(rate_badge)
                .into_any_element()
        };
        column()
            .gap_4()
            .child(header)
            .child(body)
            .into_any_element()
    }
}
