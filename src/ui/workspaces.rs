use super::{
    app::Calc,
    theme::{Palette, column, row},
};
use calculator_rs::{
    engine::{Angle, Expression},
    model::Notebook,
    plot,
    programmer::{self, Op},
    units,
};
use gpui::prelude::*;
use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, Div, ElementId, FontWeight, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, PathBuilder, Pixels, Point, Result,
    ScrollWheelEvent, Stateful, TextRun, Window, canvas, div, fill, point, px, rems, size,
};
use rust_decimal::{Decimal, prelude::ToPrimitive};

/// A converted amount as the converter shows it: like a calculator result, a
/// fraction keeps only the 15 significant digits it can vouch for, while
/// **Copy** still hands over every stored digit (docs/USER_GUIDE.md “Values
/// show 15 significant digits”). A conversion that ends keeps every digit it
/// has, since those digits are all there is.
fn conversion_text(notebook: &Notebook, value: Decimal) -> String {
    notebook.show_value(&value.normalize().to_string(), true)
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

type GraphCrossing = (usize, Option<usize>, f64, f64);

#[derive(Clone)]
pub(super) struct GraphCache {
    key: ([String; 3], plot::Viewport, bool, u64),
    compiled: [Result<Option<Expression>, calculator_rs::engine::CalcError>; 3],
    curves: std::rc::Rc<[plot::Segments; 3]>,
    crossings: std::rc::Rc<[GraphCrossing]>,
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
            let chevron = if open { "▴" } else { "▾" };
            let trigger = self
                .control(
                    ("currency-select", index),
                    row()
                        .w_full()
                        .justify_between()
                        .gap_2()
                        .child(div().flex_1().min_w_0().child(currency_label(current)))
                        .child(
                            div()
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
                .w_full();
            let menu_codes: Vec<String> = if open {
                self.notes.rates.codes().map(str::to_owned).collect()
            } else {
                Vec::new()
            };
            column().gap_2().child(trigger).when(open, |column| {
                column.child(
                    div()
                        .id(("currency-dropdown", index))
                        .max_h(px(230.))
                        .overflow_y_scroll()
                        .rounded(super::m3::RADIUS_EXTRA_LARGE)
                        .border_1()
                        .border_color(p.line)
                        .bg(p.panel)
                        .p_2()
                        .child(super::theme::column().gap_1().children(
                            menu_codes.into_iter().enumerate().map(|(i, code)| {
                                let selected = self.currency[index] == code;
                                let name = currency_name(&code);
                                let pick = code.clone();
                                super::m3::tile_corners(
                                    self.control(
                                        ("currency-code", i),
                                        row()
                                            .w_full()
                                            .justify_between()
                                            .gap_2()
                                            .child(
                                                row()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .gap_2()
                                                    .child(div().flex_shrink_0().child(code))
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
                                                r.child(super::theme::icon(
                                                    "check",
                                                    p.selected_text,
                                                ))
                                            }),
                                        selected,
                                        cx,
                                        move |app, _, _| {
                                            app.currency[index].clone_from(&pick);
                                            app.unit_menu = None;
                                        },
                                    )
                                    .w_full()
                                    .px_3()
                                    .py_2(),
                                    super::m3::list_corners(i, total_codes),
                                    selected,
                                )
                            }),
                        )),
                )
            })
        };
        let swap_divider = row()
            .w_full()
            .gap_3()
            .child(div().flex_1().h(px(1.)).bg(p.line))
            .child(
                self.control(
                    "swap-currencies",
                    row()
                        .gap_2()
                        .child(super::theme::icon("swap", p.selected_text))
                        .child(self.tr("Swap")),
                    true,
                    cx,
                    |app, _, _| app.currency.swap(0, 1),
                )
                .rounded(super::m3::RADIUS_FULL)
                .px_4(),
            )
            .child(div().flex_1().h(px(1.)).bg(p.line));
        column()
            .gap_4()
            .child(self.title("Currency"))
            .child(
                p.card()
                    .p_5()
                    .gap_3()
                    .child(p.label(self.s("From")))
                    .child(self.entry(convert_input))
                    .child(selector(0, cx))
                    .child(swap_divider)
                    .child(p.label(self.tr("To")))
                    .child(selector(1, cx))
                    .child(match converted {
                        Ok(value) => {
                            let rendered = format!(
                                "{} {}",
                                conversion_text(&self.notebook, value),
                                self.currency[1]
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
                                        .text_size(rems(font))
                                        .text_color(p.accent)
                                        .child(rendered),
                                )
                                .child(self.copy_decimal("copy-currency", value, cx))
                                .into_any_element()
                        }
                        Err(error) => div()
                            .text_color(p.danger)
                            .child(self.tr(error))
                            .into_any_element(),
                    })
                    .child(p.label(if self.notes.refresh.is_some() {
                        format!(
                            "Frankfurter · {} · {}",
                            self.notes.rates.date(),
                            self.tr("Updating…")
                        )
                    } else {
                        format!("Frankfurter · {}", self.notes.rates.date())
                    })),
            )
            .when_some(parsed.ok(), |c, (_, value)| {
                c.child(
                    p.card()
                        .p_4()
                        .gap_2()
                        .child(p.label(self.s("All currencies")))
                        .child(
                            column().gap_1().children(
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
                                        let amount_text = format!(
                                            "{} {}",
                                            conversion_text(&self.notebook, rate),
                                            code
                                        );
                                        let content = if self.narrow_layout {
                                            column()
                                                .w_full()
                                                .min_w_0()
                                                .items_start()
                                                .gap_1()
                                                .child(div().text_sm().child(currency_label(code)))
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
                                                        .child(amount_text),
                                                )
                                                .into_any_element()
                                        } else {
                                            row()
                                                .w_full()
                                                .min_w_0()
                                                .justify_between()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w(px(120.))
                                                        .child(currency_label(code)),
                                                )
                                                .child(
                                                    div()
                                                        .flex_shrink()
                                                        .min_w_0()
                                                        .overflow_hidden()
                                                        .text_color(if selected {
                                                            p.selected_text
                                                        } else {
                                                            p.accent
                                                        })
                                                        .child(amount_text),
                                                )
                                                .into_any_element()
                                        };
                                        Some(super::m3::tile_corners(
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
                                            super::m3::list_corners(i, total_codes),
                                            selected,
                                        ))
                                    }),
                            ),
                        ),
                )
            })
            .into_any_element()
    }

    pub fn date_calculation(&self, cx: &mut Context<Self>) -> AnyElement {
        use calculator_rs::dates;
        let Some(date_inputs) = &self.date_inputs else {
            return div().into_any_element();
        };
        let p = self.palette;
        let values = date_inputs
            .each_ref()
            .map(|input| input.read(cx).value().to_string());
        let start = dates::parse(&values[0]);
        let end = dates::parse(&values[1]);
        let difference = start
            .zip(end)
            .map(|(a, b)| {
                let (first, last) = if a <= b { (a, b) } else { (b, a) };
                let months = dates::whole_months(first, last);
                let remainder = last - dates::add_months(first, months).unwrap_or(first);
                format!(
                    "{} {} · {} {} · {} {}",
                    months / 12,
                    self.tr("Years"),
                    months % 12,
                    self.tr("Months"),
                    remainder,
                    self.tr("Days")
                )
            })
            .unwrap_or_else(|| self.tr("Enter a valid date"));
        let shifted = (|| {
            let start = start?;
            let years = values[2].trim().parse::<i64>().ok()?;
            let months = values[3].trim().parse::<i64>().ok()?;
            let days = values[4].trim().parse::<i64>().ok()?;
            let total_months = years.checked_mul(12)?.checked_add(months)?;
            let date = dates::add_months(start, total_months)?.checked_add(days)?;
            dates::in_range(date).then(|| {
                format!(
                    "{} · {}",
                    dates::format(date, false),
                    self.tr(dates::weekday_name(date))
                )
            })
        })()
        .unwrap_or_else(|| self.tr("Enter a valid date and offsets"));
        let diff_copy = start.zip(end).map(|_| difference.clone());
        let shift_copy = start.and_then(|s| {
            let years = values[2].trim().parse::<i64>().ok()?;
            let months = values[3].trim().parse::<i64>().ok()?;
            let days = values[4].trim().parse::<i64>().ok()?;
            let total_months = years.checked_mul(12)?.checked_add(months)?;
            let date = dates::add_months(s, total_months)?.checked_add(days)?;
            dates::in_range(date).then(|| dates::format(date, false))
        });
        column()
            .gap_4()
            .child(self.title("Date calculation"))
            .child(
                p.card()
                    .p_5()
                    .gap_3()
                    .child(
                        row()
                            .flex_wrap()
                            .justify_between()
                            .gap_2()
                            .child(p.label(self.tr("From date")))
                            .child(
                                self.button("date-today-0", self.tr("Today"), false, cx, {
                                    let input = date_inputs[0].clone();
                                    move |_, w, cx| {
                                        Self::set(
                                            &input,
                                            dates::format(dates::today(), false),
                                            w,
                                            cx,
                                        );
                                    }
                                })
                                .py_1(),
                            ),
                    )
                    .child(self.entry(&date_inputs[0]))
                    .when_some(start, |c, d| {
                        c.child(p.label(self.tr(dates::weekday_name(d))))
                    })
                    .child(
                        row()
                            .flex_wrap()
                            .justify_between()
                            .gap_2()
                            .child(p.label(self.tr("To date")))
                            .child(
                                self.button("date-today-1", self.tr("Today"), false, cx, {
                                    let input = date_inputs[1].clone();
                                    move |_, w, cx| {
                                        Self::set(
                                            &input,
                                            dates::format(dates::today(), false),
                                            w,
                                            cx,
                                        );
                                    }
                                })
                                .py_1(),
                            ),
                    )
                    .child(self.entry(&date_inputs[1]))
                    .when_some(end, |c, d| {
                        c.child(p.label(self.tr(dates::weekday_name(d))))
                    })
                    .child(p.label(self.tr("Difference")))
                    .child(
                        row()
                            .gap_2()
                            .flex_wrap()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(140.))
                                    .text_xl()
                                    .text_color(p.accent)
                                    .child(difference),
                            )
                            .when_some(diff_copy, |r, text| {
                                r.child(self.button(
                                    "copy-date-diff",
                                    self.tr("Copy"),
                                    false,
                                    cx,
                                    move |app, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            text.clone(),
                                        ));
                                        app.notice = Some(app.tr("Result copied"));
                                    },
                                ))
                            }),
                    )
                    .when_some(start.zip(end), |c, (a, b)| {
                        c.child(p.label(format!("{} {}", (b - a).abs(), self.tr("Days"))))
                    }),
            )
            .child(
                p.card()
                    .p_5()
                    .gap_3()
                    .child(p.label(self.tr("Add or subtract from the first date")))
                    .child(
                        row().gap_2().flex_wrap().children(
                            ["Years", "Months", "Days"].into_iter().enumerate().map(
                                |(i, label)| {
                                    column()
                                        .flex_1()
                                        .min_w(px(86.))
                                        .gap_1()
                                        .child(p.label(self.tr(label)))
                                        .child(self.entry(&date_inputs[i + 2]))
                                },
                            ),
                        ),
                    )
                    .child(
                        row()
                            .gap_2()
                            .flex_wrap()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(140.))
                                    .text_xl()
                                    .text_color(p.accent)
                                    .child(shifted),
                            )
                            .when_some(shift_copy, |r, text| {
                                r.child(self.button(
                                    "copy-date-shift",
                                    self.tr("Copy"),
                                    false,
                                    cx,
                                    move |app, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            text.clone(),
                                        ));
                                        app.notice = Some(app.tr("Result copied"));
                                    },
                                ))
                            }),
                    ),
            )
            .into_any_element()
    }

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
                    .child(p.label(self.s("From")))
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
                                            .gap_2()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w(px(120.))
                                                    .child(self.tr(unit.name)),
                                            )
                                            .child(
                                                div()
                                                    .flex_shrink()
                                                    .min_w_0()
                                                    .overflow_hidden()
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
            )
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
    }

    pub fn programmer(&self, cx: &mut Context<Self>) -> AnyElement {
        let (Some(integer_input), Some(operand_input)) = (&self.integer, &self.operand) else {
            return div().into_any_element();
        };
        let p = self.palette;
        let word = self.word;
        let value = word.parse(&integer_input.read(cx).value(), self.radix);
        let pattern = value.as_ref().copied().unwrap_or_default();
        let ascii_preview = value.as_ref().ok().and_then(|&bits| {
            let byte = (bits & 0xFF) as u8;
            byte.is_ascii_graphic()
                .then(|| format!("ASCII  '{}'  ·  0x{byte:02X}", byte as char))
        });
        let ops = [
            (Op::And, "AND"),
            (Op::Or, "OR"),
            (Op::Xor, "XOR"),
            (Op::Nand, "NAND"),
            (Op::Nor, "NOR"),
            (Op::Xnor, "XNOR"),
            (Op::Not, "NOT"),
            (Op::Shl, "<<"),
            (Op::Shr, ">>"),
            (Op::Rol, "RoL"),
            (Op::Ror, "RoR"),
            (Op::Add, "+"),
            (Op::Sub, "−"),
            (Op::Mul, "×"),
            (Op::Div, "÷"),
            (Op::Mod, "MOD"),
            (Op::Neg, "±"),
        ];
        column()
            .gap_4()
            .child(self.title("Programmer"))
            .child(
                row()
                    .gap_2()
                    .flex_wrap()
                    .child(row().gap_1().flex_wrap().children(
                        programmer::SIZES.iter().enumerate().map(|(i, &bits)| {
                            let selected = word.bits == bits;
                            super::m3::tile_corners(
                                self.button(
                                    ("bits", bits as usize),
                                    format!("{bits} bit"),
                                    selected,
                                    cx,
                                    move |app, window, cx| {
                                        app.set_word(bits, app.word.signed, window, cx)
                                    },
                                ),
                                super::m3::row_corners(i, programmer::SIZES.len()),
                                selected,
                            )
                        }),
                    ))
                    .child(div().flex_1())
                    .child(
                        row().gap_1().children(
                            [("Unsigned", false), ("Signed", true)]
                                .into_iter()
                                .enumerate()
                                .map(|(i, (label, signed))| {
                                    let selected = word.signed == signed;
                                    super::m3::tile_corners(
                                        self.button(
                                            label,
                                            self.tr(label),
                                            selected,
                                            cx,
                                            move |app, window, cx| {
                                                app.set_word(app.word.bits, signed, window, cx);
                                            },
                                        ),
                                        super::m3::row_corners(i, 2),
                                        selected,
                                    )
                                }),
                        ),
                    ),
            )
            .child(
                p.card()
                    .p_4()
                    .gap_3()
                    .child(self.entry(integer_input))
                    .when_some(value.as_ref().err(), |c, error| {
                        c.child(div().text_color(p.danger).child(self.tr(error)))
                    })
                    .children([(16, "HEX"), (10, "DEC"), (8, "OCT"), (2, "BIN")].map(
                        |(radix, name)| {
                            let text = value
                                .as_ref()
                                .map(|&bits| {
                                    if radix == 2 {
                                        word.grouped_binary(bits)
                                    } else {
                                        word.format(bits, radix)
                                    }
                                })
                                .unwrap_or_else(|_| "—".into());
                            let copy = text.clone();
                            let int_ref = integer_input.clone();
                            let op_ref = operand_input.clone();
                            row()
                                .flex_wrap()
                                .gap_2()
                                .child(
                                    self.button(
                                        name,
                                        name,
                                        self.radix == radix,
                                        cx,
                                        move |app, window, cx| {
                                            if let Ok(pattern) =
                                                app.word.parse(&int_ref.read(cx).value(), app.radix)
                                            {
                                                Self::set(
                                                    &int_ref,
                                                    app.word.format(pattern, radix),
                                                    window,
                                                    cx,
                                                );
                                            }
                                            if let Ok(pattern) =
                                                app.word.parse(&op_ref.read(cx).value(), app.radix)
                                            {
                                                Self::set(
                                                    &op_ref,
                                                    app.word.format(pattern, radix),
                                                    window,
                                                    cx,
                                                );
                                            }
                                            app.radix = radix;
                                        },
                                    )
                                    .min_w(rems(4.2)),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(120.))
                                        .overflow_hidden()
                                        .text_color(p.accent)
                                        .child(text),
                                )
                                .child(
                                    self.button(
                                        ("copy-base", radix as usize),
                                        self.tr("Copy"),
                                        false,
                                        cx,
                                        move |app, _, cx| {
                                            if copy != "—" {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    copy.clone(),
                                                ));
                                                app.notice = Some(app.tr("Result copied"));
                                            }
                                        },
                                    )
                                    .flex_shrink_0()
                                    .text_xs(),
                                )
                        },
                    ))
                    .when_some(ascii_preview, |c, ascii| c.child(p.label(ascii).text_xs())),
            )
            .child(
                p.card()
                    .p_4()
                    .gap_2()
                    .child(p.label(self.tr("Keypad")))
                    .child(
                        row().gap_1().flex_wrap().children(
                            [
                                '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C',
                                'D', 'E', 'F',
                            ]
                            .into_iter()
                            .map(|ch| {
                                let enabled = ch.is_digit(self.radix);
                                self.button(
                                    ("prog-digit", ch as usize),
                                    ch.to_string(),
                                    false,
                                    cx,
                                    {
                                        let int_ref = integer_input.clone();
                                        move |app, window, cx| {
                                            if !ch.is_digit(app.radix) {
                                                return;
                                            }
                                            let current = int_ref.read(cx).value().to_string();
                                            let next = if current == "0" {
                                                ch.to_string()
                                            } else {
                                                format!("{current}{ch}")
                                            };
                                            Self::set(&int_ref, next, window, cx);
                                        }
                                    },
                                )
                                .px_2()
                                .py_1()
                                .min_w(px(30.))
                                .text_xs()
                                .when(!enabled, |b| b.opacity(0.35))
                            }),
                        ),
                    ),
            )
            .child(
                p.card()
                    .p_4()
                    .gap_3()
                    .child(p.label(self.tr("Bits")))
                    .child(row().gap_2().flex_wrap().children(
                        (0..word.bits).rev().step_by(4).map(|start| {
                            row()
                                .gap_1()
                                .children((start.saturating_sub(3)..=start).rev().map(|bit| {
                                    let on = pattern & (1 << bit) != 0;
                                    self.button(
                                        ("toggle-bit", bit as usize),
                                        if on { "1" } else { "0" },
                                        on,
                                        cx,
                                        {
                                            let int_ref = integer_input.clone();
                                            move |app, window, cx| {
                                                if let Ok(bits) = app
                                                    .word
                                                    .parse(&int_ref.read(cx).value(), app.radix)
                                                {
                                                    Self::set(
                                                        &int_ref,
                                                        app.word
                                                            .format(bits ^ (1 << bit), app.radix),
                                                        window,
                                                        cx,
                                                    );
                                                }
                                            }
                                        },
                                    )
                                    .px_1()
                                    .py_1()
                                    .min_w(px(23.))
                                    .text_xs()
                                }))
                        }),
                    )),
            )
            .child(
                p.card()
                    .p_4()
                    .gap_3()
                    .child(p.label(self.tr("Bitwise operations")))
                    .child(row().gap_2().flex_wrap().children(ops.map(|(op, title)| {
                        self.button(title, title, op == self.op, cx, move |app, _, _| {
                            app.op = op
                        })
                    })))
                    .child(
                        row()
                            .flex_wrap()
                            .gap_3()
                            .when(!matches!(self.op, Op::Not | Op::Neg), |r| {
                                r.child(self.entry(operand_input).flex_1().min_w(px(120.)))
                            })
                            .child(self.button(
                                "apply-op",
                                self.tr("Apply"),
                                true,
                                cx,
                                |app, window, cx| app.apply_op(window, cx),
                            )),
                    ),
            )
            .into_any_element()
    }

    fn set_word(&mut self, bits: u32, signed: bool, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(integer_input), Some(operand_input)) =
            (self.integer.clone(), self.operand.clone())
        else {
            return;
        };
        let old = self.word.parse(&integer_input.read(cx).value(), self.radix);
        let operand = self.word.parse(&operand_input.read(cx).value(), self.radix);
        self.word = programmer::Word { bits, signed };
        self.notebook.programmer_bits = Some(bits);
        self.notebook.programmer_signed = signed;
        self.schedule_save(cx);
        if let Ok(pattern) = old {
            Self::set(
                &integer_input,
                self.word.format(pattern & self.word.mask(), self.radix),
                window,
                cx,
            );
        }
        if let Ok(pattern) = operand {
            Self::set(
                &operand_input,
                self.word.format(pattern & self.word.mask(), self.radix),
                window,
                cx,
            );
        }
    }

    pub fn apply_op(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(integer_input), Some(operand_input)) = (&self.integer, &self.operand) else {
            return;
        };
        let result = (|| {
            let a = self
                .word
                .parse(&integer_input.read(cx).value(), self.radix)?;
            let b = if matches!(self.op, Op::Not | Op::Neg) {
                0
            } else {
                self.word
                    .parse(&operand_input.read(cx).value(), self.radix)?
            };
            self.word.apply(self.op, a, b)
        })();
        match result {
            Ok(bits) => Self::set(
                integer_input,
                self.word.format(bits, self.radix),
                window,
                cx,
            ),
            Err(error) => self.notice = Some(error),
        }
    }

    pub fn graph(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(plot_inputs) = &self.plots else {
            return div().into_any_element();
        };
        let p = self.palette;
        let view = self.view;
        let plot_strings = plot_inputs
            .each_ref()
            .map(|input| input.read(cx).value().to_string());
        let mut context = self.notebook.context();
        context.angle = Angle::Radians;
        let variables = self.notebook.engine_variables();
        let sample = |expr: &Expression, x: f64| {
            let context = calculator_rs::engine::Context {
                x: Some(Decimal::try_from(x).ok()?),
                ..context
            };
            expr.eval(&context, &variables).ok()?.number.to_f64()
        };
        let cached_hit = self.graph_cache.borrow().as_ref().is_some_and(|c| {
            c.key.0 == plot_strings
                && c.key.1 == view
                && c.key.2 == self.show_roots
                && c.key.3 == self.vars_revision
        });
        let (compiled, curves, crossings) = if cached_hit {
            let guard = self.graph_cache.borrow();
            let c = guard.as_ref().expect("checked cached_hit");
            (
                c.compiled.clone(),
                std::rc::Rc::clone(&c.curves),
                std::rc::Rc::clone(&c.crossings),
            )
        } else {
            let compiled = plot_strings.each_ref().map(|value| {
                if value.trim().is_empty() {
                    Ok(None)
                } else {
                    Expression::parse(value).map(Some)
                }
            });
            let curves = std::rc::Rc::new(compiled.each_ref().map(|expr| {
                expr.as_ref()
                    .ok()
                    .and_then(Option::as_ref)
                    .map(|expr| plot::sample(|x| sample(expr, x), &view, 600))
                    .unwrap_or_default()
            }));
            let mut crossings = Vec::new();
            if self.show_roots {
                for (i, expr) in compiled.iter().enumerate() {
                    let Ok(Some(expr)) = expr else { continue };
                    for x in plot::roots(|x| sample(expr, x), view.x_range(), 400) {
                        crossings.push((i, None, x, 0.));
                    }
                    for (j, other) in compiled.iter().enumerate().skip(i + 1) {
                        let Ok(Some(other)) = other else { continue };
                        for x in plot::roots(
                            |x| Some(sample(expr, x)? - sample(other, x)?),
                            view.x_range(),
                            400,
                        ) {
                            if let Some(y) = sample(expr, x) {
                                crossings.push((i, Some(j), x, y));
                            }
                        }
                    }
                }
            }
            let crossings: std::rc::Rc<[GraphCrossing]> = crossings.into();
            *self.graph_cache.borrow_mut() = Some(GraphCache {
                key: (plot_strings, view, self.show_roots, self.vars_revision),
                compiled: compiled.clone(),
                curves: std::rc::Rc::clone(&curves),
                crossings: std::rc::Rc::clone(&crossings),
            });
            (compiled, curves, crossings)
        };
        let points = std::rc::Rc::clone(&crossings);
        let hover_trace = self.graph_hover.map(|(hx, _)| {
            let values: Vec<String> = compiled
                .iter()
                .enumerate()
                .filter_map(|(i, expr)| {
                    let Ok(Some(expr)) = expr else {
                        return None;
                    };
                    let y = sample(expr, hx)?;
                    Some(format!("{}(x) = {}", ["f", "g", "h"][i], plot::readout(y)))
                })
                .collect();
            if values.is_empty() {
                format!("x = {}", plot::readout(hx))
            } else {
                format!("x = {} · {}", plot::readout(hx), values.join(" · "))
            }
        });
        let graph_bounds = std::rc::Rc::clone(&self.graph_bounds);
        let chart = canvas(
            move |bounds, _, _| {
                graph_bounds.set(Some(bounds));
            },
            move |bounds, (), window, cx| {
                paint_graph(bounds, view, p, &curves, &points, window, cx);
            },
        )
        .size_full();
        let narrow = self.narrow_layout;
        column()
            .gap_4()
            .child(
                row()
                    .gap_2()
                    .flex_wrap()
                    .child(self.title("Plot a graph"))
                    .child(div().flex_1())
                    .child(
                        row()
                            .gap_1()
                            .child(super::m3::tile_corners(
                                self.button("zoom-out", "−", false, cx, |app, _, _| {
                                    app.zoom_graph(1.25)
                                }),
                                super::m3::row_corners(0, 3),
                                false,
                            ))
                            .child(super::m3::tile_corners(
                                self.button("zoom-in", "+", false, cx, |app, _, _| {
                                    app.zoom_graph(0.8)
                                }),
                                super::m3::row_corners(1, 3),
                                false,
                            ))
                            .child(super::m3::tile_corners(
                                self.button(
                                    "reset-graph",
                                    self.tr("Reset"),
                                    false,
                                    cx,
                                    |app, _, _| app.view = plot::Viewport::default(),
                                ),
                                super::m3::row_corners(2, 3),
                                false,
                            )),
                    ),
            )
            .children(plot_inputs.iter().enumerate().map(|(i, input)| {
                row()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        div()
                            .min_w(rems(2.6))
                            .text_color(p.curves[i])
                            .child(format!("{}(x)", ["f", "g", "h"][i])),
                    )
                    .child(self.entry(input).flex_1().min_w(px(120.)))
                    .when_some(compiled[i].as_ref().err(), |r, error| {
                        r.child(
                            div()
                                .text_color(p.danger)
                                .text_sm()
                                .child(self.tr(&error.message)),
                        )
                    })
            }))
            .child(
                p.card()
                    .h(px(if narrow { 250. } else { 370. }))
                    .overflow_hidden()
                    .id("plot")
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|app, event: &MouseDownEvent, window, cx| {
                            match plot::Viewport::reset_by_press(event.click_count) {
                                Some(view) => {
                                    app.view = view;
                                    app.graph_drag = None;
                                    cx.notify();
                                }
                                None => app.graph_drag = Some(event.position),
                            }
                            window.focus(&app.focus);
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|app, _, _, _| app.graph_drag = None),
                    )
                    .on_mouse_move(cx.listener(|app, event: &MouseMoveEvent, _, cx| {
                        if let Some(bounds) = app.graph_bounds.get() {
                            let (x0, x1) = app.view.x_range();
                            let (y0, y1) = app.view.y_range();
                            let fx =
                                f64::from((event.position.x - bounds.origin.x) / bounds.size.width);
                            let fy = f64::from(
                                (event.position.y - bounds.origin.y) / bounds.size.height,
                            );
                            if (0.0..=1.0).contains(&fx) && (0.0..=1.0).contains(&fy) {
                                app.graph_hover = Some((x0 + fx * (x1 - x0), y1 - fy * (y1 - y0)));
                                cx.notify();
                            }
                        }
                        if event.pressed_button != Some(MouseButton::Left) {
                            app.graph_drag = None;
                            return;
                        }
                        if let (Some(last), Some(bounds)) = (app.graph_drag, app.graph_bounds.get())
                        {
                            app.graph_drag = Some(event.position);
                            app.view.pan(
                                -f64::from((event.position.x - last.x) / bounds.size.width),
                                f64::from((event.position.y - last.y) / bounds.size.height),
                            );
                            cx.notify();
                        }
                    }))
                    .on_scroll_wheel(cx.listener(|app, event: &ScrollWheelEvent, _, cx| {
                        let Some(bounds) = app.graph_bounds.get() else {
                            return;
                        };
                        let delta = f32::from(event.delta.pixel_delta(px(22.)).y);
                        if delta == 0. {
                            return;
                        }
                        let x = f64::from((event.position.x - bounds.origin.x) / bounds.size.width)
                            - 0.5;
                        let y = 0.5
                            - f64::from((event.position.y - bounds.origin.y) / bounds.size.height);
                        let view = &mut app.view;
                        view.zoom_at(
                            (f64::from(-delta) * 0.009).exp(),
                            view.center_x + x * 2. * view.span,
                            view.center_y + y * 2. * view.span,
                        );
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .child(chart),
            )
            .child(
                row()
                    .flex_wrap()
                    .gap_3()
                    .child(self.button(
                        "roots",
                        self.tr("Roots & intersections"),
                        self.show_roots,
                        cx,
                        |app, _, _| app.show_roots = !app.show_roots,
                    ))
                    .child(p.label(format!(
                        "x  {} … {}",
                        plot::readout(view.x_range().0),
                        plot::readout(view.x_range().1)
                    )))
                    .when_some(hover_trace, |r, trace| {
                        r.child(div().text_sm().text_color(p.accent).child(trace))
                    }),
            )
            .when(self.show_roots && crossings.is_empty(), |c| {
                c.child(p.label(self.tr("No roots or intersections in view")))
            })
            .when(self.show_roots, |c| {
                c.child(row().gap_2().flex_wrap().children(crossings.iter().map(
                    |&(i, other, x, y)| {
                        let name = ["f", "g", "h"];
                        let title = other.map_or_else(
                            || format!("{} = 0", name[i]),
                            |j| format!("{} = {}", name[i], name[j]),
                        );
                        div()
                            .bg(p.key)
                            .rounded(px(16.))
                            .when(p.high_contrast, |d| d.border_1().border_color(p.line))
                            .px_3()
                            .py_2()
                            .text_sm()
                            .text_color(p.text)
                            .child(format!(
                                "{title}  ({}, {})",
                                plot::readout(x),
                                plot::readout(y)
                            ))
                    },
                )))
            })
            .into_any_element()
    }

    pub fn zoom_graph(&mut self, factor: f64) {
        self.view
            .zoom_at(factor, self.view.center_x, self.view.center_y);
    }
}

