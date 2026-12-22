use super::{
    app::{Calc, Panel},
    m3,
    theme::{column, icon, row},
};
use calculator_rs::updater::{self, AutoUpdate, UpdatePlan};
use gpui::prelude::*;
use gpui::{
    Animation, AnimationExt, App, Context, Div, FontWeight, IntoElement, RenderImage, Window,
    canvas, div, img, px, rems,
};

pub(super) enum Update {
    Idle,
    Checking,
    Current,
    Available(Box<UpdatePlan>),
    Installing,
    Installed,
    RolledBack(String),
    Failed(String),
}

enum Job {
    Check { automatic: bool },
    Install(Box<UpdatePlan>),
    Rollback,
}

impl Calc {
    fn update_modes(&self, cx: &mut Context<Self>) -> Div {
        row().gap_2().flex_wrap().children(
            [
                (AutoUpdate::Off, "Off"),
                (AutoUpdate::Notify, "Notify me"),
                (AutoUpdate::Install, "Install automatically"),
            ]
            .map(|(mode, label)| {
                self.button(
                    label,
                    self.tr(label),
                    self.notebook.update_prompted && self.notebook.auto_update == mode,
                    cx,
                    move |app, window, cx| {
                        app.notebook.update_prompted = true;
                        app.notebook.auto_update = mode;
                        app.save();
                        app.auto_update(window, cx);
                    },
                )
            }),
        )
    }

    #[expect(dead_code, reason = "retained for disabled self-updater UI")]
    pub fn update_banner(&self, cx: &mut Context<Self>) -> Option<Div> {
        let p = self.palette;
        if self.isolated || self.panel == Panel::Updates {
            return None;
        }
        if !self.notebook.update_prompted {
            return Some(
                column()
                    .gap_2()
                    .px_4()
                    .py_2()
                    .border_b_1()
                    .border_color(p.line)
                    .child(p.label(self.tr("Keep calculator-rs up to date automatically?")))
                    .child(self.update_modes(cx)),
            );
        }
        let (message, action, restart) = match &self.update {
            Update::Available(plan) => (
                self.tr(format!("calculator-rs update available: {}", plan.version)),
                "Details",
                false,
            ),
            Update::Installed => (
                self.tr("Update installed. Restart calculator-rs to use it."),
                "Restart",
                true,
            ),
            Update::RolledBack(version) => (
                format!("{} · {version}", self.tr("Rollback ready")),
                "Restart",
                true,
            ),
            _ => return None,
        };
        Some(
            row()
                .gap_2()
                .px_4()
                .py_2()
                .bg(p.selected)
                .child(div().flex_1().child(message))
                .child(self.button(
                    "update-banner",
                    self.tr(action),
                    true,
                    cx,
                    move |app, window, cx| {
                        if restart {
                            app.restart(cx);
                        } else {
                            app.open_panel(Panel::Updates, window, cx);
                        }
                    },
                )),
        )
    }

