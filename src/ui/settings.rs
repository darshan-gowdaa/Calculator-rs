use super::{
    app::Calc,
    m3,
    shortcuts::{self, Command},
    theme::{DEFAULT_SEED, column, icon, icon_badge, row},
};
use calculator_rs::model::{ColorStyle, ZOOM_STEPS};
use calculator_rs::numfmt::DecimalMark;
use gpui::prelude::*;
use gpui::{Context, Div, FontWeight, SharedString, Stateful, Window, div, px, rems, rgb};

const SEED_SWATCHES: [u32; 12] = [
    DEFAULT_SEED,
    0x3f51b5,
    0x6750a4,
    0x008577,
    0x387a36,
    0x8b6c00,
    0xd05b12,
    0xb3261e,
    0xb33369,
    0x7a4090,
    0x62636b,
    0x4c6358,
];

impl Calc {
    fn settings_section(&self, title: &str) -> Div {
        div()
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .text_color(self.palette.accent)
            .px_2()
            .pt_1()
            .child(self.tr(title).to_uppercase())
    }

    fn settings_tile(&self, index: usize, count: usize) -> Div {
        let p = self.palette;
        m3::tile_corners(
            column().w_full().bg(p.panel).p_4().gap_3(),
            m3::list_corners(index, count),
            false,
        )
        .when(p.high_contrast, |c| c.border_1().border_color(p.line))
    }

    pub fn settings(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette;
        let seed = self.notebook.color_seed.unwrap_or(DEFAULT_SEED);
        let seed_palette =
            gpui_kit_material_color::dynamic::TonalPalette::from_argb(0xff000000 | seed);
        let style = self.notebook.numbers;
        let theme = if self.notebook.follow_system_theme {
            0
        } else if self.notebook.high_contrast {
            3
        } else if self.notebook.light {
            2
        } else {
            1
        };

        let token_preview = m3::tile_corners(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .gap_3()
                .bg(p.panel)
                .p_4()
                .child(
                    row()
                        .gap_3()
                        .child(icon_badge("sparkles", 36., 18., p.hero, p.hero_text))
                        .child(
                            column()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(format!("Material 3 · #{seed:06X}")),
                                )
                                .child(div().text_xs().text_color(p.muted).child(
                                    match self.notebook.color_style {
                                        ColorStyle::Tonal => "TonalSpot",
                                        ColorStyle::Neutral => "Neutral",
                                        ColorStyle::Expressive => "Expressive",
                                    },
                                )),
                        ),
                )
                .child(
                    row().gap(px(6.)).children(
                        [
                            (p.accent, "P"),
                            (p.hero, "PC"),
                            (p.selected, "S"),
                            (p.tertiary, "T"),
                        ]
                        .into_iter()
                        .map(|(bg, tag)| {
                            let fg = if bg == p.accent {
                                p.accent_text
                            } else if bg == p.hero {
                                p.hero_text
                            } else if bg == p.selected {
                                p.selected_text
                            } else {
                                p.tertiary_text
                            };
                            div()
                                .size(px(28.))
                                .rounded(m3::RADIUS_FULL)
                                .bg(bg)
                                .border_1()
                                .border_color(if p.high_contrast { p.line } else { bg })
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(fg)
                                .child(tag)
                        }),
                    ),
                ),
            m3::list_corners(0, 5),
            false,
        )
        .when(p.high_contrast, |c| c.border_1().border_color(p.line));

