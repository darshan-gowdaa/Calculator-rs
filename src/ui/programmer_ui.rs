use super::{
    app::Calc,
    m3,
    theme::{column, row},
    workspaces::mono_font,
};
use calculator_rs::programmer::{self, Op};
use gpui::prelude::*;
use gpui::{AnyElement, ClipboardItem, Context, FontWeight, Window, div, px, rems};

impl Calc {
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
        let op_groups: [(&'static str, &[(Op, &'static str)]); 3] = [
            (
                "Logic",
                &[
                    (Op::And, "AND"),
                    (Op::Or, "OR"),
                    (Op::Xor, "XOR"),
                    (Op::Nand, "NAND"),
                    (Op::Nor, "NOR"),
                    (Op::Xnor, "XNOR"),
                    (Op::Not, "NOT"),
                ],
            ),
            (
                "Shift & rotate",
                &[
                    (Op::Shl, "<<"),
                    (Op::Shr, ">>"),
                    (Op::Rol, "RoL"),
                    (Op::Ror, "RoR"),
                ],
            ),
            (
                "Arithmetic",
                &[
                    (Op::Add, "+"),
                    (Op::Sub, "−"),
                    (Op::Mul, "×"),
                    (Op::Div, "÷"),
                    (Op::Mod, "MOD"),
                    (Op::Neg, "±"),
                ],
            ),
        ];
        let mono = mono_font();

        let word_bar = row()
            .gap_2()
            .flex_wrap()
            .justify_between()
            .child(row().gap(px(3.)).flex_wrap().children(
                programmer::SIZES.iter().enumerate().map(|(i, &bits)| {
                    let selected = word.bits == bits;
                    m3::tile_corners(
                        self.button(
                            ("bits", bits as usize),
                            format!("{bits} bit"),
                            selected,
                            cx,
                            move |app, window, cx| app.set_word(bits, app.word.signed, window, cx),
                        )
                        .text_xs()
                        .py_1()
                        .when(selected, |b| {
                            b.bg(p.accent)
                                .border_color(p.accent)
                                .text_color(p.accent_text)
                        }),
                        m3::row_corners(i, programmer::SIZES.len()),
                        selected,
                    )
                }),
            ))
            .child(
                row()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        row().gap(px(3.)).children(
                            [("Unsigned", false), ("Signed", true)]
                                .into_iter()
                                .enumerate()
                                .map(|(i, (label, signed))| {
                                    let selected = word.signed == signed;
                                    m3::tile_corners(
                                        self.button(
                                            label,
                                            self.tr(label),
                                            selected,
                                            cx,
                                            move |app, window, cx| {
                                                app.set_word(app.word.bits, signed, window, cx);
                                            },
                                        )
                                        .text_xs()
                                        .py_1()
                                        .when(
                                            selected,
                                            |b| {
                                                b.bg(p.selected)
                                                    .border_color(p.selected)
                                                    .text_color(p.selected_text)
                                            },
                                        ),
                                        m3::row_corners(i, 2),
                                        selected,
                                    )
                                }),
                        ),
                    )
                    .child(
                        self.button("prog-invert", "~", false, cx, {
                            let int_ref = integer_input.clone();
                            move |app, window, cx| {
                                if let Ok(bits) =
                                    app.word.parse(&int_ref.read(cx).value(), app.radix)
                                {
                                    Self::set(
                                        &int_ref,
                                        app.word.format((!bits) & app.word.mask(), app.radix),
                                        window,
                                        cx,
                                    );
                                }
                            }
                        })
                        .rounded(m3::RADIUS_FULL)
                        .text_xs()
                        .py_1()
                        .tooltip({
                            let tip = self.tr("Invert bits");
                            move |w, cx| {
                                gpui_component::tooltip::Tooltip::new(tip.clone()).build(w, cx)
                            }
                        }),
                    )
                    .child(
                        self.button("prog-zero", "0", false, cx, {
                            let int_ref = integer_input.clone();
                            move |_, window, cx| Self::set(&int_ref, "0", window, cx)
                        })
                        .rounded(m3::RADIUS_FULL)
                        .text_xs()
                        .py_1()
                        .tooltip({
                            let tip = self.tr("Clear bits");
                            move |w, cx| {
                                gpui_component::tooltip::Tooltip::new(tip.clone()).build(w, cx)
                            }
                        }),
                    ),
            );

        let bases_card = p
            .card()
            .p_4()
            .gap_3()
            .child(
                row()
                    .gap_2()
                    .flex_wrap()
                    .justify_between()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(160.))
                            .child(self.entry(integer_input).font_family(mono)),
                    )
                    .when_some(ascii_preview, |r, ascii| {
                        r.child(
                            div()
                                .px_3()
                                .py_1()
                                .rounded(m3::RADIUS_FULL)
                                .bg(p.tertiary)
                                .text_color(p.tertiary_text)
                                .text_xs()
                                .font_family(mono)
                                .child(ascii),
                        )
                    }),
            )
            .when_some(value.as_ref().err(), |c, error| {
                c.child(div().text_sm().text_color(p.danger).child(self.tr(error)))
            })
            .child(
                column().gap(px(3.)).children(
                    [(16, "HEX"), (10, "DEC"), (8, "OCT"), (2, "BIN")]
                        .into_iter()
                        .enumerate()
                        .map(|(idx, (radix, name))| {
                            let active = self.radix == radix;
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
                            m3::tile_corners(
                                row()
                                    .w_full()
                                    .min_w_0()
                                    .gap_2()
                                    .px_3()
                                    .py_2()
                                    .bg(if active { p.selected } else { p.key })
                                    .when(p.high_contrast, |r| {
                                        r.border_1().border_color(if active {
                                            p.accent
                                        } else {
                                            p.line
                                        })
                                    })
                                    .child(
                                        self.control(
                                            name,
                                            row()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .w(px(3.))
                                                        .h(px(16.))
                                                        .rounded(m3::RADIUS_FULL)
                                                        .bg(if active { p.accent } else { p.line }),
                                                )
                                                .child(
                                                    div()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_xs()
                                                        .child(name),
                                                ),
                                            active,
                                            cx,
                                            move |app, window, cx| {
                                                if let Ok(pattern) = app
                                                    .word
                                                    .parse(&int_ref.read(cx).value(), app.radix)
                                                {
                                                    Self::set(
                                                        &int_ref,
                                                        app.word.format(pattern, radix),
                                                        window,
                                                        cx,
                                                    );
                                                }
                                                if let Ok(pattern) = app
                                                    .word
                                                    .parse(&op_ref.read(cx).value(), app.radix)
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
                                        .bg(if active { p.selected } else { p.key })
                                        .border_color(if active { p.selected } else { p.key })
                                        .px_2()
                                        .py_1()
                                        .min_w(rems(4.4))
                                        .justify_start(),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .overflow_hidden()
                                            .font_family(mono)
                                            .text_sm()
                                            .font_weight(if active {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::NORMAL
                                            })
                                            .text_color(if active {
                                                p.selected_text
                                            } else {
                                                p.accent
                                            })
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
                                                    cx.write_to_clipboard(
                                                        ClipboardItem::new_string(copy.clone()),
                                                    );
                                                    app.notice = Some(app.tr("Result copied"));
                                                }
                                            },
                                        )
                                        .flex_shrink_0()
                                        .rounded(m3::RADIUS_FULL)
                                        .px_2()
                                        .py_1()
                                        .text_xs(),
                                    ),
                                m3::list_corners(idx, 4),
                                active,
                            )
                        }),
                ),
            );

        let bits_card = p
            .card()
            .p_4()
            .gap_3()
            .child(
                row()
                    .justify_between()
                    .gap_2()
                    .child(p.label(self.tr("Bits")))
                    .child(
                        div()
                            .px_2()
                            .py(px(2.))
                            .rounded(m3::RADIUS_FULL)
                            .bg(p.key)
                            .text_xs()
                            .font_family(mono)
                            .text_color(p.muted)
                            .child(format!("{} bits", word.bits)),
                    ),
            )
            .child(
                row()
                    .gap_2()
                    .flex_wrap()
                    .children((0..word.bits).rev().step_by(4).map(|start| {
                        let show_index =
                            start == word.bits - 1 || start.is_multiple_of(16) || start == 3;
                        column()
                            .gap(px(2.))
                            .child(row().gap(px(3.)).children(
                                (start.saturating_sub(3)..=start).rev().map(|bit| {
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
                                    .font_family(mono)
                                    .font_weight(if on {
                                        FontWeight::BOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .px_1()
                                    .py_1()
                                    .min_w(px(23.))
                                    .rounded(px(if on { 7. } else { 12. }))
                                    .when(on, |b| {
                                        b.bg(p.accent)
                                            .border_color(p.accent)
                                            .text_color(p.accent_text)
                                    })
                                    .text_xs()
                                }),
                            ))
                            .child(
                                div()
                                    .text_xs()
                                    .font_family(mono)
                                    .text_color(p.muted)
                                    .opacity(if show_index { 0.85 } else { 0.45 })
                                    .child(format!("{start}–{}", start.saturating_sub(3))),
                            )
                    })),
            );

        let keypad_rows: [[char; 4]; 4] = [
            ['A', 'B', 'C', 'D'],
            ['7', '8', '9', 'E'],
            ['4', '5', '6', 'F'],
            ['1', '2', '3', '0'],
        ];
        let keypad_card = p
            .card()
            .p_4()
            .gap_2()
            .child(
                row()
                    .justify_between()
                    .gap_2()
                    .child(p.label(self.tr("Keypad")))
                    .child(
                        row()
                            .gap_1()
                            .child(
                                self.button("prog-bksp", "⌫", false, cx, {
                                    let int_ref = integer_input.clone();
                                    move |_, window, cx| {
                                        let mut cur = int_ref.read(cx).value().to_string();
                                        cur.pop();
                                        if cur.is_empty() {
                                            cur.push('0');
                                        }
                                        Self::set(&int_ref, cur, window, cx);
                                    }
                                })
                                .px_2()
                                .py_1()
                                .text_xs()
                                .rounded(m3::RADIUS_FULL),
                            )
                            .child(
                                self.button("prog-ac", "AC", false, cx, {
                                    let int_ref = integer_input.clone();
                                    move |_, window, cx| Self::set(&int_ref, "0", window, cx)
                                })
                                .px_2()
                                .py_1()
                                .text_xs()
                                .rounded(m3::RADIUS_FULL),
                            ),
                    ),
            )
            .child(
                column()
                    .gap(px(5.))
                    .children(keypad_rows.into_iter().map(|chars| {
                        row().gap(px(5.)).children(chars.into_iter().map(|ch| {
                            let enabled = ch.is_digit(self.radix);
                            let is_hex = ch.is_ascii_alphabetic();
                            self.button(("prog-digit", ch as usize), ch.to_string(), false, cx, {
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
                            })
                            .flex_1()
                            .min_w(px(36.))
                            .py_2()
                            .font_family(mono)
                            .font_weight(FontWeight::SEMIBOLD)
                            .rounded(px(if is_hex { 18. } else { 12. }))
                            .when(is_hex && enabled, |b| {
                                b.bg(p.tertiary)
                                    .border_color(if p.high_contrast { p.line } else { p.tertiary })
                                    .text_color(p.tertiary_text)
                            })
                            .when(!enabled, |b| b.opacity(0.32))
                        }))
                    })),
            );

        let ops_card = p
            .card()
            .p_4()
            .gap_3()
            .child(p.label(self.tr("Bitwise operations")))
            .children(op_groups.into_iter().map(|(group_label, group)| {
                column()
                    .gap_1()
                    .child(div().text_xs().text_color(p.muted).child(group_label))
                    .child(row().gap(px(4.)).flex_wrap().children(group.iter().map(
                        |&(op, title)| {
                            let selected = op == self.op;
                            self.button(title, title, selected, cx, move |app, _, _| app.op = op)
                                .text_xs()
                                .px_2()
                                .py_1()
                                .rounded(px(if selected { 10. } else { 16. }))
                                .when(selected, |b| {
                                    b.bg(p.accent)
                                        .border_color(p.accent)
                                        .text_color(p.accent_text)
                                })
                        },
                    )))
            }))
            .child(
                row()
                    .flex_wrap()
                    .gap_2()
                    .when(!matches!(self.op, Op::Not | Op::Neg), |r| {
                        r.child(
                            self.entry(operand_input)
                                .flex_1()
                                .min_w(px(110.))
                                .font_family(mono),
                        )
                    })
                    .child(self.accent_button(
                        "apply-op",
                        self.tr("Apply"),
                        cx,
                        |app, window, cx| app.apply_op(window, cx),
                    )),
            );

        let lower: AnyElement = if self.wide_layout {
            row()
                .items_start()
                .gap_4()
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap_4()
                        .child(bases_card)
                        .child(bits_card),
                )
                .child(
                    column()
                        .w(px(320.))
                        .flex_shrink_0()
                        .gap_4()
                        .child(keypad_card)
                        .child(ops_card),
                )
                .into_any_element()
        } else {
            column()
                .gap_4()
                .child(bases_card)
                .child(keypad_card)
                .child(bits_card)
                .child(ops_card)
                .into_any_element()
        };

        column()
            .gap_4()
            .child(self.page_header("binary", "Programmer"))
            .child(word_bar)
            .child(lower)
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
}