    pub fn updates(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette;
        let status = match &self.update {
            Update::Idle => None,
            Update::Checking => Some(self.tr("Checking…")),
            Update::Current => Some(self.tr("You are using the latest version.")),
            Update::Available(plan) => {
                Some(format!("{} → {}", env!("CARGO_PKG_VERSION"), plan.version))
            }
            Update::Installing => Some(self.tr("Downloading and verifying…")),
            Update::Installed => {
                Some(self.tr("Update installed. Restart calculator-rs to use it."))
            }
            Update::RolledBack(version) => {
                Some(format!("{} · {version}", self.tr("Rollback ready")))
            }
            Update::Failed(error) => Some(self.tr(error)),
        };
        let can_check = matches!(
            self.update,
            Update::Idle | Update::Current | Update::Failed(_) | Update::Available(_)
        );
        let can_rollback = can_check && self.rollback_ready.unwrap_or(false);

        let animate = !self.isolated && !self.reduced_motion;
        let halo_color = p.hero;
        let frames = self.author_avatar.as_ref().map(std::sync::Arc::clone);
        let paint_pfp =
            move |phase: f32,
                  has_avatar: bool,
                  frames_opt: Option<&[std::sync::Arc<RenderImage>]>| {
                let (from, to, t) = m3::morph_shape_at(phase);
                let rot = phase * std::f32::consts::TAU * 0.5;
                let outer = canvas(
                    |_, _, _| {},
                    move |bounds, (), window, _| {
                        m3::paint_morph_blob(bounds, from, to, t, rot, halo_color, window);
                    },
                )
                .absolute()
                .inset_0()
                .size_full();
                let mut slot = div()
                    .size(px(112.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .relative()
                    .child(outer);
                if has_avatar
                    && let Some(frames_list) = frames_opt
                    && !frames_list.is_empty()
                {
                    let idx = ((phase.rem_euclid(1.0) * frames_list.len() as f32) as usize)
                        % frames_list.len();
                    slot = slot.child(
                        img(std::sync::Arc::clone(&frames_list[idx]))
                            .relative()
                            .size(px(94.)),
                    );
                } else {
                    slot = slot.child(
                        div()
                            .relative()
                            .text_size(rems(1.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.hero_text)
                            .child("DG"),
                    );
                }
                slot
            };

        let pfp_spinner = div()
            .id("about-author-pfp")
            .cursor_pointer()
            .size(px(112.))
            .flex_shrink_0()
            .on_click(cx.listener(|app, _, _, cx| {
                if !app.isolated && !app.avatar_fetching {
                    app.fetch_author_avatar(cx);
                    app.notice = Some(app.tr("Refreshing profile photo…"));
                    cx.notify();
                }
            }))
            .child(if animate {
                div()
                    .size(px(112.))
                    .with_animation(
                        "about-pfp-morph",
                        Animation::new(std::time::Duration::from_secs(7)).repeat(),
                        move |view, t| {
                            view.child(paint_pfp(t, frames.is_some(), frames.as_deref()))
                        },
                    )
                    .into_any_element()
            } else {
                paint_pfp(0.0, frames.is_some(), frames.as_deref()).into_any_element()
            });

        let author_links = row()
            .gap_2()
            .flex_wrap()
            .child(
                self.control(
                    "about-github",
                    row()
                        .gap_2()
                        .child(icon("github", p.selected_text).size(px(15.)))
                        .child(self.tr("GitHub")),
                    true,
                    cx,
                    |_, _, cx| cx.open_url("https://github.com/darshan-gowdaa"),
                )
                .text_xs()
                .rounded(m3::RADIUS_FULL),
            )
            .child(
                self.control(
                    "about-source",
                    row()
                        .gap_2()
                        .child(icon("code", p.text).size(px(15.)))
                        .child(self.tr("Source code")),
                    false,
                    cx,
                    |_, _, cx| cx.open_url("https://github.com/darshan-gowdaa/Calculator-rs"),
                )
                .text_xs()
                .rounded(m3::RADIUS_FULL),
            )
            .child(
                self.control(
                    "about-website",
                    row()
                        .gap_2()
                        .child(icon("globe", p.text).size(px(15.)))
                        .child(self.tr("Website")),
                    false,
                    cx,
                    |_, _, cx| cx.open_url("https://www.darshan-gowdaa.tech/"),
                )
                .text_xs()
                .rounded(m3::RADIUS_FULL),
            )
            .child(
                self.button(
                    "about-welcome",
                    self.tr("Show welcome screen"),
                    false,
                    cx,
                    |app, window, cx| app.open_welcome(window, cx),
                )
                .text_xs()
                .rounded(m3::RADIUS_FULL),
            );

        let author_card = p
            .card()
            .p_5()
            .gap_4()
            .child(
                row().gap_4().flex_wrap().child(pfp_spinner).child(
                    column()
                        .flex_1()
                        .min_w(px(150.))
                        .gap_1()
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::BOLD)
                                .child("Darshan Gowda G S"),
                        )
                        .child(p.label("@darshan-gowdaa").min_w_0().overflow_hidden())
                        .child(
                            p.label("https://www.darshan-gowdaa.tech/")
                                .min_w_0()
                                .overflow_hidden(),
                        )
                        .child(div().text_sm().text_color(p.muted).child(format!(
                            "calculator-rs {} · MIT License",
                            env!("CARGO_PKG_VERSION")
                        ))),
                ),
            )
            .child(author_links);

        column()
            .w_full()
            .max_w(px(680.))
            .gap_4()
            .child(self.title("About"))
            .child(author_card)
            .child(
                p.card()
                    .p_4()
                    .gap_3()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.tr("Updates")),
                    )
                    .child(p.label(self.tr("Connects to GitHub only for update checks you request or enable. Your calculations are never sent.")))
                    .child(
                        row()
                            .gap_2()
                            .flex_wrap()
                            .child(
                                self.button(
                                    "release-page",
                                    self.tr("Releases"),
                                    false,
                                    cx,
                                    |_, _, cx| {
                                        cx.open_url("https://github.com/darshan-gowdaa/Calculator-rs/releases")
                                    },
                                ),
                            )
                            .when(updater::PLATFORM_ASSET.is_some() && updater::REPOSITORY != "unconfigured/calculator-rs", |r| {
                                r.when(can_check, |r| {
                                    r.child(self.button(
                                        "check-updates",
                                        self.tr("Check for updates"),
                                        true,
                                        cx,
                                        |app, window, cx| {
                                            app.update_job(Job::Check { automatic: false }, window, cx);
                                        },
                                    ))
                                })
                            })
                            .when_some(
                                if let Update::Available(plan) = &self.update {
                                    Some(plan.clone())
                                } else {
                                    None
                                },
                                |r, plan| {
                                    let url = format!("{}/tag/{}", updater::RELEASES_URL, plan.tag);
                                    r.child(self.button(
                                        "install-update",
                                        self.tr("Install update"),
                                        true,
                                        cx,
                                        move |app, window, cx| {
                                            app.update_job(
                                                Job::Install(plan.clone()),
                                                window,
                                                cx,
                                            );
                                        },
                                    ))
                                    .child(self.button(
                                        "release-notes",
                                        self.tr("Release notes"),
                                        false,
                                        cx,
                                        move |_, _, cx| cx.open_url(&url),
                                    ))
                                },
                            )
                            .when(can_rollback, |r| {
                                r.child(self.button(
                                    "rollback",
                                    self.tr("Restore previous version"),
                                    false,
                                    cx,
                                    |app, window, cx| {
                                        app.update_job(Job::Rollback, window, cx);
                                    },
                                ))
                            })
                            .when(matches!(self.update, Update::Installed | Update::RolledBack(_)), |r| {
                                r.child(self.button(
                                    "restart",
                                    self.tr("Restart"),
                                    true,
                                    cx,
                                    |app, _, cx| app.restart(cx),
                                ))
                            }),
                    )
                    .when_some(status, |c, text| {
                        c.child(
                            div()
                                .text_color(if matches!(self.update, Update::Failed(_)) {
                                    p.danger
                                } else {
                                    p.accent
                                })
                                .child(text),
                        )
                    })
                    .when(updater::REPOSITORY != "unconfigured/calculator-rs", |c| {
                        c.child(p.label(self.tr("Automatic updates")))
                            .child(self.update_modes(cx))
                            .child(p.label(self.tr("Checks at most once a day while calculator-rs is open. Updates are verified before installation and take effect after a restart.")))
                    }),
            )
    }

    pub fn auto_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = super::unix_now();
        if self.isolated
            || updater::PLATFORM_ASSET.is_none()
            || !matches!(
                self.update,
                Update::Idle | Update::Current | Update::Failed(_)
            )
            || !updater::auto_check_due(
                self.notebook.auto_update,
                self.notebook.last_update_check,
                now,
            )
        {
            return;
        }
        self.notebook.last_update_check = now;
        self.save();
        self.update_job(Job::Check { automatic: true }, window, cx);
    }

    fn update_job(&mut self, job: Job, window: &mut Window, cx: &mut Context<Self>) {
        enum Outcome {
            Checked(Option<Box<UpdatePlan>>, bool),
            Installed,
            RolledBack(String),
        }
        if matches!(
            self.update,
            Update::Checking | Update::Installing | Update::Installed | Update::RolledBack(_)
        ) {
            return;
        }
        self.update = if matches!(job, Job::Check { .. }) {
            Update::Checking
        } else {
            Update::Installing
        };
        let task = cx.background_executor().spawn(async move {
            match job {
                Job::Check { automatic } => {
                    updater::check().map(|plan| Outcome::Checked(plan.map(Box::new), automatic))
                }
                Job::Install(plan) => updater::install(&plan).map(|()| Outcome::Installed),
                Job::Rollback => updater::rollback().map(Outcome::RolledBack),
            }
        });
        cx.spawn_in(window, async move |this, cx| {
            let outcome = task.await;
            let _ = this.update_in(cx, |app, window, cx| {
                app.update = match outcome {
                    Ok(Outcome::Checked(_, true))
                        if app.notebook.auto_update == AutoUpdate::Off =>
                    {
                        Update::Idle
                    }
                    Ok(Outcome::Checked(Some(plan), automatic)) => {
                        app.update = Update::Current;
                        if automatic && app.notebook.auto_update == AutoUpdate::Install {
                            app.update_job(Job::Install(plan), window, cx);
                            cx.notify();
                            return;
                        }
                        Update::Available(plan)
                    }
                    Ok(Outcome::Checked(None, _)) => Update::Current,
                    Ok(Outcome::Installed) => Update::Installed,
                    Ok(Outcome::RolledBack(version)) => Update::RolledBack(version),
                    Err(error) => Update::Failed(error),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn restart(&mut self, cx: &mut App) {
        self.save();
        crate::RESTART.store(true, std::sync::atomic::Ordering::SeqCst);
        cx.quit();
    }
}
