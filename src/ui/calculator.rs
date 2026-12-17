use super::{
    app::{Calc, Panel},
    theme::{column, icon, row},
};
use calculator_rs::{
    dates,
    engine::{self, Angle, Value},
    history, i18n, model,
};
use gpui::prelude::*;
use gpui::{
    Animation, AnimationExt, AnyElement, App, ClipboardItem, Context, Div, FontWeight, IntoElement,
    PromptButton, PromptLevel, Result, Rgba, SharedString, Window, div, px, rems, rgba, size, svg,
};
use gpui_component::input::Backspace;

/// The fraction line shown under the result: `"= 1/8"`, or `"= 5/3 = 1 2/3"`
/// when the fraction has a whole part (docs/USER_GUIDE.md, the Turkish guide
/// and CHANGELOG.md all state the mixed reading). The remainder is written
/// positive so `-5/2` reads `-2 1/2`.
fn fraction_text(value: Value) -> Option<String> {
    let (numerator, denominator) = engine::fraction(value, 1000)?;
    let whole = numerator / denominator;
    let rest = (numerator % denominator).abs();
    Some(if whole == 0 {
        format!("= {numerator}/{denominator}")
    } else {
        format!("= {numerator}/{denominator} = {whole} {rest}/{denominator}")
    })
}

#[derive(Clone)]
pub(super) struct PreviewCache {
    key: (String, Angle, u64),
    result: Result<Value, engine::CalcError>,
}

impl Calc {
    pub fn preview(&self, cx: &App) -> Result<Value, engine::CalcError> {
        let input = self.expression.read(cx).value();
        if self.committed.as_deref() == Some(input.as_ref()) || input.trim().is_empty() {
            let context = self.notebook.context();
            return Ok(Value {
                number: context.ans,
                approximate: context.ans_approximate,
            });
        }
        let angle = self.notebook.angle;
        if let Some(cached) = self.preview_cache.borrow().as_ref()
            && cached.key.0 == input.as_ref()
            && cached.key.1 == angle
            && cached.key.2 == self.vars_revision
        {
            return cached.result.clone();
        }
        let result = self.notebook.evaluate(&input).map(|(_, value)| value);
        *self.preview_cache.borrow_mut() = Some(PreviewCache {
            key: (input.to_string(), angle, self.vars_revision),
            result: result.clone(),
        });
        result
    }

