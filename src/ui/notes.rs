use super::{
    app::Calc,
    theme::{column, row},
};
use calculator_rs::{
    model::Notebook,
    notes::{self, Line, Rates},
};
use gpui::prelude::*;
use gpui::{
    AnyElement, ClipboardItem, Context, Entity, FontWeight, IntoElement, Pixels, ScrollHandle,
    Task, Window, div, point, px, relative, rems,
};
use gpui_component::{
    input::{InputEvent, InputState},
    tooltip::Tooltip,
};
use std::{collections::BTreeMap, time::Duration};

#[derive(Clone)]
struct SheetCache {
    key: (
        usize,
        String,
        calculator_rs::engine::Angle,
        calculator_rs::i18n::Language,
        calculator_rs::numfmt::NumberStyle,
        u64,
    ),
    lines: std::rc::Rc<[Line]>,
    running_sum: Option<(String, String)>,
}

pub(super) struct Editor {
    pub input: Option<Entity<InputState>>,
    scroll: ScrollHandle,
    cursor: usize,
    // Pages are append-only. Retain the native edit history only for visited pages.
    inactive: BTreeMap<usize, (Entity<InputState>, ScrollHandle)>,
    pub(super) rates: Rates,
    pub(super) refresh: Option<Task<()>>,
    sheet_cache: std::cell::RefCell<Option<SheetCache>>,
}

impl Editor {
    pub fn new(book: &mut Notebook, demo: bool) -> Self {
        if demo {
            *book.notes.current() = format!(
                "{}\n500 usd to try\n\nnights = 4\nhotel = nights * 85\nhotel + 10%\n\n120 km to mi",
                book.language.text("Trip budget")
            );
        }
        Self {
            input: None,
            scroll: ScrollHandle::new(),
            cursor: 0,
            inactive: BTreeMap::new(),
            rates: Rates::load(book.notes.cached_rates.as_deref()),
            refresh: None,
            sheet_cache: std::cell::RefCell::new(None),
        }
    }

    pub fn ensure_input(
        &mut self,
        book: &mut Notebook,
        window: &mut Window,
        cx: &mut Context<Calc>,
    ) -> &Entity<InputState> {
        self.input
            .get_or_insert_with(|| Self::input(book, window, cx))
    }

    pub fn unload(&mut self) {
        self.input = None;
        self.cursor = 0;
        self.inactive.clear();
        self.sheet_cache.borrow_mut().take();
    }

    fn input(
        book: &mut Notebook,
        window: &mut Window,
        cx: &mut Context<Calc>,
    ) -> Entity<InputState> {
        let text = book.notes.current().clone();
        let page = book.notes.active;
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .soft_wrap(false)
                .default_value(text)
                .placeholder("500 usd to try")
        });
        cx.subscribe(&input, move |app, input, event, cx| {
            if matches!(event, InputEvent::Change)
                && let Some(text) = app.notebook.notes.texts.get_mut(page)
            {
                *text = input.read(cx).value().to_string();
                app.schedule_save(cx);
                cx.notify();
            }
        })
        .detach();
        cx.observe(&input, |app, input, cx| {
            let cursor = input.read(cx).cursor();
            if app.notes.input.as_ref() != Some(&input) || app.notes.cursor == cursor {
                return;
            }
            app.notes.cursor = cursor;
            let line = input.read(cx).cursor_position().line;
            let height = line_height(&app.notebook);
            let scroll = &app.notes.scroll;
            let top = height * line as f32;
            let bottom = top + height;
            let visible = scroll.bounds().size.height;
            let offset = -scroll.offset().y;
            if visible > height && (top < offset || bottom > offset + visible) {
                scroll.set_offset(point(px(0.), -top.min((bottom - visible).max(offset))));
            }
            cx.notify();
        })
        .detach();
        input
    }
}

fn line_height(book: &Notebook) -> Pixels {
    px((30. * book.zoom()).round())
}

// One fixed-origin, bounded request. Neither amounts nor note contents leave the app.
fn fetch_rates() -> Option<(String, Rates)> {
    let config = calculator_rs::updater::http_config(Duration::from_secs(12), 0);
    let json = ureq::Agent::new_with_config(config)
        .get("https://api.frankfurter.dev/v1/latest")
        .call()
        .ok()?
        .body_mut()
        .with_config()
        .limit(32 * 1024)
        .read_to_string()
        .ok()?;
    let rates = Rates::parse(&json)?;
    Some((json, rates))
}

impl Calc {
    pub(super) fn refresh_rates_on_launch(&mut self, cx: &mut Context<Self>) {
        if self.isolated || self.notes.refresh.is_some() {
            return;
        }
        self.request_rates_inner(true, cx, fetch_rates);
    }

    #[cfg(test)]
    pub(super) fn request_rates(
        &mut self,
        cx: &mut Context<Self>,
        fetch: impl FnOnce() -> Option<(String, Rates)> + Send + 'static,
    ) {
        self.request_rates_inner(false, cx, fetch);
    }

