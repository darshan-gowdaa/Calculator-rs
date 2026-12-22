use super::{
    app::{Calc, Panel},
    m3::{self, BlobShape},
    theme::{DEFAULT_SEED, column, icon, row},
};
use calculator_rs::model::ColorStyle;
use gpui::prelude::*;
use gpui::{
    Animation, AnimationExt, AnyElement, Context, Div, FontWeight, Window, canvas, div, px, rems,
    rgb, size,
};
use std::time::Duration;

const WELCOME_SWATCHES: [u32; 8] = [
    DEFAULT_SEED,
    0x3f51b5,
    0x6750a4,
    0x008577,
    0x387a36,
    0xd05b12,
    0xb3261e,
    0xb33369,
];

impl Calc {
    pub fn open_welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.shortcut_capture = None;
        self.refresh_key_probe(cx);
        self.show_welcome = true;
        self.welcome_revision = self.welcome_revision.wrapping_add(1);
        self.blob_step = 1;
        window.focus(&self.focus);
        cx.notify();
    }

    pub fn finish_welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.notebook.welcome_seen = true;
        self.show_welcome = false;
        self.motion_revision = self.motion_revision.wrapping_add(1);
        self.release_inactive_resources(cx);
        self.save();
        self.focus_page(window, cx);
        cx.notify();
    }

    pub fn trigger_theme_reveal(&mut self) {
        if !self.reduced_motion && !self.isolated {
            self.blob_step = self.blob_step.wrapping_add(1);
        }
    }

    fn reveal_item(&self, index: usize, element: Div) -> AnyElement {
        if self.isolated || self.reduced_motion {
            return element.into_any_element();
        }
        let delay_ms = (index.min(6) as u64) * 35;
        let spring = m3::SLOW_SPATIAL;
        let total = Duration::from_millis(delay_ms) + spring.duration;
        let delay_frac = (delay_ms as f32 / 1000.0) / total.as_secs_f32().max(0.001);
        let rev = self.welcome_revision;
        element
            .with_animation(
                ("welcome-reveal", rev.wrapping_mul(16) + index),
                Animation::new(total),
                move |view, t| {
                    let local = if t <= delay_frac {
                        0.0
                    } else {
                        ((t - delay_frac) / (1.0 - delay_frac)).clamp(0.0, 1.0)
                    };
                    let eased = spring.position(local);
                    view.opacity(eased.clamp(0.0, 1.0))
                        .relative()
                        .top(px((1.0 - eased) * 14.0))
                },
            )
            .into_any_element()
    }

    pub fn welcome(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette;
        let zoom = self.notebook.zoom();
        let viewport = window.viewport_size();
        let width = f32::from(viewport.width);
        let narrow = width < 620. * zoom;
        let two_col = width >= 820. * zoom;
        let compact_h = f32::from(viewport.height) < 760. * zoom;

        let shapes = BlobShape::HERO_CYCLE;
        let to_idx = self.blob_step % shapes.len();
        let from_idx = self.blob_step.saturating_sub(1) % shapes.len();
        let from_shape = shapes[from_idx];
        let to_shape = shapes[to_idx];
        let step_base = self.blob_step as f32;
        let hero_color = p.hero;
        let animate = !self.isolated && !self.reduced_motion;

        let blob_canvas = move |progress: f32| {
            let eased = m3::SLOW_SPATIAL.position(progress);
            let rotation = if animate {
                ((step_base + eased - 1.0).max(0.0)) * std::f32::consts::FRAC_PI_2
            } else {
                0.0
            };
            canvas(
                |_, _, _| {},
                move |bounds, (), window, _| {
                    m3::paint_morph_blob(
                        bounds, from_shape, to_shape, eased, rotation, hero_color, window,
                    );
                },
            )
            .size_full()
        };

        let blob_size = px(if compact_h && !two_col { 76. } else { 104. });
        let hero_blob = div()
            .id("welcome-hero-blob")
            .cursor_pointer()
            .size(blob_size)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|app, _, _, cx| {
                app.blob_step = app.blob_step.wrapping_add(1);
                cx.notify();
            }))
            .child(if animate {
                div()
                    .size_full()
                    .with_animation(
                        ("welcome-blob", self.blob_step),
                        m3::SLOW_SPATIAL.animation(),
                        move |view, t| view.child(blob_canvas(t)),
                    )
                    .into_any_element()
            } else {
                blob_canvas(1.0).into_any_element()
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        icon("calculator", p.hero_text).size(px(if compact_h && !two_col {
                            28.
                        } else {
                            40.
                        })),
                    ),
            );

        let badge = div()
            .px_3()
            .py(px(3.))
            .rounded(m3::RADIUS_FULL)
            .bg(p.tertiary)
            .text_color(p.tertiary_text)
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .child(format!("v{}", env!("CARGO_PKG_VERSION")));

        // Orion Store `WELCOME_POINTS` equivalent: segmented M3 list tiles with TonalIcon leading circles.
        let highlights = [
            (
                "calculator",
                "Exact 28-digit math & 8 workspaces",
                "Standard, scientific, math notes, graphing, units, dates, and currency.",
                p.hero,
                p.hero_text,
            ),
            (
                "settings",
                "Live Material 3 Expressive colors",
                "Tonal Blue default, wallpaper sampling, custom hex, and dark or high-contrast.",
                p.selected,
                p.selected_text,
            ),
            (
                "convert",
                "Keyboard-first & Windows launcher",
                "Delete for CE, F9 for +/-, Up/Down history recall, and optional AppKey 18.",
                p.tertiary,
                p.tertiary_text,
            ),
        ];
        let feature_list =
            column()
                .w_full()
                .gap(px(3.))
                .children(highlights.into_iter().enumerate().map(
                    |(i, (glyph, title, desc, circle_bg, circle_fg))| {
                        m3::tile_corners(
                            row()
                                .w_full()
                                .bg(p.panel)
                                .px_3()
                                .py(px(10.))
                                .gap_3()
                                .child(
                                    div()
                                        .size(px(36.))
                                        .flex_shrink_0()
                                        .rounded(m3::RADIUS_FULL)
                                        .bg(circle_bg)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(icon(glyph, circle_fg).size(px(17.))),
                                )
                                .child(
                                    column()
                                        .flex_1()
                                        .min_w_0()
                                        .gap(px(2.))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(self.tr(title)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(p.muted)
                                                .child(self.tr(desc)),
                                        ),
                                ),
                            m3::list_corners(i, 3),
                            false,
                        )
                        .when(p.high_contrast, |c| c.border_1().border_color(p.line))
                    },
                ));

        let appearance_index = if self.notebook.follow_system_theme {
            0
        } else if self.notebook.high_contrast {
            3
        } else if self.notebook.light {
            2
        } else {
            1
        };

        let theme_card = m3::tile_corners(
            column().bg(p.panel).p_3().gap_2(),
            m3::list_corners(0, 2),
            false,
        )
        .when(p.high_contrast, |c| c.border_1().border_color(p.line))
        .child(
            row()
                .gap_2()
                .child(
                    div()
                        .size(px(32.))
                        .flex_shrink_0()
                        .rounded(m3::RADIUS_FULL)
                        .bg(p.selected)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon("settings", p.selected_text).size(px(16.))),
                )
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(self.tr("Theme & Material colors")),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(p.muted)
                                .child(self.tr("Live Material 3 Expressive palette")),
                        ),
                ),
        )
        .child(
            row().gap(px(3.)).flex_wrap().children(
                ["System", "Dark", "Light", "High contrast"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, label)| {
                        let selected = i == appearance_index;
                        m3::tile_corners(
                            self.button(
                                ("welcome-appearance", i),
                                self.tr(label),
                                selected,
                                cx,
                                move |app, window, cx| {
                                    app.notebook.follow_system_theme = i == 0;
                                    app.notebook.light = i == 2;
                                    app.notebook.high_contrast = i == 3;
                                    app.update_palette(window, cx);
                                    app.trigger_theme_reveal();
                                    app.save();
                                },
                            )
                            .flex_1()
                            .min_w(px(64.))
                            .text_xs()
                            .py_1()
                            .debug_selector(move || format!("welcome-appearance-{i}")),
                            m3::row_corners(i, 4),
                            selected,
                        )
                    }),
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
                .map(|(i, (style, label))| {
                    let selected = self.notebook.color_style == style;
                    m3::tile_corners(
                        self.button(
                            ("welcome-style", i),
                            self.tr(label),
                            selected,
                            cx,
                            move |app, window, cx| {
                                app.notebook.color_style = style;
                                app.update_palette(window, cx);
                                app.trigger_theme_reveal();
                                app.save();
                            },
                        )
                        .flex_1()
                        .min_w(px(74.))
                        .text_xs()
                        .py_1(),
                        m3::row_corners(i, 3),
                        selected,
                    )
                }),
            ),
        )
        .child(
            row()
                .gap_2()
                .flex_wrap()
                .children(WELCOME_SWATCHES.into_iter().enumerate().map(|(i, seed)| {
                    let selected = self.notebook.color_seed.unwrap_or(DEFAULT_SEED) == seed;
                    let fg = if gpui_kit_material_color::Color::hex(seed).luminance() > 0.179 {
                        rgb(0x000000)
                    } else {
                        rgb(0xffffff)
                    };
                    self.control(
                        ("welcome-swatch", i),
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(selected, |d| d.child(icon("check", fg).size(px(14.)))),
                        selected,
                        cx,
                        move |app, window, cx| {
                            app.set_color_seed(seed, window, cx);
                            app.trigger_theme_reveal();
                        },
                    )
                    .size(px(28.))
                    .p_0()
                    .rounded(px(if selected { 9. } else { 14. }))
                    .bg(rgb(seed))
                    .border_color(if selected { p.text } else { rgb(seed) })
                    .text_color(fg)
                    .debug_selector(move || format!("welcome-swatch-{i}"))
                }))
                .when(cfg!(windows), |r| {
                    r.child(
                        self.button(
                            "welcome-wallpaper",
                            self.tr("Wallpaper"),
                            false,
                            cx,
                            |app, window, cx| app.choose_wallpaper(true, window, cx),
                        )
                        .text_xs()
                        .min_h(px(28.))
                        .py_1(),
                    )
                })
                .child(
                    self.button(
                        "welcome-more-colors",
                        self.tr("More colors"),
                        false,
                        cx,
                        |app, window, cx| {
                            app.show_welcome = false;
                            app.notebook.welcome_seen = true;
                            app.panel = Panel::Workspace;
                            app.open_panel(Panel::Settings, window, cx);
                            app.save();
                        },
                    )
                    .text_xs()
                    .min_h(px(28.))
                    .py_1(),
                ),
        );

        let key_status = if cfg!(windows) {
            if self.key_probe.hid_calculator_key {
                self.tr("Dedicated HID Calculator key detected on your keyboard.")
            } else if self.key_probe.keyboard_present() {
                self.tr("Calculator key ready via Windows keyboard driver (AppKey 18).")
            } else {
                self.tr("No keyboard device reported; Windows AppKey 18 supported.")
            }
        } else {
            self.tr("Calculator-key assignment is available on Windows.")
        };

        let key_card = m3::tile_corners(
            column().bg(p.panel).p_3().gap_2(),
            m3::list_corners(1, 2),
            false,
        )
        .when(p.high_contrast, |c| c.border_1().border_color(p.line))
        .child(
            row()
                .gap_2()
                .child(
                    div()
                        .size(px(32.))
                        .flex_shrink_0()
                        .rounded(m3::RADIUS_FULL)
                        .bg(
                            if self.key_probe.keyboard_present() || self.key_probe.assigned_to_us {
                                p.hero
                            } else {
                                p.key
                            },
                        )
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            icon(
                                "calculator",
                                if self.key_probe.keyboard_present()
                                    || self.key_probe.assigned_to_us
                                {
                                    p.hero_text
                                } else {
                                    p.muted
                                },
                            )
                            .size(px(16.)),
                        ),
                )
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(self.tr("Calculator key")),
                        )
                        .child(div().text_xs().text_color(p.muted).child(key_status)),
                ),
        )
        .when(cfg!(windows), |card| {
            let mapping_summary = if self.key_probe.assigned_to_us {
                self.tr("Currently assigned to calculator-rs.")
            } else if let Some(target) = &self.key_probe.existing_mapping {
                format!("{}: {target}", self.tr("Currently mapped to"))
            } else {
                self.tr("Currently using Windows default (Calculator).")
            };
            card.child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .text_xs()
                    .text_color(p.muted)
                    .child(mapping_summary),
            )
            .child(
                row()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        self.button(
                            "welcome-assign-calc-key",
                            if self.key_probe.assigned_to_us {
                                self.tr("Assigned to calculator-rs")
                            } else {
                                self.tr("Use calculator-rs")
                            },
                            self.key_probe.assigned_to_us,
                            cx,
                            |app, _, _| match super::key_binding::set(true) {
                                Ok(()) => {
                                    app.key_probe = super::key_binding::probe();
                                    app.notice = Some(app.tr("Calculator key assigned."));
                                }
                                Err(error) => app.notice = Some(error),
                            },
                        )
                        .text_xs()
                        .py_1(),
                    )
                    .when(self.key_probe.can_restore, |r| {
                        r.child(
                            self.button(
                                "welcome-restore-calc-key",
                                self.tr("Restore previous app"),
                                false,
                                cx,
                                |app, _, _| match super::key_binding::set(false) {
                                    Ok(()) => {
                                        app.key_probe = super::key_binding::probe();
                                        app.notice = Some(
                                            app.tr("Previous calculator key assignment restored."),
                                        );
                                    }
                                    Err(error) => app.notice = Some(error),
                                },
                            )
                            .text_xs()
                            .py_1(),
                        )
                    })
                    .child(
                        self.button(
                            "welcome-recheck-calc-key",
                            self.tr("Re-check"),
                            false,
                            cx,
                            |app, _, _| {
                                app.key_probe = super::key_binding::probe();
                            },
                        )
                        .text_xs()
                        .py_1(),
                    ),
            )
        });

        let size_tip = self.tr(if narrow { "Expand" } else { "Compact" });
        let top_bar = row()
            .w_full()
            .flex_wrap()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.muted)
                    .child("CALCULATOR-RS · MATERIAL 3 EXPRESSIVE"),
            )
            .child(
                self.control(
                    "welcome-window-size",
                    icon(if narrow { "expand" } else { "compact" }, p.text).size(px(15.)),
                    false,
                    cx,
                    move |_, window, _| {
                        window.resize(if narrow {
                            size(px(1200.), px(810.))
                        } else {
                            size(px(440.), px(720.))
                        });
                    },
                )
                .flex_shrink_0()
                .px_2()
                .py_1()
                .tooltip(move |window, cx| {
                    gpui_component::tooltip::Tooltip::new(size_tip.clone()).build(window, cx)
                }),
            );

        let intro_header = column()
            .w_full()
            .items_center()
            .gap(px(if compact_h && !two_col { 6. } else { 10. }))
            .child(
                column()
                    .items_center()
                    .child(hero_blob)
                    .child(div().mt(px(-10.)).child(badge)),
            )
            .child(
                self.reveal_item(
                    0,
                    div()
                        .text_size(rems(if compact_h && !two_col { 1.35 } else { 1.75 }))
                        .font_weight(FontWeight::BOLD)
                        .text_center()
                        .child(self.tr("Welcome to calculator-rs")),
                ),
            )
            .child(
                self.reveal_item(
                    1,
                    div()
                        .text_xs()
                        .text_color(p.muted)
                        .text_center()
                        .child(self.tr("Personalize your colors and check your keyboard's calculator key before you start.")),
                ),
            );

        let highlights_block = self.reveal_item(
            2,
            column()
                .w_full()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.accent)
                        .px_1()
                        .child(self.tr("What you get").to_uppercase()),
                )
                .child(feature_list),
        );

        let setup_cards = || {
            column()
                .w_full()
                .gap(px(3.))
                .child(theme_card)
                .child(key_card)
        };

        let body = column()
            .w_full()
            .max_w(px(if two_col { 920. } else { 540. }))
            .mx_auto()
            .gap(px(if compact_h { 8. } else { 14. }))
            .child(top_bar)
            .child(if two_col {
                row()
                    .w_full()
                    .items_start()
                    .gap_5()
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap_4()
                            .child(intro_header)
                            .child(highlights_block),
                    )
                    .child(self.reveal_item(3, setup_cards().flex_1().min_w_0()))
                    .into_any_element()
            } else {
                column()
                    .w_full()
                    .gap_3()
                    .child(intro_header)
                    .child(self.reveal_item(3, setup_cards()))
                    .child(highlights_block)
                    .into_any_element()
            });

        let cta_bar = row()
            .w_full()
            .max_w(px(if two_col { 920. } else { 540. }))
            .mx_auto()
            .flex_wrap()
            .gap_2()
            .pt_2()
            .child(
                self.button(
                    "welcome-start",
                    self.tr("Start calculating"),
                    true,
                    cx,
                    |app, window, cx| app.finish_welcome(window, cx),
                )
                .flex_1()
                .min_w(px(160.))
                .min_h(px(44.))
                .py_2()
                .rounded(m3::RADIUS_FULL)
                .bg(p.accent)
                .border_color(p.accent)
                .text_color(p.accent_text)
                .font_weight(FontWeight::SEMIBOLD)
                .debug_selector(|| "welcome-start".into()),
            )
            .child(
                self.button(
                    "welcome-skip",
                    self.tr("Skip"),
                    false,
                    cx,
                    |app, window, cx| app.finish_welcome(window, cx),
                )
                .flex_shrink_0()
                .min_h(px(44.))
                .py_2()
                .rounded(m3::RADIUS_FULL),
            );

        column()
            .size_full()
            .px_4()
            .py_3()
            .gap_2()
            .child(
                super::theme::contain_scroll(
                    div()
                        .id("welcome-scroll")
                        .size_full()
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(body),
                )
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .w_full(),
            )
            .child(cta_bar)
            .into_any_element()
    }
}