    pub fn calculate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.history_cursor = None;
        self.history_draft = None;
        let input = self.expression.read(cx).value();
        if input.trim().is_empty() || self.committed.as_deref() == Some(input.as_ref()) {
            return;
        }
        if let Err(error) = self.notebook.calculate(&input) {
            self.notice = Some(error.message);
        } else {
            self.vars_revision = self.vars_revision.wrapping_add(1);
            let completed = model::complete_brackets(&input).into_owned();
            if completed != input.as_ref() {
                Self::set(&self.expression, completed.clone(), window, cx);
            }
            self.committed = Some(completed);
            self.save();
        }
        cx.notify();
    }

    pub fn focus_expression(&self, window: &mut Window, cx: &mut App) {
        self.expression
            .update(cx, |input, cx| input.focus(window, cx));
    }

    pub(super) fn flash_key(&mut self, action: &'static str, cx: &mut Context<Self>) {
        self.key_flash_seq = self.key_flash_seq.wrapping_add(1);
        let seq = self.key_flash_seq;
        self.key_flash = Some((action, seq));
        let duration_ms = if self.reduced_motion { 110 } else { 240 };
        self.key_flash_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(duration_ms))
                .await;
            let _ = this.update(cx, |app, cx| {
                if app.key_flash_seq == seq {
                    app.key_flash = None;
                    cx.notify();
                }
            });
        }));
    }

    pub fn insert(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let old = self.expression.read(cx).value();
        let continuation = ["+", "-", "*", "/", "^", "%", "!", "^2", "×", "÷", "−"].contains(&text);
        let start = self.committed.take().is_some()
            || (old.is_empty() && !self.notebook.answer.is_empty() && continuation);
        self.expression.update(cx, |input, cx| {
            if start {
                input.set_value(if continuation { "ans" } else { "" }, window, cx);
            }
            input.replace(text.to_owned(), window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    pub fn clear_expression(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.committed = None;
        self.history_cursor = None;
        self.history_draft = None;
        Self::set(&self.expression, "", window, cx);
        self.focus_expression(window, cx);
    }

    pub fn copy_result(&mut self, cx: &mut Context<Self>) {
        if let Ok(value) = self.preview(cx) {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.notebook.copy_text(&value.exact_text()),
            ));
            self.notice = Some(self.tr("Result copied"));
        }
    }

    pub(super) fn calc_action(
        &mut self,
        action: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            "equals" => {
                self.calculate(window, cx);
                self.focus_expression(window, cx);
            }
            "clear" => self.clear_expression(window, cx),
            "clear_entry" => {
                if self.committed.is_some() {
                    self.clear_expression(window, cx);
                } else {
                    let old = self.expression.read(cx).value().to_string();
                    let trimmed = old.trim_end();
                    let cut = trimmed
                        .char_indices()
                        .rfind(|&(_, c)| {
                            matches!(
                                c,
                                '+' | '-' | '*' | '/' | '^' | '(' | ',' | ';' | '×' | '÷' | '−'
                            )
                        })
                        .map(|(i, c)| i + c.len_utf8())
                        .unwrap_or(0);
                    let next = trimmed[..cut].to_owned();
                    Self::set(&self.expression, next, window, cx);
                    self.focus_expression(window, cx);
                }
            }
            "backspace" => {
                self.committed = None;
                self.focus_expression(window, cx);
                window.dispatch_action(Box::new(Backspace), cx);
            }
            "negate" => {
                let old = self.expression.read(cx).value().to_string();
                let next = if self.committed.is_some() {
                    self.committed = None;
                    Some("-(ans)".to_owned())
                } else if old.trim().is_empty() {
                    (!self.notebook.answer.is_empty()).then(|| "-(ans)".to_owned())
                } else {
                    Some(toggle_negate(&old))
                };
                if let Some(expr) = next {
                    Self::set(&self.expression, expr, window, cx);
                    self.focus_expression(window, cx);
                }
            }
            "reciprocal" => {
                let old = self.expression.read(cx).value();
                let expression = if self.committed.is_some() {
                    "ans"
                } else {
                    old.as_ref()
                };
                if !expression.is_empty() {
                    self.committed = None;
                    Self::set(&self.expression, format!("1/({expression})"), window, cx);
                    self.focus_expression(window, cx);
                }
            }
            "MC" => {
                self.notebook.memory.clear();
                self.notebook.memory_approximate = false;
                self.vars_revision = self.vars_revision.wrapping_add(1);
                self.schedule_save(cx);
                self.focus_expression(window, cx);
            }
            "MR" => self.insert("mem", window, cx),
            "MS" | "M+" | "M−" => {
                if let Ok(value) = self.preview(cx) {
                    if action == "MS" {
                        self.notebook.memory = value.exact_text();
                        self.notebook.memory_approximate = value.approximate;
                        self.vars_revision = self.vars_revision.wrapping_add(1);
                        self.schedule_save(cx);
                    } else if let Err(error) = self.notebook.memory_add(value, action == "M−") {
                        self.notice = Some(error);
                    } else {
                        self.vars_revision = self.vars_revision.wrapping_add(1);
                        self.schedule_save(cx);
                    }
                }
                self.focus_expression(window, cx);
            }
            _ => self.insert(action, window, cx),
        }
    }

    pub fn calculator(
        &self,
        history_inline: bool,
        compact: bool,
        narrow: bool,
        min_height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.palette;
        let zoom = self.notebook.zoom();
        let preview = self.preview(cx);
        let result = preview
            .as_ref()
            .map(|value| {
                format!(
                    "{}{}",
                    if value.approximate { "≈ " } else { "" },
                    self.notebook.show(&value.text())
                )
            })
            .unwrap_or_else(|_| "—".into());
        let digits = result.chars().count();
        let result_size: f32 = match digits {
            0..=11 => 3.35,
            12..=22 => 2.35,
            _ => 1.55,
        };
        let fraction = preview.as_ref().ok().copied().and_then(fraction_text);
        let error = preview.err().map(|error| self.tr(error.message));
        let decimal = if self.notebook.numbers.comma(self.notebook.language) {
            ","
        } else {
            "."
        };
        let keypad = [
            [
                ("AC", "clear"),
                ("(", "("),
                (")", ")"),
                ("⌫", "backspace"),
                ("÷", "/"),
            ],
            [("7", "7"), ("8", "8"), ("9", "9"), ("%", "%"), ("×", "*")],
            [("4", "4"), ("5", "5"), ("6", "6"), ("x²", "^2"), ("−", "-")],
            [
                ("1", "1"),
                ("2", "2"),
                ("3", "3"),
                ("√", "sqrt("),
                ("+", "+"),
            ],
            [
                ("±", "negate"),
                ("0", "0"),
                (decimal, decimal),
                ("ans", "ans"),
                ("=", "equals"),
            ],
        ];
        let scientific = [
            [
                ("sin", "sin("),
                ("cos", "cos("),
                ("tan", "tan("),
                ("ln", "ln("),
                ("log", "log("),
            ],
            [
                ("asin", "asin("),
                ("acos", "acos("),
                ("atan", "atan("),
                ("exp", "exp("),
                ("abs", "abs("),
            ],
            [
                ("π", "pi"),
                ("e", "e"),
                ("xʸ", "^"),
                ("x!", "!"),
                ("1/x", "reciprocal"),
            ],
        ];
        let scientific_alt = [
            [
                ("sinh", "sinh("),
                ("cosh", "cosh("),
                ("tanh", "tanh("),
                ("∛", "cbrt("),
                ("nCr", "ncr("),
            ],
            [
                ("asinh", "asinh("),
                ("acosh", "acosh("),
                ("atanh", "atanh("),
                ("10ˣ", "10^"),
                ("2ˣ", "2^"),
            ],
            [
                ("⌊x⌋", "floor("),
                ("⌈x⌉", "ceil("),
                ("round", "round("),
                ("mod", "mod("),
                ("nPr", "npr("),
            ],
        ];
        let key_rows = |rows: &[[(&'static str, &'static str); 5]],
                        prefix: &'static str,
                        cx: &mut Context<Self>| {
            let min_row_h = if prefix == "key" {
                if compact { 32. } else { 42. }
            } else if compact {
                30.
            } else {
                34.
            } * zoom.min(1.15);
            let sci_compact = prefix != "key" && narrow && zoom >= 1.2;
            rows.iter()
                .enumerate()
                .map(|(i, keys)| {
                    row()
                        .flex_1()
                        .min_h(px(min_row_h))
                        .gap(px(if compact { 4. } else { 6. }))
                        .children(keys.iter().enumerate().map(|(j, &(label, action))| {
                            let primary = action == "equals";
                            let number = label.as_bytes().first().is_some_and(u8::is_ascii_digit);
                            let (bg, border, fg, radius) = if primary {
                                (p.accent, p.accent, p.accent_text, px(18.))
                            } else if number {
                                (
                                    p.key,
                                    if p.high_contrast { p.line } else { p.key },
                                    p.text,
                                    px(14.),
                                )
                            } else {
                                (
                                    p.tertiary,
                                    if p.high_contrast { p.line } else { p.tertiary },
                                    p.tertiary_text,
                                    px(26.),
                                )
                            };
                            let flashed = self.key_flash.filter(|(a, _)| {
                                *a == action || (*a == "decimal" && action == decimal)
                            });
                            let pressed_radius = if primary || number { px(24.) } else { px(12.) };
                            let highlight = if primary {
                                p.hero_text
                            } else if p.high_contrast {
                                fg
                            } else {
                                p.accent
                            };
                            let reduced_motion = self.reduced_motion;
                            let button = self
                                .control_toned(
                                    (prefix, i * 5 + j),
                                    div().child(label),
                                    bg,
                                    border,
                                    fg,
                                    radius,
                                    cx,
                                    move |app, window, cx| app.calc_action(action, window, cx),
                                )
                                .debug_selector(|| action.to_owned())
                                .flex_1()
                                .min_w_0()
                                .h_full()
                                .min_h(px(min_row_h))
                                .when(compact, |b| b.py_1())
                                .px_0()
                                .text_size(rems(if prefix == "key" {
                                    1.35
                                } else if sci_compact {
                                    0.85
                                } else {
                                    1.
                                }))
                                .when(primary, |b| b.font_weight(FontWeight::BOLD));
                            if let Some((_, seq)) = flashed {
                                button
                                    .with_animation(
                                        (
                                            if prefix == "key" {
                                                "key-press"
                                            } else {
                                                "sci-press"
                                            },
                                            seq.wrapping_mul(64) + i * 5 + j,
                                        ),
                                        Animation::new(std::time::Duration::from_millis(
                                            if reduced_motion { 95 } else { 220 },
                                        )),
                                        move |el, t| {
                                            let k = if reduced_motion {
                                                1. - t
                                            } else {
                                                (1. - super::m3::FAST_EFFECTS.position(t)).max(0.)
                                            };
                                            let mix = |a: f32, b: f32| a + (b - a) * k;
                                            let flash_bg =
                                                super::m3::layer(bg, highlight, 0.36 * k);
                                            let flash_border = Rgba {
                                                r: mix(border.r, p.accent.r),
                                                g: mix(border.g, p.accent.g),
                                                b: mix(border.b, p.accent.b),
                                                a: mix(border.a, p.accent.a),
                                            };
                                            el.bg(flash_bg).border_color(flash_border).rounded(px(
                                                mix(f32::from(radius), f32::from(pressed_radius)),
                                            ))
                                        },
                                    )
                                    .into_any_element()
                            } else {
                                button.into_any_element()
                            }
                        }))
                })
                .collect::<Vec<_>>()
        };
        column()
            .w_full()
            .min_h(px(min_height))
            .gap(px(if compact { 6. } else { 12. }))
            .child(
                row()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        self.title("Calculator")
                            .flex_1()
                            .min_w(px(120.))
                            .when(narrow, |title| title.text_size(rems(1.5))),
                    )
                    .child(
                        row()
                            .flex_shrink_0()
                            .gap_2()
                            .child({
                                let size_tip = self.tr(if narrow { "Expand" } else { "Compact" });
                                self.control(
                                    "window-size",
                                    icon(if narrow { "expand" } else { "compact" }, p.text)
                                        .size(px(16.)),
                                    false,
                                    cx,
                                    move |app, window, cx| {
                                        window.resize(if narrow {
                                            size(px(1200.), px(810.))
                                        } else {
                                            size(px(440.), px(720.))
                                        });
                                        app.focus_expression(window, cx);
                                    },
                                )
                                .tooltip(move |window, cx| {
                                    gpui_component::tooltip::Tooltip::new(size_tip.clone())
                                        .build(window, cx)
                                })
                            })
                            .when(cfg!(windows), |r| {
                                let tip = self.tr("Always on top");
                                let pin_color = if self.always_on_top {
                                    p.selected_text
                                } else {
                                    p.text
                                };
                                let content: AnyElement = if narrow {
                                    icon("pin", pin_color).size(px(16.)).into_any_element()
                                } else {
                                    row()
                                        .gap_2()
                                        .child(icon("pin", pin_color).size(px(16.)))
                                        .child(tip.clone())
                                        .into_any_element()
                                };
                                r.child(
                                    self.control(
                                        "always-on-top",
                                        content,
                                        self.always_on_top,
                                        cx,
                                        |app, window, cx| {
                                            #[cfg(windows)]
                                            {
                                                use raw_window_handle::{
                                                    HasWindowHandle, RawWindowHandle,
                                                };
                                                use windows_sys::Win32::UI::WindowsAndMessaging::{
                                                    HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE,
                                                    SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
                                                };
                                                let next = !app.always_on_top;
                                                let ok = window
                                                    .window_handle()
                                                    .ok()
                                                    .and_then(|handle| match handle.as_raw() {
                                                        RawWindowHandle::Win32(handle) => Some(
                                                            // SAFETY: `handle` is the live Win32 HWND for this Window.
                                                            unsafe {
                                                                SetWindowPos(
                                                                    handle.hwnd.get() as _,
                                                                    if next {
                                                                        HWND_TOPMOST
                                                                    } else {
                                                                        HWND_NOTOPMOST
                                                                    },
                                                                    0,
                                                                    0,
                                                                    0,
                                                                    0,
                                                                    SWP_NOMOVE
                                                                        | SWP_NOSIZE
                                                                        | SWP_NOACTIVATE,
                                                                )
                                                            } != 0,
                                                        ),
                                                        _ => None,
                                                    })
                                                    .unwrap_or(false);
                                                if ok {
                                                    app.always_on_top = next;
                                                } else {
                                                    app.notice = Some(
                                                        std::io::Error::last_os_error().to_string(),
                                                    );
                                                }
                                            }
                                            app.focus_expression(window, cx);
                                        },
                                    )
                                    .tooltip(
                                        move |window, cx| {
                                            gpui_component::tooltip::Tooltip::new(tip.clone())
                                                .build(window, cx)
                                        },
                                    ),
                                )
                            })
                            .when(!history_inline, |r| {
                                let tooltip = self.tr("History");
                                let content: AnyElement = if narrow {
                                    icon("history", p.text).size(px(16.)).into_any_element()
                                } else {
                                    row()
                                        .gap_2()
                                        .child(icon("history", p.text).size(px(16.)))
                                        .child(tooltip.clone())
                                        .into_any_element()
                                };
                                r.child(
                                    self.control(
                                        "show-history",
                                        content,
                                        false,
                                        cx,
                                        |app, window, cx| {
                                            app.open_panel(Panel::History, window, cx)
                                        },
                                    )
                                    .tooltip(
                                        move |window, cx| {
                                            gpui_component::tooltip::Tooltip::new(tooltip.clone())
                                                .build(window, cx)
                                        },
                                    ),
                                )
                            }),
                    ),
            )
            .child(
                p.card()
                    .relative()
                    .overflow_hidden()
                    .bg(p.hero)
                    .p_5()
                    .gap_3()
                    .when(compact, |c| c.p_2().gap_1())
                    .child(
                        row()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                p.label(self.tr("Expression"))
                                    .flex_1()
                                    .min_w_0()
                                    .text_color(p.hero_text),
                            )
                            .child(row().flex_shrink_0().gap_2().children(
                                [(Angle::Degrees, "DEG"), (Angle::Radians, "RAD")].map(
                                    |(angle, label)| {
                                        self.button(
                                            label,
                                            label,
                                            self.notebook.angle == angle,
                                            cx,
                                            move |app, window, cx| {
                                                app.notebook.angle = angle;
                                                app.schedule_save(cx);
                                                app.focus_expression(window, cx);
                                            },
                                        )
                                        .text_xs()
                                        .py_1()
                                        .px_2()
                                    },
                                ),
                            )),
                    )
                    .child(self.field(&self.expression).text_size(rems(1.48)).w_full())
                    .child(
                        row()
                            .pt_2()
                            .gap_2()
                            .child(
                                column()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .child(p.label(self.tr("Result")).text_color(p.hero_text))
                                    .child(
                                        div()
                                            .min_w_0()
                                            .overflow_hidden()
                                            .text_size(rems(if compact {
                                                result_size.min(if narrow { 1.85 } else { 2.45 })
                                            } else {
                                                result_size
                                            }))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.hero_text)
                                            .child(result),
                                    )
                                    .when_some(fraction, |c, value| {
                                        c.child(p.label(value).min_w_0().text_color(p.hero_text))
                                    }),
                            )
                            .child({
                                let clear = rgba(0);
                                let copy_pill = self
                                    .control_toned(
                                        "copy-result",
                                        div().child(self.tr("Copy")),
                                        clear,
                                        if p.high_contrast { p.line } else { clear },
                                        p.hero_text,
                                        super::m3::RADIUS_FULL,
                                        cx,
                                        |app, window, cx| {
                                            app.copy_result(cx);
                                            app.focus_expression(window, cx);
                                        },
                                    )
                                    .size_full()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_xs()
                                    .px_0()
                                    .py_0();
                                div()
                                    .relative()
                                    .flex_shrink_0()
                                    .size(px(
                                        (if compact { 76. } else { 96. } * zoom.min(1.2)).min(104.)
                                    ))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .when(!p.high_contrast, |slot| {
                                        slot.child(
                                            svg()
                                                .path("burst")
                                                .absolute()
                                                .inset_0()
                                                .size_full()
                                                .text_color(p.hero_text)
                                                .opacity(0.18),
                                        )
                                    })
                                    .child(copy_pill)
                            }),
                    )
                    .when_some(error, |c, error| {
                        c.child(div().text_sm().text_color(p.danger).child(error))
                    }),
            )
            .child(
                row()
                    .gap_2()
                    .when(narrow, |r| r.gap_1())
                    .flex_wrap()
                    .justify_between()
                    .child(
                        row()
                            .gap_2()
                            .when(narrow, |r| r.gap_1())
                            .flex_wrap()
                            .children([("Standard", false), ("Scientific", true)].map(
                                |(label, mode)| {
                                    self.button(
                                        label,
                                        self.tr(label),
                                        self.notebook.scientific == mode,
                                        cx,
                                        move |app, window, cx| {
                                            app.notebook.scientific = mode;
                                            app.schedule_save(cx);
                                            app.focus_expression(window, cx);
                                        },
                                    )
                                    .when(narrow, |b| b.text_xs().px_2().py_1())
                                },
                            ))
                            .child({
                                let clear_btn = self
                                    .button("clear-entry", "CE", false, cx, |app, window, cx| {
                                        app.calc_action("clear_entry", window, cx)
                                    })
                                    .debug_selector(|| "clear_entry".into())
                                    .min_w(px(32.))
                                    .min_h(px(32.))
                                    .when(narrow, |b| b.text_xs().px_2().py_1());
                                if let Some((_, seq)) =
                                    self.key_flash.filter(|(a, _)| *a == "clear_entry")
                                {
                                    let reduced_motion = self.reduced_motion;
                                    let border = if p.high_contrast { p.line } else { p.key };
                                    clear_btn
                                        .with_animation(
                                            ("clear-entry-press", seq),
                                            Animation::new(std::time::Duration::from_millis(
                                                if reduced_motion { 95 } else { 220 },
                                            )),
                                            move |el, t| {
                                                let k = if reduced_motion {
                                                    1. - t
                                                } else {
                                                    (1. - super::m3::FAST_EFFECTS.position(t))
                                                        .max(0.)
                                                };
                                                let mix = |a: f32, b: f32| a + (b - a) * k;
                                                let flash_bg =
                                                    super::m3::layer(p.key, p.accent, 0.36 * k);
                                                let flash_border = Rgba {
                                                    r: mix(border.r, p.accent.r),
                                                    g: mix(border.g, p.accent.g),
                                                    b: mix(border.b, p.accent.b),
                                                    a: mix(border.a, p.accent.a),
                                                };
                                                el.bg(flash_bg)
                                                    .border_color(flash_border)
                                                    .rounded(px(mix(20., 12.)))
                                            },
                                        )
                                        .into_any_element()
                                } else {
                                    clear_btn.into_any_element()
                                }
                            })
                            .when(self.notebook.scientific, |r| {
                                r.child(
                                    self.button(
                                        "scientific-2nd",
                                        "2nd",
                                        self.scientific_second,
                                        cx,
                                        |app, window, cx| {
                                            app.scientific_second = !app.scientific_second;
                                            app.focus_expression(window, cx);
                                        },
                                    )
                                    .when(narrow, |b| b.text_xs().px_2().py_1()),
                                )
                            }),
                    )
                    .child(
                        row()
                            .gap_1()
                            .flex_wrap()
                            .children(["MC", "MR", "MS", "M+", "M−"].map(|label| {
                                self.button(label, label, false, cx, move |app, window, cx| {
                                    app.calc_action(label, window, cx)
                                })
                                .text_xs()
                                .when(narrow, |b| b.px_1().py_1())
                                .when(!narrow, |b| b.px_2())
                            })),
                    ),
            )
            .child(
                column()
                    .flex_1()
                    .w_full()
                    .min_h(px(if self.notebook.scientific {
                        if narrow && compact { 250. } else { 280. }
                    } else {
                        200.
                    }))
                    .gap(px(if compact { 4. } else { 6. }))
                    .when(self.notebook.scientific, |c| {
                        c.children(key_rows(
                            if self.scientific_second {
                                &scientific_alt
                            } else {
                                &scientific
                            },
                            "scientific",
                            cx,
                        ))
                    })
                    .children(key_rows(&keypad, "key", cx)),
            )
            .when(!self.notebook.memory.is_empty(), |c| {
                let mem_label = format!(
                    "M  {}",
                    self.notebook
                        .show_value(&self.notebook.memory, self.notebook.memory_approximate)
                );
                c.child(
                    row()
                        .w_full()
                        .gap_1()
                        .child(
                            self.button(
                                "memory-recall",
                                mem_label,
                                false,
                                cx,
                                |app, window, cx| {
                                    app.insert("mem", window, cx);
                                },
                            )
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .justify_start()
                            .text_xs()
                            .rounded(super::m3::RADIUS_FULL),
                        )
                        .child({
                            let tip = self.tr("Clear memory");
                            self.button("memory-clear", "×", false, cx, |app, window, cx| {
                                app.notebook.memory.clear();
                                app.notebook.memory_approximate = false;
                                app.vars_revision = app.vars_revision.wrapping_add(1);
                                app.schedule_save(cx);
                                app.notice = Some(app.tr("Memory cleared"));
                                app.focus_expression(window, cx);
                            })
                            .flex_shrink_0()
                            .text_xs()
                            .rounded(super::m3::RADIUS_FULL)
                            .tooltip(move |w, cx| {
                                gpui_component::tooltip::Tooltip::new(tip.clone()).build(w, cx)
                            })
                        }),
                )
            })
            .when(!self.notebook.variables.is_empty(), |c| {
                c.child(
                    row()
                        .gap_2()
                        .flex_wrap()
                        .children(self.notebook.variables.iter().map(|(name, value)| {
                            let insert = name.clone();
                            let remove = name.clone();
                            row()
                                .max_w_full()
                                .gap_1()
                                .child(
                                    self.button(
                                        SharedString::from(format!("var-{name}")),
                                        format!(
                                            "{name} = {}",
                                            self.notebook
                                                .show_value(&value.value, value.approximate)
                                        ),
                                        false,
                                        cx,
                                        move |app, window, cx| app.insert(&insert, window, cx),
                                    )
                                    .min_w_0()
                                    .overflow_hidden(),
                                )
                                .child({
                                    let tip = self.tr("Remove variable");
                                    self.button(
                                        SharedString::from(format!("remove-var-{name}")),
                                        "×",
                                        false,
                                        cx,
                                        move |app, window, cx| {
                                            app.notebook.variables.remove(&remove);
                                            app.vars_revision = app.vars_revision.wrapping_add(1);
                                            app.schedule_save(cx);
                                            app.focus_expression(window, cx);
                                        },
                                    )
                                    .flex_shrink_0()
                                    .tooltip(move |w, cx| {
                                        gpui_component::tooltip::Tooltip::new(tip.clone())
                                            .build(w, cx)
                                    })
                                })
                        })),
                )
            })
            .into_any_element()
    }

    pub fn history(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette;
        let query = i18n::fold(&self.search.read(cx).value());
        let offset = dates::local_offset_seconds();
        let today = dates::today();
        let mut previous = None;
        let mut entries = Vec::new();
        for (index, entry) in self.notebook.entries.iter().enumerate().rev() {
            let result = self.notebook.show(&entry.result);
            if !query.is_empty()
                && !i18n::fold(&format!("{} {} {result}", entry.expression, entry.result))
                    .contains(&query)
            {
                continue;
            }
            let day = dates::local_day(entry.timestamp, offset);
            if previous != Some(day) {
                entries.push(
                    p.label(super::history_display::day_heading(
                        day,
                        today,
                        self.notebook.language,
                    ))
                    .pt_2()
                    .into_any_element(),
                );
                previous = Some(day);
            }
            let expression = entry.expression.clone();
            let copy = self.notebook.copy_text(&entry.result);
            let angle = entry.angle;
            entries.push(
                p.card()
                    .p_2()
                    .gap_2()
                    .child(
                        self.button(
                            ("reuse", index),
                            expression.clone(),
                            false,
                            cx,
                            move |app, window, cx| {
                                app.open_page(super::app::Page::Calculator, window, cx);
                                app.committed = None;
                                app.notebook.angle = angle;
                                Self::set(&app.expression, expression.clone(), window, cx);
                            },
                        )
                        .w_full()
                        .justify_start()
                        .min_w_0()
                        .overflow_hidden()
                        .text_sm(),
                    )
                    .child(
                        row()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(110.))
                                    .overflow_hidden()
                                    .text_color(p.accent)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!(
                                        "{}{}",
                                        if entry.approximate { "≈ " } else { "" },
                                        result
                                    )),
                            )
                            .child(
                                row()
                                    .flex_shrink_0()
                                    .gap_1()
                                    .child(
                                        self.button(
                                            ("pin", index),
                                            self.tr(if entry.pinned { "Unpin" } else { "Pin" }),
                                            entry.pinned,
                                            cx,
                                            move |app, _, cx| {
                                                if let Some(entry) =
                                                    app.notebook.entries.get_mut(index)
                                                {
                                                    entry.pinned = !entry.pinned;
                                                    app.schedule_save(cx);
                                                }
                                            },
                                        )
                                        .text_xs()
                                        .px_1()
                                        .py_1(),
                                    )
                                    .child(
                                        self.button(
                                            ("copy-entry", index),
                                            self.tr("Copy"),
                                            false,
                                            cx,
                                            move |app, _, cx| {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    copy.clone(),
                                                ));
                                                app.notice = Some(app.tr("Result copied"));
                                            },
                                        )
                                        .text_xs()
                                        .px_1()
                                        .py_1(),
                                    )
                                    .child({
                                        let tip = self.tr("Delete entry");
                                        self.button(
                                            ("delete-entry", index),
                                            "×",
                                            false,
                                            cx,
                                            move |app, _, cx| {
                                                app.history_cursor = None;
                                                app.history_draft = None;
                                                app.notebook.delete_history(index);
                                                app.schedule_save(cx);
                                            },
                                        )
                                        .text_xs()
                                        .px_1()
                                        .py_1()
                                        .tooltip(
                                            move |w, cx| {
                                                gpui_component::tooltip::Tooltip::new(tip.clone())
                                                    .build(w, cx)
                                            },
                                        )
                                    }),
                            ),
                    )
                    .child(
                        p.label(super::history_display::time(entry.timestamp, offset))
                            .text_xs()
                            .text_color(p.muted),
                    )
                    .into_any_element(),
            );
        }
        column()
            .gap_3()
            .child(
                row()
                    .flex_wrap()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.tr("History")),
                    )
                    .when(self.panel == Panel::History, |r| {
                        r.child(self.button(
                            "close-history",
                            self.tr("Back"),
                            false,
                            cx,
                            |app, window, cx| app.open_panel(Panel::History, window, cx),
                        ))
                    }),
            )
            .child(self.entry(&self.search))
            .child(
                row()
                    .gap_2()
                    .flex_wrap()
                    .children(
                        [
                            ("Import", HistoryFile::Import),
                            ("Backup", HistoryFile::Backup),
                            ("Export CSV", HistoryFile::Csv),
                        ]
                        .map(|(label, action)| {
                            self.button(label, self.tr(label), false, cx, move |app, window, cx| {
                                app.history_file(action, window, cx)
                            })
                            .text_xs()
                            .px_2()
                        }),
                    )
                    .when(self.notebook.can_undo_history(), |r| {
                        r.child(
                            self.button(
                                "undo-history",
                                self.tr("Undo"),
                                false,
                                cx,
                                |app, _, cx| {
                                    app.history_cursor = None;
                                    app.history_draft = None;
                                    if let Err(error) = app.notebook.undo_history() {
                                        app.notice = Some(error);
                                    } else {
                                        app.schedule_save(cx);
                                    }
                                },
                            )
                            .text_xs()
                            .px_2(),
                        )
                    })
                    .when(
                        self.notebook.entries.iter().any(|entry| !entry.pinned),
                        |r| {
                            r.child(
                                self.button(
                                    "clear-history",
                                    self.tr("Clear"),
                                    false,
                                    cx,
                                    |app, window, cx| {
                                        let prompt = window.prompt(
                                            PromptLevel::Warning,
                                            &app.tr("Clear history?"),
                                            Some(&app.tr("Pinned entries will stay.")),
                                            &[
                                                PromptButton::ok(app.tr("Clear")),
                                                PromptButton::cancel(app.tr("Cancel")),
                                            ],
                                            cx,
                                        );
                                        cx.spawn_in(window, async move |this, cx| {
                                            if prompt.await == Ok(0) {
                                                let _ = this.update_in(cx, |app, _, cx| {
                                                    app.history_cursor = None;
                                                    app.history_draft = None;
                                                    app.notebook.clear_unpinned_history();
                                                    app.save();
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .detach();
                                    },
                                )
                                .text_xs()
                                .px_2(),
                            )
                        },
                    ),
            )
            .when_some(self.pending_history.as_ref(), |c, incoming| {
                c.child(
                    p.card()
                        .p_3()
                        .gap_2()
                        .child(format!(
                            "{} ({})",
                            self.tr("Import history"),
                            incoming.len()
                        ))
                        .child(
                            row()
                                .flex_wrap()
                                .gap_2()
                                .child(self.button(
                                    "confirm-import",
                                    self.tr("Import"),
                                    true,
                                    cx,
                                    |app, _, cx| {
                                        if let Some(entries) = app.pending_history.take() {
                                            app.history_cursor = None;
                                            app.history_draft = None;
                                            match app.notebook.import_history(&entries) {
                                                Ok(count) => {
                                                    app.schedule_save(cx);
                                                    app.notice = Some(format!(
                                                        "{} · {count}",
                                                        app.tr("History imported")
                                                    ))
                                                }
                                                Err(error) => app.notice = Some(error),
                                            }
                                        }
                                    },
                                ))
                                .child(self.button(
                                    "cancel-import",
                                    self.tr("Cancel"),
                                    false,
                                    cx,
                                    |app, _, _| app.pending_history = None,
                                )),
                        ),
                )
            })
            .when(entries.is_empty(), |c| {
                c.child(
                    p.label(self.tr(if query.is_empty() {
                        "No calculations yet"
                    } else {
                        "No matching calculations"
                    }))
                    .py_4(),
                )
            })
            .children(entries)
    }

    fn history_file(&mut self, action: HistoryFile, window: &mut Window, cx: &mut Context<Self>) {
        if self.file_busy || self.pending_history.is_some() {
            return;
        }
        self.file_busy = true;
        let output = match action {
            HistoryFile::Import => Ok(Vec::new()),
            HistoryFile::Backup => history::encode(&self.notebook.entries),
            HistoryFile::Csv => Ok(self.notebook.export_csv().into_bytes()),
        };
        let title = self.tr(match action {
            HistoryFile::Import => "Import history",
            HistoryFile::Backup => "Back up history",
            HistoryFile::Csv => "Export CSV",
        });
        let task = cx.background_executor().spawn(async move {
            let output = output?;
            let dialog = rfd::FileDialog::new().set_title(title);
            if matches!(action, HistoryFile::Import) {
                return dialog
                    .add_filter("JSON", &["json"])
                    .pick_file()
                    .map(|path| history::read_backup(&path))
                    .transpose();
            }
            let (ext, name) = match action {
                HistoryFile::Csv => ("csv", "calculator-rs-history.csv"),
                _ => ("json", "calculator-rs-history.json"),
            };
            if let Some(path) = dialog
                .add_filter(ext, &[ext])
                .set_file_name(name)
                .save_file()
            {
                history::write_file(&path, &output)?;
            }
            Ok(None)
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |app, _, cx| {
                app.file_busy = false;
                match result {
                    Ok(incoming) => app.pending_history = incoming,
                    Err(error) => app.notice = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

#[derive(Clone, Copy)]
enum HistoryFile {
    Import,
    Backup,
    Csv,
}

fn is_unsigned_number(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | ','))
}

pub(super) fn toggle_negate(expression: &str) -> String {
    let trimmed = expression.trim();
    if trimmed.is_empty() {
        return "-(ans)".into();
    }
    if is_unsigned_number(trimmed) {
        return format!("-{trimmed}");
    }
    if let Some(rest) = trimmed.strip_prefix('-')
        && is_unsigned_number(rest)
    {
        return rest.to_owned();
    }
    if trimmed.ends_with(')')
        && let Some(open_rel) = trimmed.rfind("(-")
    {
        let before = &trimmed[..open_rel];
        let before_trimmed = before.trim_end();
        let inner = &trimmed[open_rel + 2..trimmed.len() - 1];
        if (before_trimmed.is_empty()
            || before_trimmed.ends_with(['+', '-', '*', '/', '^', '(', ',', ';', '×', '÷', '−']))
            && is_unsigned_number(inner)
        {
            return format!("{before}{inner}");
        }
    }
    if let Some((op_end, op_ch)) = trimmed.char_indices().rfind(|&(i, c)| {
        matches!(
            c,
            '+' | '-' | '*' | '/' | '^' | '(' | ',' | ';' | '×' | '÷' | '−'
        ) && !(matches!(c, '+' | '-')
            && trimmed[..i].ends_with(['e', 'E'])
            && trimmed[..i.saturating_sub(1)]
                .chars()
                .next_back()
                .is_some_and(|d| d.is_ascii_digit()))
    }) {
        let head = &trimmed[..op_end + op_ch.len_utf8()];
        let after_op = &trimmed[op_end + op_ch.len_utf8()..];
        let tail = after_op.trim();
        let leading_ws = &after_op[..after_op.len() - after_op.trim_start().len()];
        if is_unsigned_number(tail) {
            return format!("{head}{leading_ws}(-{tail})");
        }
    }
    if let Some(inner) = trimmed.strip_prefix("-(").and_then(|s| s.strip_suffix(')')) {
        return inner.to_owned();
    }
    format!("-({trimmed})")
}

#[cfg(test)]
mod tests {
    use super::{fraction_text, toggle_negate};
    use calculator_rs::engine::{Context, Value, evaluate};

    #[test]
    fn toggle_negate_handles_numbers_and_compound_expressions() {
        assert_eq!(toggle_negate(""), "-(ans)");
        assert_eq!(toggle_negate("42"), "-42");
        assert_eq!(toggle_negate("-42"), "42");
        assert_eq!(toggle_negate("10 + 5"), "10 + (-5)");
        assert_eq!(toggle_negate("10 + (-5)"), "10 + 5");
        assert_eq!(toggle_negate("sin(30)"), "-(sin(30))");
        assert_eq!(toggle_negate("-(sin(30))"), "sin(30)");
        assert_eq!(toggle_negate("sin(-5)"), "-(sin(-5))");
        assert_eq!(toggle_negate("1e-5"), "-(1e-5)");
    }

    fn value(expression: &str) -> Value {
        evaluate(expression, Context::default())
            .unwrap_or_else(|error| panic!("{expression}: {error}"))
    }

    /// Contract: docs/USER_GUIDE.md “`0.125` shows `= 1/8`, `1/3` shows `= 1/3`
    /// and `5/3` shows `= 5/3 = 1 2/3`”, the same promise in the Turkish guide
    /// and in CHANGELOG.md, and the test that shipped with it before the 0.9.0
    /// rewrite (`= -5/2 = -2 1/2`).
    #[test]
    fn an_improper_fraction_also_shows_its_whole_part() {
        // Controls: a proper fraction, a non-terminating value and a whole
        // number already behaved correctly, so a red run is about the whole
        // part alone and not about the harness.
        assert_eq!(
            fraction_text(value("1/8")).as_deref(),
            Some("= 1/8"),
            "SETUP BROKEN: a proper fraction needs no whole part"
        );
        assert_eq!(
            fraction_text(value("1/3")).as_deref(),
            Some("= 1/3"),
            "SETUP BROKEN: 1/3 shows its fraction"
        );
        assert_eq!(
            fraction_text(value("sqrt(2)")),
            None,
            "SETUP BROKEN: sqrt(2) has no small-denominator fraction"
        );
        assert_eq!(
            fraction_text(value("2")),
            None,
            "SETUP BROKEN: a whole number shows no fraction"
        );
        assert_eq!(
            fraction_text(value("999/1000")).as_deref(),
            Some("= 999/1000"),
            "the largest allowed denominator stays a proper fraction"
        );

        assert_eq!(
            fraction_text(value("5/3")).as_deref(),
            Some("= 5/3 = 1 2/3"),
            "the documented improper fraction also shows 1 2/3"
        );
        assert_eq!(
            fraction_text(value("7/2")).as_deref(),
            Some("= 7/2 = 3 1/2"),
            "3 1/2 under 7/2"
        );
        assert_eq!(
            fraction_text(value("-2.5")).as_deref(),
            Some("= -5/2 = -2 1/2"),
            "a negative value keeps the remainder positive"
        );
    }
}
