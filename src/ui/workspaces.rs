use super::{
    app::Calc,
    theme::{column, row},
};
use calculator_rs::{model::Notebook, units};
use gpui::prelude::*;
use gpui::{
    AnyElement, ClipboardItem, Context, Div, ElementId, FontWeight, Stateful, div, px, relative,
    rems,
};
use rust_decimal::Decimal;

pub(super) fn mono_font() -> &'static str {
    if cfg!(windows) {
        "Consolas"
    } else if cfg!(target_os = "macos") {
        "Menlo"
    } else {
        "monospace"
    }
}

/// A converted amount as the converter shows it: 15 significant digits for
/// fractions while **Copy** keeps every stored digit.
pub(super) fn conversion_text(notebook: &Notebook, value: Decimal) -> String {
    notebook.show_value(&value.normalize().to_string(), true)
}

impl Calc {
    pub fn converter(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(convert_input) = &self.convert else {
            return div().into_any_element();
        };
        let p = self.palette;
        let [category, from, to] = self.converter;
        let units = units::CATEGORIES[category].units;
        let input = convert_input.read(cx).value();
        let result = self
            .notebook
            .evaluate(&input)
            .map(|(_, value)| value.number)
            .map_err(|error| error.message);
        let converted = result
            .clone()
            .and_then(|value| units::convert(value, category, from, to));
        column()
            .gap_4()
            .child(self.title("Convert units"))
            .child(
                row()
                    .gap_2()
                    .flex_wrap()
                    .children(units::CATEGORIES.iter().enumerate().map(|(i, category)| {
                        self.button(
                            ("category", i),
                            self.tr(category.name),
                            self.converter[0] == i,
                            cx,
                            move |app, _, cx| {
                                app.converter = [i, 0, 1];
                                app.notebook.converter = Some(app.converter);
                                app.unit_menu = None;
                                app.schedule_save(cx);
                            },
                        )
                    })),
            )
            .child(
                p.card()
                    .p_5()
                    .gap_4()
                    .child(p.label(self.tr("From")))
                    .child(self.entry(convert_input))
                    .child(self.unit_button(1, units[from], cx))
                    .when(self.unit_menu == Some(1), |c| {
                        c.child(self.unit_choices(1, units, cx))
                    })
                    .child(
                        row()
                            .w_full()
                            .gap_3()
                            .child(div().flex_1().h(px(1.)).bg(p.line))
                            .child(
                                self.control(
                                    "swap",
                                    row()
                                        .gap_2()
                                        .child(super::theme::icon("swap", p.selected_text))
                                        .child(self.tr("Swap")),
                                    true,
                                    cx,
                                    |app, _, cx| {
                                        app.converter.swap(1, 2);
                                        app.notebook.converter = Some(app.converter);
                                        app.unit_menu = None;
                                        app.schedule_save(cx);
                                    },
                                )
                                .rounded(super::m3::RADIUS_FULL)
                                .px_4(),
                            )
                            .child(div().flex_1().h(px(1.)).bg(p.line)),
                    )
                    .child(p.label(self.tr("To")))
                    .child(self.unit_button(2, units[to], cx))
                    .when(self.unit_menu == Some(2), |c| {
                        c.child(self.unit_choices(2, units, cx))
                    })
                    .child(match converted {
                        Ok(value) => {
                            let rendered = format!(
                                "{} {}",
                                conversion_text(&self.notebook, value),
                                units[to].symbol
                            );
                            let len = rendered.chars().count();
                            let font = if self.narrow_layout && len > 12 {
                                1.25
                            } else if len > 18 {
                                1.55
                            } else if len > 11 {
                                1.9
                            } else {
                                2.3
                            };
                            row()
                                .gap_3()
                                .flex_wrap()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(120.))
                                        .overflow_hidden()
                                        .line_height(rems(font * 1.15))
                                        .text_color(p.accent)
                                        .text_size(rems(font))
                                        .child(rendered),
                                )
                                .child(self.copy_decimal("copy-conversion", value, cx))
                        }
                        Err(error) => row().text_color(p.danger).child(self.tr(error)),
                    }),
            )
            .when_some(result.ok(), |c, value| {
                let len = units.len();
                c.child(
                    p.card()
                        .p_4()
                        .gap_2()
                        .child(p.label(self.tr("Every unit")))
                        .child(
                            column()
                                .gap_1()
                                .children(units.iter().enumerate().filter_map(|(i, unit)| {
                                    let converted =
                                        units::convert(value, category, from, i).ok()?;
                                    let selected = i == to;
                                    let val_text = format!(
                                        "{} {}",
                                        conversion_text(&self.notebook, converted),
                                        unit.symbol
                                    );
                                    let content = if self.narrow_layout {
                                        column()
                                            .w_full()
                                            .min_w_0()
                                            .items_start()
                                            .gap_1()
                                            .child(div().text_sm().child(self.tr(unit.name)))
                                            .child(
                                                div()
                                                    .w_full()
                                                    .min_w_0()
                                                    .overflow_hidden()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(if selected {
                                                        p.selected_text
                                                    } else {
                                                        p.accent
                                                    })
                                                    .child(val_text),
                                            )
                                            .into_any_element()
                                    } else {
                                        row()
                                            .w_full()
                                            .min_w_0()
                                            .justify_between()
                                            .gap_3()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .overflow_hidden()
                                                    .whitespace_nowrap()
                                                    .child(self.tr(unit.name)),
                                            )
                                            .child(
                                                div()
                                                    .flex_shrink_0()
                                                    .max_w(relative(0.58))
                                                    .overflow_hidden()
                                                    .whitespace_nowrap()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(if selected {
                                                        p.selected_text
                                                    } else {
                                                        p.accent
                                                    })
                                                    .child(val_text),
                                            )
                                            .into_any_element()
                                    };
                                    Some(super::m3::tile_corners(
                                        self.control(
                                            ("conversion-row", i),
                                            content,
                                            selected,
                                            cx,
                                            move |app, _, cx| {
                                                app.converter[2] = i;
                                                app.notebook.converter = Some(app.converter);
                                                app.unit_menu = None;
                                                app.schedule_save(cx);
                                            },
                                        )
                                        .w_full()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .px_3()
                                        .py_2(),
                                        super::m3::list_corners(i, len),
                                        selected,
                                    ))
                                })),
                        ),
                )
            })
            .into_any_element()
    }

    fn unit_button(&self, side: usize, unit: units::Unit, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = self.palette;
        let open = self.unit_menu == Some(side);
        self.control(
            ("unit", side),
            row()
                .w_full()
                .justify_between()
                .gap_2()
                .child(div().flex_1().min_w_0().child(format!(
                    "{}  ·  {}",
                    self.tr(unit.name),
                    unit.symbol
                )))
                .child(
                    div()
                        .text_color(if open { p.selected_text } else { p.muted })
                        .child(if open { "▴" } else { "▾" }),
                ),
            open,
            cx,
            move |app, _, _| {
                app.unit_menu = if app.unit_menu == Some(side) {
                    None
                } else {
                    Some(side)
                };
            },
        )
        .w_full()
    }

    fn unit_choices(
        &self,
        side: usize,
        units: &[units::Unit],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.palette;
        let len = units.len();
        super::theme::contain_scroll(
            div()
                .id(("unit-dropdown", side))
                .max_h(px(230.))
                .overflow_y_scroll()
                .rounded(super::m3::RADIUS_EXTRA_LARGE)
                .border_1()
                .border_color(p.line)
                .bg(p.panel)
                .p_2()
                .child(
                    column()
                        .gap_1()
                        .children(units.iter().enumerate().map(|(i, unit)| {
                            let selected = self.converter[side] == i;
                            super::m3::tile_corners(
                                self.control(
                                    ("choose-unit", i),
                                    row()
                                        .w_full()
                                        .justify_between()
                                        .gap_2()
                                        .child(
                                            row()
                                                .flex_1()
                                                .min_w_0()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .overflow_hidden()
                                                        .child(self.tr(unit.name)),
                                                )
                                                .child(
                                                    div()
                                                        .flex_shrink_0()
                                                        .text_sm()
                                                        .text_color(if selected {
                                                            p.selected_text
                                                        } else {
                                                            p.muted
                                                        })
                                                        .child(unit.symbol),
                                                ),
                                        )
                                        .when(selected, |r| {
                                            r.child(super::theme::icon("check", p.selected_text))
                                        }),
                                    selected,
                                    cx,
                                    move |app, _, cx| {
                                        app.converter[side] = i;
                                        app.notebook.converter = Some(app.converter);
                                        app.unit_menu = None;
                                        app.schedule_save(cx);
                                    },
                                )
                                .w_full()
                                .px_3()
                                .py_2(),
                                super::m3::list_corners(i, len),
                                selected,
                            )
                        })),
                ),
        )
        .w_full()
        .min_w_0()
        .into_any_element()
    }

    pub fn copy_decimal(
        &self,
        id: impl Into<ElementId>,
        value: Decimal,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let text = self.notebook.copy_text(&value.normalize().to_string());
        self.button(id, self.tr("Copy"), false, cx, move |app, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            app.notice = Some(app.tr("Result copied"));
        })
        .flex_shrink_0()
    }
}

