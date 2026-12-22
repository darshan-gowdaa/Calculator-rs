use super::{
    app::Calc,
    m3,
    theme::{AlignStart, column, icon, icon_badge, row},
};
use gpui::prelude::*;
use gpui::{AnyElement, ClipboardItem, Context, FontWeight, SharedString, div, px};

impl Calc {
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
        let shift_result = start.and_then(|s| {
            let years = values[2].trim().parse::<i64>().ok()?;
            let months = values[3].trim().parse::<i64>().ok()?;
            let days = values[4].trim().parse::<i64>().ok()?;
            let total_months = years.checked_mul(12)?.checked_add(months)?;
            let date = dates::add_months(s, total_months)?.checked_add(days)?;
            dates::in_range(date).then_some(date)
        });
        let diff_copy = start.zip(end).map(|_| difference.clone());
        let shift_copy = shift_result.map(|d| dates::format(d, false));

        let diff_card = p
            .card()
            .p_5()
            .gap_3()
            .child(
                row()
                    .flex_wrap()
                    .justify_between()
                    .gap_2()
                    .child(
                        row()
                            .gap_2()
                            .child(icon_badge("dates", 32., 16., p.hero, p.hero_text))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.tr("Difference")),
                            ),
                    )
                    .child(
                        self.control(
                            "swap-dates",
                            row()
                                .gap_1()
                                .child(icon("swap", p.text).size(px(14.)))
                                .child(self.tr("Swap")),
                            false,
                            cx,
                            {
                                let a = date_inputs[0].clone();
                                let b = date_inputs[1].clone();
                                move |_, w, cx| {
                                    let va = a.read(cx).value().to_string();
                                    let vb = b.read(cx).value().to_string();
                                    Self::set(&a, vb, w, cx);
                                    Self::set(&b, va, w, cx);
                                }
                            },
                        )
                        .rounded(m3::RADIUS_FULL)
                        .text_xs()
                        .py_1(),
                    ),
            )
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
                                Self::set(&input, dates::format(dates::today(), false), w, cx);
                            }
                        })
                        .rounded(m3::RADIUS_FULL)
                        .text_xs()
                        .py_1(),
                    ),
            )
            .child(self.entry(&date_inputs[0]))
            .when_some(start, |c, d| {
                c.child(
                    div()
                        .self_start()
                        .px_2()
                        .py(px(2.))
                        .rounded(m3::RADIUS_FULL)
                        .bg(p.selected)
                        .text_xs()
                        .text_color(p.selected_text)
                        .child(self.tr(dates::weekday_name(d))),
                )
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
                                Self::set(&input, dates::format(dates::today(), false), w, cx);
                            }
                        })
                        .rounded(m3::RADIUS_FULL)
                        .text_xs()
                        .py_1(),
                    ),
            )
            .child(self.entry(&date_inputs[1]))
            .when_some(end, |c, d| {
                c.child(
                    div()
                        .self_start()
                        .px_2()
                        .py(px(2.))
                        .rounded(m3::RADIUS_FULL)
                        .bg(p.selected)
                        .text_xs()
                        .text_color(p.selected_text)
                        .child(self.tr(dates::weekday_name(d))),
                )
            })
            .child(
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
                            .flex_wrap()
                            .justify_between()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(140.))
                                    .text_xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.hero_text)
                                    .child(difference),
                            )
                            .when_some(diff_copy, |r, text| {
                                r.child(
                                    self.button(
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
                                    )
                                    .rounded(m3::RADIUS_FULL)
                                    .text_xs(),
                                )
                            }),
                    )
                    .when_some(start.zip(end), |c, (a, b)| {
                        c.child(div().text_xs().text_color(p.hero_text).child(format!(
                            "{} {}",
                            (b - a).abs(),
                            self.tr("Days")
                        )))
                    }),
            );

        let shift_card = p
            .card()
            .p_5()
            .gap_3()
            .child(
                row()
                    .gap_2()
                    .child(icon_badge("plus", 32., 16., p.tertiary, p.tertiary_text))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.tr("Add or subtract from the first date")),
                    ),
            )
            .child(
                row()
                    .gap_2()
                    .flex_wrap()
                    .children(
                        [("+7d", [0, 0, 7]), ("+30d", [0, 0, 30]), ("+1y", [1, 0, 0])]
                            .into_iter()
                            .map(|(label, [y, m, d])| {
                                let inputs = date_inputs.clone();
                                self.button(
                                    SharedString::from(format!("date-preset-{label}")),
                                    label,
                                    false,
                                    cx,
                                    move |_, w, cx| {
                                        Self::set(&inputs[2], y.to_string(), w, cx);
                                        Self::set(&inputs[3], m.to_string(), w, cx);
                                        Self::set(&inputs[4], d.to_string(), w, cx);
                                    },
                                )
                                .rounded(m3::RADIUS_FULL)
                                .text_xs()
                                .py_1()
                            }),
                    )
                    .child({
                        let inputs = date_inputs.clone();
                        self.button(
                            "date-preset-reset",
                            self.tr("Reset"),
                            false,
                            cx,
                            move |_, w, cx| {
                                for input in inputs.iter().skip(2) {
                                    Self::set(input, "0", w, cx);
                                }
                            },
                        )
                        .rounded(m3::RADIUS_FULL)
                        .text_xs()
                        .py_1()
                    }),
            )
            .child(
                row().gap_2().flex_wrap().children(
                    ["Years", "Months", "Days"]
                        .into_iter()
                        .enumerate()
                        .map(|(i, label)| {
                            column()
                                .flex_1()
                                .min_w(px(80.))
                                .gap_1()
                                .child(p.label(self.tr(label)))
                                .child(self.entry(&date_inputs[i + 2]))
                        }),
                ),
            )
            .child(
                column()
                    .w_full()
                    .rounded(m3::RADIUS_EXTRA_LARGE)
                    .bg(p.selected)
                    .p_4()
                    .gap_2()
                    .when(p.high_contrast, |d| d.border_1().border_color(p.line))
                    .child(
                        row()
                            .gap_2()
                            .flex_wrap()
                            .justify_between()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(140.))
                                    .text_xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.selected_text)
                                    .child(shift_result.map_or_else(
                                        || self.tr("Enter a valid date and offsets"),
                                        |d| dates::format(d, false),
                                    )),
                            )
                            .when_some(shift_copy, |r, text| {
                                r.child(
                                    self.button(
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
                                    )
                                    .rounded(m3::RADIUS_FULL)
                                    .text_xs(),
                                )
                            }),
                    )
                    .when_some(shift_result, |c, d| {
                        c.child(
                            div()
                                .text_xs()
                                .text_color(p.selected_text)
                                .child(self.tr(dates::weekday_name(d))),
                        )
                    }),
            );

        let body: AnyElement = if self.wide_layout {
            row()
                .items_start()
                .gap_4()
                .child(diff_card.flex_1().min_w_0())
                .child(shift_card.flex_1().min_w_0())
                .into_any_element()
        } else {
            column()
                .gap_4()
                .child(diff_card)
                .child(shift_card)
                .into_any_element()
        };

        column()
            .gap_4()
            .child(self.page_header("dates", "Date calculation"))
            .child(body)
            .into_any_element()
    }
}