type Crossing = (usize, Option<usize>, f64, f64);

fn paint_graph(
    bounds: Bounds<Pixels>,
    view: plot::Viewport,
    p: Palette,
    curves: &[plot::Segments; 3],
    points: &[Crossing],
    window: &mut Window,
    cx: &mut App,
) {
    let (x0, x1) = view.x_range();
    let (y0, y1) = view.y_range();
    let screen = |x: f64, y: f64| {
        point(
            bounds.origin.x + bounds.size.width * ((x - x0) / (x1 - x0)) as f32,
            bounds.origin.y + bounds.size.height * ((y1 - y) / (y1 - y0)) as f32,
        )
    };
    let mut line = |a, b, width, color| {
        let mut path = PathBuilder::stroke(px(width));
        path.move_to(a);
        path.line_to(b);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    };
    let x_target = (f32::from(bounds.size.width) / 76.).round().clamp(4., 12.) as usize;
    let y_target = (f32::from(bounds.size.height) / 48.).round().clamp(4., 10.) as usize;
    let x_step = plot::tick_step(x1 - x0, x_target);
    let y_step = plot::tick_step(y1 - y0, y_target);
    let xs = plot::ticks(x0, x1, x_step);
    let ys = plot::ticks(y0, y1, y_step);
    for &x in &xs {
        line(
            screen(x, y0),
            screen(x, y1),
            1.,
            if x.abs() < 1e-12 { p.muted } else { p.line },
        );
    }
    for &y in &ys {
        line(
            screen(x0, y),
            screen(x1, y),
            1.,
            if y.abs() < 1e-12 { p.muted } else { p.line },
        );
    }
    for (i, segments) in curves.iter().enumerate() {
        let mut path = PathBuilder::stroke(px(2.2));
        for segment in segments {
            for pair in segment.windows(2) {
                if let Some((a, b)) = plot::clip(pair[0], pair[1], (x0, x1), (y0, y1)) {
                    path.move_to(screen(a.0, a.1));
                    path.line_to(screen(b.0, b.1));
                }
            }
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, p.curves[i]);
        }
    }
    for &(i, _, x, y) in points {
        if !(y0..=y1).contains(&y) {
            continue;
        }
        let at = screen(x, y);
        window.paint_quad(fill(
            Bounds::new(at - point(px(3.), px(3.)), size(px(6.), px(6.))),
            p.curves[i],
        ));
    }
    let mut label = |text: String, at: Point<Pixels>| {
        let run = TextRun {
            len: text.len(),
            font: window.text_style().font(),
            color: p.muted.into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = window
            .text_system()
            .shape_line(text.into(), px(11.), &[run], None);
        let _ = line.paint(at, px(14.), window, cx);
    };
    let mut last_x_end = f32::NEG_INFINITY;
    for &x in &xs {
        let at = screen(x, y0);
        let text = plot::tick_label(x, x_step);
        let est_w = (text.len() as f32) * 6.5 + 8.;
        let lx = f32::from(at.x) + 3.;
        if at.x > bounds.origin.x + px(38.)
            && at.x + px(est_w) < bounds.origin.x + bounds.size.width - px(6.)
            && lx >= last_x_end
        {
            label(text, at + point(px(3.), px(-16.)));
            last_x_end = lx + est_w;
        }
    }
    let mut last_y_bottom = f32::NEG_INFINITY;
    for &y in ys.iter().rev() {
        let at = screen(x0, y);
        let ly = f32::from(at.y) - 16.;
        if at.y > bounds.origin.y + px(14.)
            && at.y < bounds.origin.y + bounds.size.height - px(22.)
            && ly >= last_y_bottom
        {
            label(plot::tick_label(y, y_step), at + point(px(5.), px(-16.)));
            last_y_bottom = ly + 16.;
        }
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