#[cfg(test)]
mod tests {
    use super::conversion_text;
    use calculator_rs::{model::Notebook, units};
    use rust_decimal::Decimal;
    use std::str::FromStr;

    fn convert(amount: &str, category: usize, from: usize, to: usize) -> Decimal {
        units::convert(Decimal::from_str(amount).unwrap(), category, from, to)
            .unwrap_or_else(|error| panic!("{amount} {category} {from} {to}: {error}"))
    }

    #[test]
    fn a_converted_fraction_shows_the_digits_a_result_shows() {
        let notebook = Notebook::default();
        // 1 km in miles: the guide and the changelog both give this example with
        // 15 significant digits, because only those are trustworthy.
        let kilometres_in_miles = convert("1", 0, 1, 4);
        assert_eq!(
            conversion_text(&notebook, kilometres_in_miles),
            "0.621371192237334",
            "a converted fraction shows 15 significant digits"
        );
        // Showing fewer digits loses nothing: Copy still carries every one,
        // including the last place the screen rounds away.
        let full = kilometres_in_miles.normalize().to_string();
        let copied = notebook.copy_text(&full);
        assert_eq!(copied, full, "Copy result keeps every stored digit");
        assert!(
            full.len() > "0.621371192237334".len(),
            "the stored value really has more digits than the shown one: {full}"
        );
        // Conversions that end are shown as they are: never padded, never cut
        // (the default style groups the whole part with a no-break space).
        assert_eq!(
            conversion_text(&notebook, convert("1", 0, 4, 0)),
            "1\u{A0}609.344",
            "1 mile in metres"
        );
        assert_eq!(
            conversion_text(&notebook, convert("3", 6, 3, 0)),
            "10\u{A0}800",
            "3 hours in seconds"
        );
        assert_eq!(
            conversion_text(&notebook, convert("1", 7, 2, 5)),
            "0.95367431640625",
            "1 MB in MiB"
        );
    }

    #[test]
    fn the_shown_value_follows_the_decimal_mark_and_grouping() {
        let mut notebook = Notebook::default();
        notebook.numbers.mark = calculator_rs::numfmt::DecimalMark::Comma;
        assert_eq!(
            conversion_text(&notebook, convert("1234567", 0, 0, 1)),
            "1\u{A0}234,567",
            "1234567 m in km"
        );
        assert_eq!(
            conversion_text(&notebook, convert("1", 0, 1, 4)),
            "0,621371192237334",
            "the mark applies to the shown digits"
        );
    }
}