    fn request_rates_inner(
        &mut self,
        silent: bool,
        cx: &mut Context<Self>,
        fetch: impl FnOnce() -> Option<(String, Rates)> + Send + 'static,
    ) {
        let request = cx.background_executor().spawn(async move { fetch() });
        self.notes.refresh = Some(cx.spawn(async move |this, cx| {
            let result = request.await;
            let _ = this.update(cx, |app, cx| {
                app.notes.refresh = None;
                if let Some((json, rates)) =
                    result.filter(|(_, r)| r.date() >= app.notes.rates.date())
                {
                    app.notes.rates = rates;
                    app.notebook.notes.cached_rates = Some(json);
                    app.vars_revision = app.vars_revision.wrapping_add(1);
                    app.save();
                } else if !silent {
                    app.notice = Some(app.tr("Could not refresh rates. Previous rates kept."));
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn note_page(&mut self, page: usize, window: &mut Window, cx: &mut Context<Self>) {
        let active = {
            let editor = &mut self.notes;
            if editor.input.is_none() {
                editor.ensure_input(&mut self.notebook, window, cx);
            }
            editor
                .input
                .clone()
                .expect("notes input ensured before switching pages")
        };
        let pages = &mut self.notebook.notes;
        let previous = pages.active;
        if page == pages.texts.len() {
            pages.add();
        } else if page < pages.texts.len() {
            pages.active = page;
        } else {
            return;
        }
        if page != previous {
            let editor = &mut self.notes;
            editor
                .inactive
                .insert(previous, (active, editor.scroll.clone()));
            let (next_input, next_scroll) = editor.inactive.remove(&page).unwrap_or_else(|| {
                (
                    Editor::input(&mut self.notebook, window, cx),
                    ScrollHandle::new(),
                )
            });
            editor.cursor = next_input.read(cx).cursor();
            editor.input = Some(next_input);
            editor.scroll = next_scroll;
        }
        if let Some(input) = &self.notes.input {
            input.update(cx, |input, cx| input.focus(window, cx));
        }
        self.save();
        cx.notify();
    }

    pub fn math_notes(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette;
        let pages = &self.notebook.notes;
        let count = pages.texts.len();
        let index = pages.active;
        let header = row()
            .flex_wrap()
            .gap_2()
            .justify_between()
            .child(self.title("Math notes"))
            .child(
                row()
                    .flex_wrap()
                    .gap_2()
                    .when(count > 1, |r| {
                        let tip = self.tr("Previous page");
                        r.child(
                            self.button("notes-prev", "←", false, cx, move |app, w, cx| {
                                app.note_page(if index == 0 { count - 1 } else { index - 1 }, w, cx)
                            })
                            .rounded(super::m3::RADIUS_FULL)
                            .debug_selector(|| "notes-prev".into())
                            .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx)),
                        )
                    })
                    .child(div().text_sm().child(format!(
                        "{} {} / {}",
                        self.tr("Page"),
                        index + 1,
                        count
                    )))
                    .when(count > 1, |r| {
                        let tip = self.tr("Next page");
                        r.child(
                            self.button("notes-next", "→", false, cx, move |app, w, cx| {
                                app.note_page((index + 1) % count, w, cx)
                            })
                            .rounded(super::m3::RADIUS_FULL)
                            .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx)),
                        )
                    })
                    .child(
                        self.button(
                            "notes-new",
                            self.tr("+ New page"),
                            false,
                            cx,
                            move |app, w, cx| app.note_page(count, w, cx),
                        )
                        .rounded(super::m3::RADIUS_FULL)
                        .bg(p.text)
                        .text_color(p.panel)
                        .debug_selector(|| "notes-new".into()),
                    ),
            );
        let Some(notes_input) = &self.notes.input else {
            return div().into_any_element();
        };
        let text = pages.texts.get(index).map_or("", String::as_str);
        let cached_matches = self.notes.sheet_cache.borrow().as_ref().is_some_and(|c| {
            c.key.0 == index
                && c.key.1 == text
                && c.key.2 == self.notebook.angle
                && c.key.3 == self.notebook.language
                && c.key.4 == self.notebook.numbers
                && c.key.5 == self.vars_revision
        });
        let (results, running_sum) = if cached_matches {
            let guard = self.notes.sheet_cache.borrow();
            let c = guard.as_ref().expect("checked cached_matches");
            (std::rc::Rc::clone(&c.lines), c.running_sum.clone())
        } else {
            let evaluated = notes::evaluate(text, &self.notebook, &self.notes.rates);
            let running_sum = {
                let mut sum = Some(rust_decimal::Decimal::ZERO);
                let mut count = 0usize;
                let mut clean = String::with_capacity(32);
                for line in &evaluated {
                    if let Line::Result(raw) = line {
                        clean.clear();
                        for ch in raw.chars() {
                            match ch {
                                '\u{A0}' | '≈' | ' ' => {}
                                ',' => clean.push('.'),
                                _ => clean.push(ch),
                            }
                        }
                        if let Ok(num) = clean.parse::<rust_decimal::Decimal>() {
                            sum = sum.and_then(|s| s.checked_add(num));
                            count += 1;
                        }
                    }
                }
                sum.filter(|_| count >= 2).map(|sum| {
                    let raw = sum.normalize().to_string();
                    (self.notebook.show(&raw), self.notebook.copy_text(&raw))
                })
            };
            let lines: std::rc::Rc<[Line]> = evaluated.into();
            *self.notes.sheet_cache.borrow_mut() = Some(SheetCache {
                key: (
                    index,
                    text.to_owned(),
                    self.notebook.angle,
                    self.notebook.language,
                    self.notebook.numbers,
                    self.vars_revision,
                ),
                lines: std::rc::Rc::clone(&lines),
                running_sum: running_sum.clone(),
            });
            (lines, running_sum)
        };
        let cursor = notes_input.read(cx).cursor_position().line as usize;
        let line = line_height(&self.notebook);
        let mono = if cfg!(windows) {
            "Consolas"
        } else if cfg!(target_os = "macos") {
            "Menlo"
        } else {
            "monospace"
        };
        let gutter = column()
            .w(rems(2.3))
            .min_w(px(30.))
            .flex_shrink_0()
            .pr_2()
            .text_right()
            .text_sm()
            .font_family(mono)
            .text_color(p.muted)
            .children((0..results.len()).map(|i| {
                div()
                    .h(line)
                    .line_height(line)
                    .when(cursor == i, |d| {
                        d.text_color(p.accent).font_weight(FontWeight::BOLD)
                    })
                    .child((i + 1).to_string())
            }));
        let answers = column()
            .w(relative(if self.narrow_layout { 0.40 } else { 0.36 }))
            .max_w(rems(24.))
            .min_w(px(104.))
            .flex_shrink_0()
            .overflow_hidden()
            .bg(p.bg)
            .border_l_1()
            .border_color(p.line)
            .font_family(mono)
            .when(self.narrow_layout, |c| c.text_sm())
            .children(results.iter().enumerate().map(|(i, result)| {
                let (color, value): (_, gpui::SharedString) = match result {
                    Line::Note => (p.muted, gpui::SharedString::new_static("")),
                    Line::Result(value) => (p.accent, value.clone().into()),
                    Line::Error(message) => (p.danger, message.clone().into()),
                };
                let wide = value.chars().count() > 16;
                let tooltip_text = value.clone();
                div()
                    .id(("note-answer", i))
                    .debug_selector(move || format!("note-answer-{i}"))
                    .w_full()
                    .h(line)
                    .flex_shrink_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .when(!wide, |d| d.text_right())
                    .when(wide, |d| d.text_left())
                    .px_2()
                    .line_height(line)
                    .text_color(color)
                    .child(value)
                    .when(!tooltip_text.is_empty(), |d| {
                        d.tooltip(move |w, cx| Tooltip::new(tooltip_text.clone()).build(w, cx))
                    })
            }));
        // Let the sheet own vertical scrolling. The editor only scrolls horizontally;
        // neither a long expression nor a long answer can wrap onto the next line.
        let sheet = super::theme::contain_scroll(
            div()
                .id(("notes-sheet", index))
                .size_full()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&self.notes.scroll)
                .bg(p.key)
                .rounded(px(20.))
                .when(p.high_contrast, |sheet| {
                    sheet.border_1().border_color(p.line)
                })
                .child(
                    div()
                        .flex()
                        .w_full()
                        .min_h_full()
                        .h(line * text.split('\n').count() as f32)
                        .child(gutter)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .debug_selector(|| "notes-editor".into())
                                .child(
                                    self.field(notes_input)
                                        .w_full()
                                        .h_full()
                                        .py_0()
                                        .text_size(rems(1.))
                                        .line_height(line),
                                ),
                        )
                        .child(answers),
                ),
        )
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(120.))
        .w_full();
        let footer = row()
            .flex_wrap()
            .gap_2()
            .justify_between()
            .child(self.palette.label(if self.notes.refresh.is_some() {
                format!(
                    "Frankfurter  ·  {}  ·  {}",
                    self.notes.rates.date(),
                    self.tr("Updating…")
                )
            } else {
                format!("Frankfurter  ·  {}", self.notes.rates.date())
            }))
            .when_some(running_sum, |r, (shown, raw)| {
                r.child(
                    self.button(
                        "notes-sum",
                        format!("{}  {shown}", self.tr("Sum")),
                        false,
                        cx,
                        move |app, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(raw.clone()));
                            app.notice = Some(app.tr("Result copied"));
                        },
                    )
                    .max_w_full()
                    .overflow_hidden()
                    .rounded(super::m3::RADIUS_FULL)
                    .text_xs(),
                )
            });
        column()
            .h_full()
            .w_full()
            .gap_3()
            .child(header)
            .child(
                column()
                    .flex_1()
                    .min_h(px(180.))
                    .border_t_2()
                    .border_color(p.text)
                    .child(
                        row()
                            .flex_wrap()
                            .gap_2()
                            .bg(p.bg)
                            .text_color(p.muted)
                            .text_sm()
                            .px_3()
                            .py_2()
                            .justify_between()
                            .child(self.tr("Notes and calculations"))
                            .child(self.tr("Results")),
                    )
                    .child(sheet),
            )
            .child(footer)
            .into_any_element()
    }
}