        let personalization_group = column()
            .gap(px(3.))
            .child(token_preview)
            .child(
                self.settings_tile(1, 5)
                    .child(
                        row()
                            .gap_3()
                            .child(icon_badge("settings", 32., 16., p.selected, p.selected_text))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.tr("Appearance")),
                            ),
                    )
                    .child(
                        row().gap(px(3.)).flex_wrap().children(
                            ["System", "Dark", "Light", "High contrast"]
                                .into_iter()
                                .enumerate()
                                .map(|(i, label)| {
                                    let selected = i == theme;
                                    m3::tile_corners(
                                        self.button(
                                            label,
                                            self.tr(label),
                                            selected,
                                            cx,
                                            move |app, window, cx| {
                                                app.notebook.follow_system_theme = i == 0;
                                                app.notebook.light = i == 2;
                                                app.notebook.high_contrast = i == 3;
                                                app.update_palette(window, cx);
                                                app.save();
                                            },
                                        )
                                        .flex_1()
                                        .min_w(px(92.))
                                        .min_h(rems(2.6))
                                        .px_2()
                                        .py_2()
                                        .text_xs()
                                        .when(
                                            selected,
                                            |b| {
                                                b.bg(p.accent)
                                                    .border_color(p.accent)
                                                    .text_color(p.accent_text)
                                            },
                                        ),
                                        m3::row_corners(i, 4),
                                        selected,
                                    )
                                }),
                        ),
                    ),
            )
            .child(
                self.settings_tile(2, 5)
                    .child(
                        row()
                            .gap_3()
                            .child(icon_badge("burst", 32., 16., p.tertiary, p.tertiary_text))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.tr("Color style")),
                            ),
                    )
                    .child(
                        row().gap(px(3.)).flex_wrap().children(
                            [
                                (ColorStyle::Tonal, "Tonal"),
                                (ColorStyle::Neutral, "Neutral"),
                                (ColorStyle::Expressive, "Expressive"),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(i, (cstyle, label))| {
                                let selected = self.notebook.color_style == cstyle;
                                m3::tile_corners(
                                    self.button(
                                        label,
                                        self.tr(label),
                                        selected,
                                        cx,
                                        move |app, window, cx| {
                                            app.notebook.color_style = cstyle;
                                            app.update_palette(window, cx);
                                            app.save();
                                        },
                                    )
                                    .flex_1()
                                    .min_w(px(76.))
                                    .min_h(rems(2.6))
                                    .py_2()
                                    .text_xs()
                                    .when(selected, |b| {
                                        b.bg(p.accent)
                                            .border_color(p.accent)
                                            .text_color(p.accent_text)
                                    }),
                                    m3::row_corners(i, 3),
                                    selected,
                                )
                            }),
                        ),
                    ),
            )
            .child(
                self.settings_tile(3, 5)
                    .child(
                        row()
                            .justify_between()
                            .gap_2()
                            .child(
                                row()
                                    .gap_3()
                                    .child(icon_badge("globe", 32., 16., p.hero, p.hero_text))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(self.tr("Seed color")),
                                    ),
                            )
                            .child(p.label(format!("#{seed:06X}"))),
                    )
                    .child(
                        row().gap_2().flex_wrap().children(
                            SEED_SWATCHES
                                .into_iter()
                                .enumerate()
                                .map(|(i, s)| self.seed_swatch(("seed-hue", i), s, cx)),
                        ),
                    )
                    .child(p.label(self.tr("Shades")))
                    .child(
                        row().gap(px(4.)).flex_wrap().children(
                            [20., 30., 40., 50., 60., 70., 80., 90.]
                                .into_iter()
                                .enumerate()
                                .map(|(i, tone)| {
                                    let shade = seed_palette.tone(tone) & 0xffffff;
                                    self.seed_swatch(("seed-tone", i), shade, cx)
                                }),
                        ),
                    )
                    .child(
                        row()
                            .gap_2()
                            .flex_wrap()
                            .when_some(self.color_input.as_ref(), |r, color_input| {
                                let input_ref = color_input.clone();
                                r.child(
                                    div()
                                        .w(rems(8.5))
                                        .bg(p.key)
                                        .border_1()
                                        .border_color(if p.high_contrast { p.line } else { p.key })
                                        .rounded(m3::RADIUS_FULL)
                                        .px_2()
                                        .child(self.field(color_input)),
                                )
                                .child(
                                    self.button(
                                        "apply-color",
                                        self.tr("Apply color"),
                                        false,
                                        cx,
                                        move |app, window, cx| {
                                            let text = input_ref.read(cx).value();
                                            if let Some(seed) = gpui_kit_material_color::dynamic::SeedScheme::parse_hex(&text) {
                                                app.set_color_seed(seed, window, cx);
                                            } else {
                                                app.notice = Some(app.tr("Enter a color as #RRGGBB or #RGB"));
                                            }
                                        },
                                    )
                                    .text_xs(),
                                )
                            })
                            .when(cfg!(windows), |r| {
                                r.child(
                                    self.button(
                                        "choose-color",
                                        self.tr("Choose color"),
                                        false,
                                        cx,
                                        |app, window, cx| app.choose_color(window, cx),
                                    )
                                    .text_xs(),
                                )
                            })
                            .child(
                                self.button(
                                    "choose-image",
                                    self.tr("Color from image"),
                                    false,
                                    cx,
                                    |app, window, cx| app.choose_wallpaper(false, window, cx),
                                )
                                .text_xs(),
                            )
                            .when(cfg!(windows), |r| {
                                r.child(
                                    self.button(
                                        "desktop-wallpaper",
                                        self.tr("Color from desktop wallpaper"),
                                        false,
                                        cx,
                                        |app, window, cx| app.choose_wallpaper(true, window, cx),
                                    )
                                    .text_xs(),
                                )
                            }),
                    ),
            )
            .child(
                self.settings_tile(4, 5)
                    .child(
                        row()
                            .gap_3()
                            .child(icon_badge("expand", 32., 16., p.key, p.text))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.tr("Text size")),
                            ),
                    )
                    .child(row().gap(px(3.)).flex_wrap().children(
                        ZOOM_STEPS.into_iter().enumerate().map(|(i, zoom)| {
                            let selected = (zoom - self.notebook.zoom()).abs() < 0.001;
                            m3::tile_corners(
                                self.button(
                                    ("zoom", i),
                                    format!("{}%", (zoom * 100.).round()),
                                    selected,
                                    cx,
                                    move |app, _, _| {
                                        app.notebook.zoom = zoom;
                                        app.save();
                                    },
                                )
                                .text_xs()
                                .px_3()
                                .py_1(),
                                m3::row_corners(i, ZOOM_STEPS.len()),
                                selected,
                            )
                        }),
                    )),
            );

        let numbers_group = column()
            .gap(px(3.))
            .child(
                self.settings_tile(0, 3)
                    .child(
                        row()
                            .gap_3()
                            .child(icon_badge("percent", 32., 16., p.selected, p.selected_text))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.tr("Decimal mark")),
                            ),
                    )
                    .child(
                        row().gap(px(3.)).flex_wrap().children(
                            [
                                (DecimalMark::Automatic, "Automatic"),
                                (DecimalMark::Point, "Point (.)"),
                                (DecimalMark::Comma, "Comma (,)"),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(i, (mark, label))| {
                                let selected = style.mark == mark;
                                m3::tile_corners(
                                    self.button(
                                        label,
                                        self.tr(label),
                                        selected,
                                        cx,
                                        move |app, _, _| {
                                            app.notebook.numbers.mark = mark;
                                            app.save();
                                        },
                                    )
                                    .text_xs(),
                                    m3::row_corners(i, 3),
                                    selected,
                                )
                            }),
                        ),
                    ),
            )
            .child(
                self.settings_tile(1, 3).child(
                    row()
                        .flex_wrap()
                        .gap_3()
                        .justify_between()
                        .child(
                            row()
                                .flex_1()
                                .min_w(px(140.))
                                .gap_3()
                                .child(icon_badge("binary", 32., 16., p.tertiary, p.tertiary_text))
                                .child(
                                    column()
                                        .flex_1()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(self.tr("Group digits")),
                                        )
                                        .child(div().text_xs().text_color(p.muted).child(
                                            if style.grouping {
                                                "1 234.56"
                                            } else {
                                                "1234.56"
                                            },
                                        )),
                                ),
                        )
                        .child(
                            // Material 3 Switch control.
                            self.control(
                                "grouping",
                                row()
                                    .w(px(50.))
                                    .h(px(28.))
                                    .px(px(3.))
                                    .rounded(m3::RADIUS_FULL)
                                    .bg(if style.grouping { p.accent } else { p.key })
                                    .border_1()
                                    .border_color(if style.grouping { p.accent } else { p.line })
                                    .justify_between()
                                    .when(!style.grouping, |r| {
                                        r.child(
                                            div()
                                                .size(px(16.))
                                                .rounded(m3::RADIUS_FULL)
                                                .bg(p.muted),
                                        )
                                        .child(div().flex_1())
                                    })
                                    .when(style.grouping, |r| {
                                        r.child(div().flex_1()).child(
                                            div()
                                                .size(px(20.))
                                                .rounded(m3::RADIUS_FULL)
                                                .bg(p.accent_text)
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(icon("check", p.accent).size(px(12.))),
                                        )
                                    }),
                                style.grouping,
                                cx,
                                |app, _, _| {
                                    app.notebook.numbers.grouping = !app.notebook.numbers.grouping;
                                    app.save();
                                },
                            )
                            .p_0()
                            .border_0()
                            .bg(p.panel),
                        ),
                ),
            )
            .child(
                self.settings_tile(2, 3)
                    .child(
                        row()
                            .gap_3()
                            .child(icon_badge("formulas", 32., 16., p.hero, p.hero_text))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.tr("Decimal places")),
                            ),
                    )
                    .child(
                        row()
                            .gap(px(4.))
                            .flex_wrap()
                            .child(
                                self.button(
                                    "all-decimals",
                                    self.tr("All digits"),
                                    style.decimals.is_none(),
                                    cx,
                                    |app, _, _| {
                                        app.notebook.numbers.decimals = None;
                                        app.save();
                                    },
                                )
                                .text_xs(),
                            )
                            .children((0..=10).map(|places| {
                                self.button(
                                    ("decimals", places as usize),
                                    places.to_string(),
                                    style.decimals == Some(places),
                                    cx,
                                    move |app, _, _| {
                                        app.notebook.numbers.decimals = Some(places);
                                        app.save();
                                    },
                                )
                                .text_xs()
                                .px_2()
                            })),
                    ),
            );

        let shortcut_count = Command::ALL.len();
        let shortcuts_group =
            column()
                .gap(px(3.))
                .children(Command::ALL.into_iter().enumerate().map(|(i, command)| {
                    let display = if self.shortcut_capture == Some(command) {
                        self.tr("Press a shortcut…")
                    } else {
                        shortcuts::binding(&self.notebook.shortcuts, command)
                            .map_or_else(|| self.tr("Unassigned"), shortcuts::display)
                    };
                    self.settings_tile(i, shortcut_count).py_2().child(
                        row()
                            .gap_2()
                            .flex_wrap()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(140.))
                                    .text_sm()
                                    .child(self.tr(command.title())),
                            )
                            .child(
                                self.button(
                                    SharedString::from(format!("record-{}", command.id())),
                                    display,
                                    self.shortcut_capture == Some(command),
                                    cx,
                                    move |app, window, _| {
                                        app.shortcut_capture = Some(command);
                                        window.focus(&app.focus);
                                    },
                                )
                                .text_xs()
                                .py_1(),
                            )
                            .child(
                                self.button(
                                    SharedString::from(format!("remove-{}", command.id())),
                                    self.tr("Remove"),
                                    false,
                                    cx,
                                    move |app, _, _| {
                                        shortcuts::assign(
                                            &mut app.notebook.shortcuts,
                                            command,
                                            None,
                                        );
                                        app.shortcut_capture = None;
                                        app.save();
                                    },
                                )
                                .text_xs()
                                .py_1(),
                            ),
                    )
                }));

        column()
            .w_full()
            .max_w(px(680.))
            .gap_4()
            .child(
                row()
                    .gap_2()
                    .flex_wrap()
                    .justify_between()
                    .child(self.page_header("calculator", "Settings"))
                    .child(
                        self.button(
                            "settings-show-welcome",
                            self.tr("Show welcome setup"),
                            false,
                            cx,
                            |app, window, cx| app.open_welcome(window, cx),
                        )
                        .text_xs()
                        .rounded(m3::RADIUS_FULL),
                    ),
            )
            .child(self.settings_section("Personalization"))
            .child(personalization_group)
            .when(cfg!(windows), |content| {
                let assigned = self.key_probe.assigned_to_us;
                let key_status = if self.key_probe.hid_calculator_key {
                    self.tr("Dedicated HID Calculator key detected on your keyboard.")
                } else if self.key_probe.keyboard_present() {
                    self.tr("Calculator key ready via Windows keyboard driver (AppKey 18).")
                } else {
                    self.tr("No keyboard device reported; Windows AppKey 18 supported.")
                };
                content
                    .child(self.settings_section("System & hardware"))
                    .child(
                        self.settings_tile(0, 1)
                            .child(
                                row()
                                    .gap_3()
                                    .child(
                                        div()
                                            .size(px(36.))
                                            .flex_shrink_0()
                                            .rounded(m3::RADIUS_FULL)
                                            .bg(if assigned { p.hero } else { p.key })
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                icon(
                                                    "calculator",
                                                    if assigned { p.hero_text } else { p.muted },
                                                )
                                                .size(px(18.)),
                                            ),
                                    )
                                    .child(
                                        column()
                                            .flex_1()
                                            .min_w_0()
                                            .child(
                                                div()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .child(self.tr("Calculator key")),
                                            )
                                            .child(p.label(key_status)),
                                    ),
                            )
                            .child(
                                row()
                                    .gap_2()
                                    .flex_wrap()
                                    .child(
                                        self.button(
                                            "assign-calculator-key",
                                            self.tr("Use calculator-rs"),
                                            assigned,
                                            cx,
                                            |app, _, _| match super::key_binding::set(true) {
                                                Ok(()) => {
                                                    app.key_probe = super::key_binding::probe();
                                                    app.notice =
                                                        Some(app.tr("Calculator key assigned."));
                                                }
                                                Err(error) => app.notice = Some(error),
                                            },
                                        )
                                        .text_xs(),
                                    )
                                    .when(self.key_probe.can_restore, |r| {
                                        r.child(
                                            self.button(
                                                "restore-calculator-key",
                                                self.tr("Restore previous app"),
                                                false,
                                                cx,
                                                |app, _, _| match super::key_binding::set(false) {
                                                    Ok(()) => {
                                                        app.key_probe = super::key_binding::probe();
                                                        app.notice = Some(app.tr(
                                                    "Previous calculator key assignment restored.",
                                                ));
                                                    }
                                                    Err(error) => app.notice = Some(error),
                                                },
                                            )
                                            .text_xs(),
                                        )
                                    }),
                            ),
                    )
            })
            .child(self.settings_section("Numbers & formatting"))
            .child(numbers_group)
            .child(
                row()
                    .flex_wrap()
                    .justify_between()
                    .gap_2()
                    .child(self.settings_section("Keyboard shortcuts"))
                    .child(
                        self.button(
                            "reset-shortcuts",
                            self.tr("Reset shortcuts"),
                            false,
                            cx,
                            |app, _, _| {
                                app.notebook.shortcuts.clear();
                                app.shortcut_capture = None;
                                app.save();
                            },
                        )
                        .text_xs(),
                    ),
            )
            .child(shortcuts_group)
    }

    fn seed_swatch(
        &self,
        id: (&'static str, usize),
        seed: u32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let selected = self.notebook.color_seed.unwrap_or(DEFAULT_SEED) == seed;
        let label = format!("#{seed:06X}");
        let foreground = if gpui_kit_material_color::Color::hex(seed).luminance() > 0.179 {
            rgb(0x000000)
        } else {
            rgb(0xffffff)
        };
        self.control(
            id,
            div()
                .flex()
                .items_center()
                .justify_center()
                .when(selected, |d| {
                    d.child(icon("check", foreground).size(px(16.)))
                }),
            selected,
            cx,
            move |app, window, cx| {
                app.set_color_seed(seed, window, cx);
            },
        )
        .size(px(34.))
        .p_0()
        .rounded(px(if selected { 10. } else { 17. }))
        .bg(rgb(seed))
        .border_color(if selected {
            self.palette.text
        } else {
            rgb(seed)
        })
        .text_color(foreground)
        .tooltip(move |window, cx| {
            gpui_component::tooltip::Tooltip::new(label.clone()).build(window, cx)
        })
    }

    pub(super) fn set_color_seed(
        &mut self,
        seed: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.notebook.color_seed = Some(seed & 0xffffff);
        if let Some(color_input) = &self.color_input {
            Self::set(color_input, format!("#{:06X}", seed & 0xffffff), window, cx);
        }
        self.update_palette(window, cx);
        self.save();
    }

    fn choose_color(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(windows)]
        {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if self.file_busy {
                return;
            }
            self.file_busy = true;
            let seed = self.notebook.color_seed.unwrap_or(DEFAULT_SEED);
            let owner = window
                .window_handle()
                .ok()
                .and_then(|handle| match handle.as_raw() {
                    RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
                    _ => None,
                })
                .unwrap_or(0);
            let task = cx
                .background_executor()
                .spawn(async move { super::colors::choose_color(seed, owner) });
            cx.spawn_in(window, async move |this, cx| {
                let result = task.await;
                let _ = this.update_in(cx, |app, window, cx| {
                    app.file_busy = false;
                    if let Some(seed) = result {
                        app.set_color_seed(seed, window, cx);
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        #[cfg(not(windows))]
        let _ = (window, cx);
    }

    pub(super) fn choose_wallpaper(
        &mut self,
        desktop: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.file_busy {
            return;
        }
        self.file_busy = true;
        let task = cx.background_executor().spawn(async move {
            let path = if desktop {
                #[cfg(windows)]
                {
                    Some(super::colors::desktop_wallpaper()?)
                }
                #[cfg(not(windows))]
                {
                    return Err("Desktop wallpaper is unavailable on this platform".to_string());
                }
            } else {
                rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg", "bmp"])
                    .pick_file()
            };
            path.map(|path| super::colors::image_seed(&path))
                .transpose()
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |app, window, cx| {
                app.file_busy = false;
                match result {
                    Ok(Some(seed)) => app.set_color_seed(seed, window, cx),
                    Ok(None) => {}
                    Err(error) => app.notice = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn help(&self, _cx: &mut Context<Self>) -> Div {
        let p = self.palette;
        column()
            .w_full()
            .max_w(px(680.))
            .gap_4()
            .child(self.title("Help"))
            .child(
                p.card().p_4().gap_3().children(
                    [
                        ("1250 * 12", "Press Enter or = to calculate."),
                        ("ans + 20%", "Use ans for the previous result."),
                        ("sqrt(144)", "A number next to a name or bracket multiplies"),
                        ("round(1.234; 2)", "Use ; between function arguments."),
                        (
                            "vat = 20",
                            "Name a value, then reuse it in later expressions.",
                        ),
                    ]
                    .map(|(example, tip)| {
                        row()
                            .gap_2()
                            .flex_wrap()
                            .child(div().min_w(px(120.)).text_color(p.accent).child(example))
                            .child(p.label(self.tr(tip)).flex_1().min_w(px(150.)))
                    }),
                ),
            )
            .child(
                p.card()
                    .p_4()
                    .gap_2()
                    .child(p.label(self.tr("Keyboard shortcuts")))
                    .children(Command::ALL.into_iter().filter_map(|command| {
                        shortcuts::binding(&self.notebook.shortcuts, command).map(|key| {
                            row()
                                .w_full()
                                .gap_3()
                                .flex_wrap()
                                .justify_between()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(140.))
                                        .child(self.tr(command.title())),
                                )
                                .child(p.label(shortcuts::display(key)).flex_shrink_0())
                        })
                    })),
            )
    }
}
