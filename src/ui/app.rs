use super::{
    storage::Storage,
    theme::{DEFAULT_SEED, Palette, column, icon, row},
};
use calculator_rs::{formulas, i18n::Language, model::Notebook, plot, programmer, units};
use gpui::prelude::*;
use gpui::{
    AnimationExt, App, Application, AssetSource, Bounds, Context, Div, ElementId, Entity,
    FocusHandle, FontWeight, IntoElement, KeyDownEvent, Pixels, Point, Render, RenderImage, Result,
    Rgba, SharedString, Size, Stateful, Task, TitlebarOptions, Window, WindowAppearance,
    WindowBounds, WindowOptions, div, px, rems, size,
};
use gpui_component::{
    Root, Theme,
    input::{Input, InputEvent, InputState},
};
use std::{path::PathBuf, time::Duration};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Page {
    Calculator,
    Converter,
    Programmer,
    Graph,
    Formulas,
    Notes,
    Dates,
    Currency,
}

impl Page {
    pub const ALL: [Self; 8] = [
        Self::Calculator,
        Self::Converter,
        Self::Programmer,
        Self::Graph,
        Self::Formulas,
        Self::Notes,
        Self::Dates,
        Self::Currency,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::Calculator => "calculator",
            Self::Converter => "converter",
            Self::Programmer => "programmer",
            Self::Graph => "graph",
            Self::Formulas => "formulas",
            Self::Notes => "notes",
            Self::Dates => "dates",
            Self::Currency => "currency",
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Calculator => "Calculate",
            Self::Converter => "Convert units",
            Self::Programmer => "Programmer",
            Self::Graph => "Plot a graph",
            Self::Formulas => "Formulas",
            Self::Notes => "Math notes",
            Self::Dates => "Date calculation",
            Self::Currency => "Currency",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Self::Calculator => "calculator",
            Self::Converter => "convert",
            Self::Programmer => "binary",
            Self::Graph => "graph",
            Self::Formulas => "formulas",
            Self::Notes => "notes",
            Self::Dates => "dates",
            Self::Currency => "currency",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Panel {
    Workspace,
    History,
    Settings,
    Help,
    Updates,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Field {
    Expression,
    Search,
    Convert,
    Integer,
    Operand,
    Plot(usize),
    FormulaSearch,
    Formula(usize),
    Draft,
    Color,
    Date,
}

pub(super) struct Calc {
    pub notebook: Notebook,
    pub notes: super::notes::Editor,
    storage: Option<Storage>,
    pub page: Page,
    pub panel: Panel,
    pub palette: Palette,
    pub focus: FocusHandle,
    pub expression: Entity<InputState>,
    pub search: Entity<InputState>,
    pub color_input: Option<Entity<InputState>>,
    pub date_inputs: Option<[Entity<InputState>; 5]>,
    pub currency: [String; 2],
    pub always_on_top: bool,
    #[cfg(windows)]
    themed_icons: Option<super::themed_icon::Icons>,
    #[cfg(windows)]
    icon_color: Option<u32>,
    pub motion_revision: usize,
    pub reduced_motion: bool,
    pub show_welcome: bool,
    pub welcome_revision: usize,
    pub blob_step: usize,
    pub key_probe: super::key_binding::CalcKeyProbe,
    key_probe_task: Option<Task<()>>,
    pub author_avatar: Option<std::sync::Arc<[std::sync::Arc<RenderImage>]>>,
    pub avatar_fetching: bool,
    avatar_task: Option<Task<()>>,
    pub rollback_ready: Option<bool>,
    pub vars_revision: u64,
    pub(super) preview_cache: std::cell::RefCell<Option<super::calculator::PreviewCache>>,
    pub(super) graph_cache: std::cell::RefCell<Option<super::graph::GraphCache>>,
    pub narrow_layout: bool,
    pub wide_layout: bool,
    pub key_flash: Option<(&'static str, usize)>,
    pub(super) key_flash_seq: usize,
    pub(super) key_flash_task: Option<Task<()>>,
    last_save_error: Option<String>,
    notice_timer: Option<String>,
    notice_task: Option<Task<()>>,
    save_task: Option<Task<()>>,
    pub convert: Option<Entity<InputState>>,
    pub integer: Option<Entity<InputState>>,
    pub operand: Option<Entity<InputState>>,
    pub plots: Option<[Entity<InputState>; 3]>,
    pub formula_search: Option<Entity<InputState>>,
    pub formula_category: Option<String>,
    pub formula_inputs: Vec<Entity<InputState>>,
    pub formula_values: std::collections::BTreeMap<String, Vec<String>>,
    pub draft_form: Option<super::formulas::DraftForm>,
    pub formula_id: String,
    pub committed: Option<String>,
    pub history_cursor: Option<usize>,
    pub history_draft: Option<String>,
    pub notice: Option<String>,
    pub converter: [usize; 3],
    pub unit_menu: Option<usize>,
    pub word: programmer::Word,
    pub radix: u32,
    pub op: programmer::Op,
    pub view: plot::Viewport,
    pub graph_bounds: std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
    pub graph_drag: Option<Point<Pixels>>,
    pub graph_hover: Option<(f64, f64)>,
    pub graph_hover_px: Option<Point<Pixels>>,
    pub scientific_second: bool,
    pub show_roots: bool,
    pub pending_history: Option<Vec<calculator_rs::model::Entry>>,
    pub file_busy: bool,
    pub update: super::about::Update,
    pub isolated: bool,
    pub shortcut_capture: Option<super::shortcuts::Command>,
    pub screenshot: Option<PathBuf>,
}

struct Assets;

fn minimum_window_size() -> Size<Pixels> {
    size(px(420.), px(650.))
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<std::borrow::Cow<'static, [u8]>>> {
        Ok(super::theme::icon_bytes(path).map(std::borrow::Cow::Borrowed))
    }
    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

#[cfg(windows)]
fn set_app_user_model_id() {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = std::ffi::OsStr::new("DarshanGowdaGS.calculator-rs.Desktop")
        .encode_wide()
        .chain(Some(0))
        .collect();
    // SAFETY: `wide` is NUL-terminated UTF-16 valid for the call.
    unsafe {
        let _ =
            windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
    }
}

pub(super) fn run(args: Vec<String>) -> Result<()> {
    #[cfg(windows)]
    set_app_user_model_id();
    let outcome = std::rc::Rc::new(std::cell::RefCell::new(Ok(())));
    let startup = std::rc::Rc::clone(&outcome);
    Application::new().with_assets(Assets).run(move |cx| {
        gpui_component::init(cx);
        if cx
            .text_system()
            .add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!(
                "../../assets/SpaceGrotesk.ttf"
            ))])
            .is_ok()
        {
            Theme::global_mut(cx).font_family = "Space Grotesk".into();
        }
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let expanded = args.iter().any(|s| s == "--expanded");
        let size = if expanded {
            size(px(1200.), px(810.))
        } else {
            size(px(440.), px(720.))
        };
        let bounds = Bounds::centered(None, size, cx);
        let result = cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("calculator-rs".into()),
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(minimum_window_size()),
                app_id: Some("calculator-rs".into()),
                ..Default::default()
            },
            move |window, cx| {
                let view = cx.new(|cx| Calc::new(&args, window, cx));
                let weak_view = view.downgrade();
                window.on_window_should_close(cx, move |_, cx| {
                    let _ = weak_view.update(cx, |app, _| app.save());
                    true
                });
                cx.new(|cx| Root::new(view, window, cx))
            },
        );
        match result {
            Ok(_) => cx.activate(true),
            Err(error) => {
                *startup.borrow_mut() = Err(error);
                cx.quit();
            }
        }
    });
    outcome.replace(Ok(()))
}

impl Calc {
    fn new(args: &[String], window: &mut Window, cx: &mut Context<Self>) -> Self {
        let has = |flag: &str| args.iter().any(|arg| arg == flag);
        let arg = |flag: &str| {
            args.windows(2)
                .find(|pair| pair[0] == flag)
                .map(|pair| &pair[1])
        };
        let screenshot = arg("--screenshot").map(PathBuf::from);
        let isolated = screenshot.is_some() || has("--demo");
        let (storage, mut notebook, notice) = if isolated {
            (None, Notebook::default(), None)
        } else {
            match Storage::open() {
                Ok((store, book)) => (Some(store), book, None),
                Err(error) => (
                    None,
                    Notebook::default(),
                    Some(format!(
                        "{} {error}",
                        "Saved data could not be read. The original app.ron was kept."
                    )),
                ),
            }
        };
        if let Some(code) = arg("--lang").and_then(|code| Language::parse(code).ok()) {
            notebook.language = code;
        }
        if has("--light") || has("--high-contrast") {
            notebook.follow_system_theme = false;
            notebook.light = has("--light");
            notebook.high_contrast = has("--high-contrast");
        }
        let mut committed = None;
        if has("--demo") {
            for expr in [
                "1280 * 0.18",
                "sqrt(144) + 8^2",
                "100 + 20%",
                "(2400 + 1800) * 1.2",
            ] {
                let _ = notebook.calculate(expr);
                committed = Some(expr.to_owned());
            }
            if let Some(first) = notebook.entries.first_mut() {
                first.pinned = true;
            }
        }
        let page = Page::ALL
            .into_iter()
            .find(|p| has(&format!("--{}", p.key())))
            .or_else(|| {
                Page::ALL
                    .into_iter()
                    .find(|p| p.key() == notebook.workspace)
            })
            .unwrap_or(Page::Calculator);
        let converter = notebook
            .converter
            .filter(|[cat, from, to]| {
                units::CATEGORIES
                    .get(*cat)
                    .is_some_and(|c| *from < c.units.len() && *to < c.units.len())
            })
            .unwrap_or([0, 0, 1]);
        let word = programmer::Word {
            bits: notebook
                .programmer_bits
                .filter(|b| programmer::SIZES.contains(b))
                .unwrap_or(64),
            signed: notebook.programmer_signed,
        };
        let formula_id = notebook.formula_selected.clone().unwrap_or_default();
        let demo_flag = has("--demo");
        let show_welcome = has("--welcome") || (!isolated && !notebook.welcome_seen);
        let key_probe = Default::default();
        let defer_key_probe = show_welcome || has("--settings");
        let notes = super::notes::Editor::new(&mut notebook, demo_flag);
        let mut app = Self {
            expression: Self::input(
                Field::Expression,
                committed.as_deref().unwrap_or_default(),
                "",
                window,
                cx,
            ),
            search: Self::input(Field::Search, "", "Search history", window, cx),
            color_input: None,
            date_inputs: None,
            currency: ["USD".into(), "EUR".into()],
            always_on_top: false,
            #[cfg(windows)]
            themed_icons: None,
            #[cfg(windows)]
            icon_color: None,
            motion_revision: 0,
            reduced_motion: super::system_reduced_motion(),
            show_welcome,
            welcome_revision: 0,
            blob_step: 1,
            key_probe,
            key_probe_task: None,
            author_avatar: None,
            avatar_fetching: false,
            avatar_task: None,
            rollback_ready: None,
            vars_revision: 0,
            preview_cache: std::cell::RefCell::new(None),
            graph_cache: std::cell::RefCell::new(None),
            narrow_layout: false,
            wide_layout: false,
            key_flash: None,
            key_flash_seq: 0,
            key_flash_task: None,
            last_save_error: None,
            notice_timer: None,
            notice_task: None,
            save_task: None,
            convert: None,
            integer: None,
            operand: None,
            plots: None,
            formula_search: None,
            formula_category: None,
            focus: cx.focus_handle(),
            notes,
            storage,
            notebook,
            page,
            panel: if has("--settings") {
                Panel::Settings
            } else {
                Panel::Workspace
            },
            palette: Palette::new(false, false),
            formula_inputs: Vec::new(),
            formula_values: Default::default(),
            draft_form: None,
            formula_id,
            committed,
            history_cursor: None,
            history_draft: None,
            notice,
            converter,
            word,
            unit_menu: None,
            radix: 10,
            op: programmer::Op::And,
            view: plot::Viewport::default(),
            graph_bounds: Default::default(),
            graph_drag: None,
            graph_hover: None,
            graph_hover_px: None,
            scientific_second: false,
            show_roots: true,
            pending_history: None,
            file_busy: false,
            update: super::about::Update::Idle,
            isolated,
            shortcut_capture: None,
            screenshot,
        };
        app.ensure_active_inputs(window, cx);
        app.update_palette(window, cx);
        if defer_key_probe {
            app.refresh_key_probe(cx);
        }
        if !app.isolated
            && app.panel == Panel::Workspace
            && matches!(app.page, Page::Currency | Page::Notes)
        {
            app.refresh_rates_on_launch(cx);
        }
        app.focus_page(window, cx);
        cx.observe_window_appearance(window, |app, window, cx| {
            app.update_palette(window, cx);
            cx.notify();
        })
        .detach();
        cx.observe_window_activation(window, |app, window, cx| {
            app.refresh_accessibility(window, cx);
        })
        .detach();
        cx.on_app_quit(|app, _| {
            app.save();
            std::future::ready(())
        })
        .detach();
        if app.screenshot.is_some() {
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(60))
                    .await;
                let _ = this.update_in(cx, |app, window, cx| app.capture_screenshot(window, cx));
            })
            .detach();
        }
        app
    }

    pub(super) fn ensure_active_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match (self.panel, self.page) {
            (Panel::Settings, _) if self.color_input.is_none() => {
                self.color_input = Some(Self::input(
                    Field::Color,
                    &format!("#{:06X}", self.notebook.color_seed.unwrap_or(DEFAULT_SEED)),
                    "#0078D4",
                    window,
                    cx,
                ));
            }
            (Panel::Updates, _) if self.rollback_ready.is_none() => {
                self.rollback_ready = Some(
                    calculator_rs::updater::running_executable()
                        .is_ok_and(|exe| calculator_rs::updater::previous_path(&exe).is_file()),
                );
            }
            (Panel::Workspace, Page::Dates) if self.date_inputs.is_none() => {
                let today = calculator_rs::dates::format(calculator_rs::dates::today(), false);
                self.date_inputs = Some(std::array::from_fn(|i| {
                    Self::input(
                        Field::Date,
                        if i < 2 { &today } else { "0" },
                        "",
                        window,
                        cx,
                    )
                }));
            }
            (Panel::Workspace, Page::Converter | Page::Currency) if self.convert.is_none() => {
                self.convert = Some(Self::input(Field::Convert, "1", "Value", window, cx));
            }
            (Panel::Workspace, Page::Programmer)
                if self.integer.is_none() || self.operand.is_none() =>
            {
                if self.integer.is_none() {
                    let initial = if self.isolated { "255" } else { "0" };
                    self.integer = Some(Self::input(Field::Integer, initial, "Value", window, cx));
                }
                if self.operand.is_none() {
                    self.operand = Some(Self::input(Field::Operand, "1", "Value", window, cx));
                }
            }
            (Panel::Workspace, Page::Graph) if self.plots.is_none() => {
                let plot_values = self
                    .notebook
                    .plots
                    .clone()
                    .unwrap_or_else(|| ["sin(x)".into(), String::new(), String::new()]);
                self.plots = Some(std::array::from_fn(|i| {
                    Self::input(
                        Field::Plot(i),
                        &plot_values[i],
                        ["sin(x)", "cos(x)", "x/2"][i],
                        window,
                        cx,
                    )
                }));
            }
            (Panel::Workspace, Page::Formulas) => {
                if self.formula_search.is_none() {
                    self.formula_search = Some(Self::input(
                        Field::FormulaSearch,
                        "",
                        "Search formulas",
                        window,
                        cx,
                    ));
                }
                if self.formula().is_none()
                    && let Some(first) = formulas::builtins().first()
                {
                    self.formula_id.clone_from(&first.id);
                }
                if self.formula_inputs.is_empty() {
                    self.reset_formula_inputs(window, cx);
                }
            }
            (Panel::Workspace, Page::Notes) => {
                self.notes.ensure_input(&mut self.notebook, window, cx);
            }
            _ => {}
        }
    }

    pub fn input(
        field: Field,
        value: &str,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        let value = value.replace(['\r', '\n'], " ");
        let placeholder = placeholder.to_owned();
        let entity = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(value)
                .placeholder(placeholder)
                .validate(|value, _| !value.contains(['\r', '\n']))
        });
        cx.subscribe_in(&entity, window, move |app, _, event, window, cx| {
            match event {
                InputEvent::Change => {
                    if let Field::Plot(i) = field
                        && let Some(plot_inputs) = &app.plots
                    {
                        let next_plots = plot_inputs
                            .each_ref()
                            .map(|state| state.read(cx).value().to_string());
                        let plots = app
                            .notebook
                            .plots
                            .get_or_insert_with(|| [String::new(), String::new(), String::new()]);
                        *plots = next_plots;
                        debug_assert!(i < plots.len());
                        app.schedule_save(cx);
                    }
                    if field == Field::Expression
                        && app
                            .committed
                            .as_deref()
                            .is_some_and(|old| old != app.expression.read(cx).value().as_ref())
                    {
                        app.committed = None;
                    }
                }
                InputEvent::PressEnter { .. }
                    if field == Field::Expression
                        && app.page == Page::Calculator
                        && app.panel == Panel::Workspace =>
                {
                    app.calculate(window, cx)
                }
                InputEvent::PressEnter { .. }
                    if matches!(field, Field::Integer | Field::Operand) =>
                {
                    app.apply_op(window, cx)
                }
                _ => {}
            }
            cx.notify();
        })
        .detach();
        entity
    }

    pub fn field(&self, state: &Entity<InputState>) -> Input {
        Input::new(state)
            .bordered(false)
            .focus_bordered(false)
            .appearance(false)
            .px_2()
    }

    pub fn entry(&self, state: &Entity<InputState>) -> Div {
        div()
            .w_full()
            .min_w_0()
            .border_1()
            .border_color(if self.palette.high_contrast {
                self.palette.line
            } else {
                self.palette.key
            })
            .rounded(px(16.))
            .bg(self.palette.key)
            .child(self.field(state).w_full())
    }

    pub fn set(
        state: &Entity<InputState>,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let value = value.into();
        state.update(cx, |input, cx| {
            if value.contains(['\r', '\n']) {
                input.set_value(value.replace(['\r', '\n'], " "), window, cx);
            } else {
                input.set_value(value, window, cx);
            }
        });
    }

    pub fn tr(&self, text: impl AsRef<str>) -> String {
        self.notebook.language.text(text)
    }

    pub fn s(&self, text: &'static str) -> SharedString {
        SharedString::new_static(text)
    }

    pub fn button(
        &self,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        selected: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        self.control(id, div().child(text.into()), selected, cx, on_click)
    }

    pub(super) fn control(
        &self,
        id: impl Into<ElementId>,
        content: impl IntoElement,
        selected: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let p = self.palette;
        let bg = if selected { p.selected } else { p.key };
        let fg = if selected { p.selected_text } else { p.text };
        let border = if p.high_contrast {
            p.line
        } else if selected {
            p.selected
        } else {
            p.key
        };
        let radius = px(if selected { 14. } else { 20. });
        self.control_toned(id, content, bg, border, fg, radius, cx, on_click)
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "explicit color tokens keep call sites concise"
    )]
    pub(super) fn control_toned(
        &self,
        id: impl Into<ElementId>,
        content: impl IntoElement,
        bg: Rgba,
        border: Rgba,
        fg: Rgba,
        radius: Pixels,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let p = self.palette;
        let on_click = std::rc::Rc::new(on_click);
        let keyboard = std::rc::Rc::clone(&on_click);
        row()
            .id(id)
            .focusable()
            .tab_stop(true)
            .gap_2()
            .justify_center()
            .cursor_pointer()
            .px_3()
            .py_2()
            .rounded(radius)
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .hover(move |style| style.bg(super::m3::hovered(bg, fg)))
            .active(move |style| {
                style
                    .rounded(super::m3::RADIUS_LARGE)
                    .bg(super::m3::pressed(bg, fg))
            })
            .focus(move |style| style.border_color(p.accent))
            .child(content)
            .on_key_down(cx.listener(move |app, event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    keyboard(app, window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |app, _, window, cx| {
                on_click(app, window, cx);
                cx.notify();
            }))
    }

    pub fn title(&self, title: &str) -> Div {
        div()
            .text_size(rems(if self.narrow_layout { 1.75 } else { 2.15 }))
            .font_weight(FontWeight::NORMAL)
            .child(self.tr(title))
    }

    pub(super) fn page_header(&self, glyph: &'static str, title: &str) -> Div {
        let p = self.palette;
        row()
            .flex_shrink_0()
            .min_w_0()
            .gap_3()
            .child(super::theme::icon_badge(
                glyph,
                38.,
                20.,
                p.hero,
                p.hero_text,
            ))
            .child(
                self.title(title)
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap(),
            )
    }

    pub(super) fn accent_button(
        &self,
        id: impl Into<ElementId>,
        content: impl IntoElement,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let p = self.palette;
        self.control(id, content, true, cx, on_click)
            .bg(p.accent)
            .border_color(p.accent)
            .text_color(p.accent_text)
            .rounded(super::m3::RADIUS_FULL)
    }

    fn navigation(&self, narrow: bool, cx: &mut Context<Self>) -> Div {
        let p = self.palette;
        let zoom = self.notebook.zoom();
        column()
            .gap_2()
            .h_full()
            .min_h_0()
            .flex_shrink_0()
            .w(px(if narrow {
                62.
            } else {
                (195. * zoom.min(1.2)).round()
            }))
            .p_3()
            .bg(p.rail)
            .child(
                row()
                    .gap_2()
                    .min_h(px(42.))
                    .pl(px(if narrow { 1. } else { 5. }))
                    .child(
                        row()
                            .flex_shrink_0()
                            .justify_center()
                            .size(px(40.))
                            .rounded(px(15.))
                            .bg(p.selected)
                            .child(icon("calculator", p.selected_text).size(px(23.))),
                    )
                    .when(!narrow, |r| {
                        r.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_lg()
                                .child("calculator-rs"),
                        )
                    }),
            )
            .child(
                super::theme::contain_scroll(
                    column()
                        .id("nav-scroll")
                        .size_full()
                        .min_h_0()
                        .overflow_y_scroll()
                        .gap_2()
                        .child(
                            column()
                                .flex_shrink_0()
                                .gap_2()
                                .children(Page::ALL.map(|page| {
                                    let active =
                                        self.page == page && self.panel == Panel::Workspace;
                                    let title = self.s(page.title());
                                    let tooltip = title.clone();
                                    self.control(
                                        page.key(),
                                        row()
                                            .gap_3()
                                            .child(icon(
                                                page.icon(),
                                                if active { p.selected_text } else { p.muted },
                                            ))
                                            .when(!narrow, |r| {
                                                r.child(div().flex_1().min_w_0().child(title))
                                            }),
                                        active,
                                        cx,
                                        move |app, window, cx| app.open_page(page, window, cx),
                                    )
                                    .bg(if active { p.selected } else { p.rail })
                                    .border_color(if p.high_contrast {
                                        p.line
                                    } else if active {
                                        p.selected
                                    } else {
                                        p.rail
                                    })
                                    .when(!narrow, |b| b.justify_start().px_3())
                                    .when(narrow, |b| {
                                        b.tooltip(move |window, cx| {
                                            gpui_component::tooltip::Tooltip::new(tooltip.clone())
                                                .build(window, cx)
                                        })
                                    })
                                })),
                        )
                        .child(div().flex_1())
                        .children(
                            [
                                (Panel::Help, "help", "Help"),
                                (Panel::Updates, "info", "About"),
                                (Panel::Settings, "settings", "Settings"),
                            ]
                            .map(|(panel, glyph, title)| {
                                let active = self.panel == panel;
                                let title = self.s(title);
                                let tooltip = title.clone();
                                self.control(
                                    glyph,
                                    row()
                                        .gap_3()
                                        .child(icon(
                                            glyph,
                                            if active { p.selected_text } else { p.muted },
                                        ))
                                        .when(!narrow, |r| {
                                            r.child(div().flex_1().min_w_0().child(title))
                                        }),
                                    active,
                                    cx,
                                    move |app, window, cx| app.open_panel(panel, window, cx),
                                )
                                .bg(if active { p.selected } else { p.rail })
                                .border_color(if p.high_contrast {
                                    p.line
                                } else if active {
                                    p.selected
                                } else {
                                    p.rail
                                })
                                .when(!narrow, |b| b.justify_start().px_3())
                                .when(narrow, |b| {
                                    b.tooltip(move |window, cx| {
                                        gpui_component::tooltip::Tooltip::new(tooltip.clone())
                                            .build(window, cx)
                                    })
                                })
                            }),
                        ),
                )
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .mt_2(),
            )
    }

    pub(super) fn release_inactive_resources(&mut self, cx: &mut App) {
        if self.panel != Panel::Settings && !self.show_welcome {
            self.color_input = None;
            self.key_probe_task = None;
        }
        if self.panel != Panel::Updates {
            self.avatar_task = None;
            self.avatar_fetching = false;
            self.release_author_avatar(cx);
            self.rollback_ready = None;
        }
        let in_workspace = self.panel == Panel::Workspace;
        if !(in_workspace && self.page == Page::Calculator) {
            self.preview_cache.borrow_mut().take();
        }
        if !(in_workspace && matches!(self.page, Page::Converter | Page::Currency)) {
            self.convert = None;
            self.unit_menu = None;
        }
        if !(in_workspace && matches!(self.page, Page::Currency | Page::Notes)) {
            self.notes.refresh = None;
        }
        if !(in_workspace && self.page == Page::Notes) {
            self.notes.unload();
        }
        if !(in_workspace && self.page == Page::Programmer) {
            self.integer = None;
            self.operand = None;
        }
        if !(in_workspace && self.page == Page::Graph) {
            self.plots = None;
            self.graph_cache.borrow_mut().take();
            self.graph_bounds.set(None);
            self.graph_hover = None;
            self.graph_hover_px = None;
            self.graph_drag = None;
        }
        if !(in_workspace && self.page == Page::Formulas) {
            if !self.formula_inputs.is_empty() && !self.formula_id.is_empty() {
                let values = self
                    .formula_inputs
                    .iter()
                    .map(|input| input.read(cx).value().to_string())
                    .collect();
                self.formula_values.insert(self.formula_id.clone(), values);
            }
            self.formula_search = None;
            self.formula_inputs.clear();
            self.draft_form = None;
        }
        if !(in_workspace && self.page == Page::Dates) {
            self.date_inputs = None;
        }
    }

    pub fn open_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        let prev_page = self.page;
        if self.page != page || self.panel != Panel::Workspace {
            self.motion_revision = self.motion_revision.wrapping_add(1);
        }
        if prev_page != page && matches!(prev_page, Page::Converter | Page::Currency) {
            self.unit_menu = None;
        }
        self.page = page;
        self.notebook.workspace = page.key().into();
        self.panel = Panel::Workspace;
        self.release_inactive_resources(cx);
        self.ensure_active_inputs(window, cx);
        if matches!(self.page, Page::Currency | Page::Notes) {
            self.refresh_rates_on_launch(cx);
        }
        self.focus_page(window, cx);
        self.save();
    }

    pub fn open_panel(&mut self, panel: Panel, window: &mut Window, cx: &mut Context<Self>) {
        self.motion_revision = self.motion_revision.wrapping_add(1);
        let next = if self.panel == panel {
            Panel::Workspace
        } else {
            panel
        };
        self.panel = next;
        self.release_inactive_resources(cx);
        self.ensure_active_inputs(window, cx);
        match self.panel {
            Panel::Settings => self.refresh_key_probe(cx),
            Panel::Updates => self.fetch_author_avatar(cx),
            Panel::Workspace if matches!(self.page, Page::Currency | Page::Notes) => {
                self.refresh_rates_on_launch(cx);
            }
            _ => {}
        }
        self.shortcut_capture = None;
        self.focus_page(window, cx);
    }

    pub(super) fn refresh_key_probe(&mut self, cx: &mut Context<Self>) {
        if self.isolated {
            return;
        }
        let task = cx
            .background_executor()
            .spawn(async move { super::key_binding::probe() });
        self.key_probe_task = Some(cx.spawn(async move |this, cx| {
            let probe = task.await;
            let _ = this.update(cx, |app, cx| {
                app.key_probe_task = None;
                if app.panel != Panel::Settings && !app.show_welcome {
                    return;
                }
                if app.key_probe != probe {
                    app.key_probe = probe;
                    cx.notify();
                }
            });
        }));
    }

    fn release_author_avatar(&mut self, cx: &mut App) {
        if let Some(old) = self.author_avatar.take()
            && std::sync::Arc::strong_count(&old) == 1
        {
            for frame in old.iter() {
                cx.drop_image(std::sync::Arc::clone(frame), None);
            }
        }
    }

    pub(super) fn fetch_author_avatar(&mut self, cx: &mut Context<Self>) {
        if self.isolated || self.avatar_fetching {
            return;
        }
        self.avatar_fetching = true;
        let cache_bust = super::unix_now();
        let task = cx.background_executor().spawn(async move {
            let url = format!("https://github.com/darshan-gowdaa.png?size=256&_={cache_bust}");
            let config = calculator_rs::updater::http_config(Duration::from_secs(10), 4);
            let mut body = Vec::new();
            let resp = ureq::Agent::new_with_config(config).get(&url).call().ok()?;
            std::io::Read::read_to_end(
                &mut resp
                    .into_body()
                    .with_config()
                    .limit(2 * 1024 * 1024)
                    .reader(),
                &mut body,
            )
            .ok()?;
            let mut reader = image::ImageReader::new(std::io::Cursor::new(&body))
                .with_guessed_format()
                .ok()?;
            let mut limits = image::Limits::default();
            limits.max_image_width = Some(2048);
            limits.max_image_height = Some(2048);
            limits.max_alloc = Some(32 * 1024 * 1024);
            reader.limits(limits);
            let rgba = reader.decode().ok()?.into_rgba8();
            Some(std::sync::Arc::from(super::m3::bake_morph_avatar_frames(
                &rgba, 30, 144,
            )))
        });
        self.avatar_task = Some(cx.spawn(async move |this, cx| {
            let frames = task.await;
            let _ = this.update(cx, |app, cx| {
                app.avatar_task = None;
                app.avatar_fetching = false;
                if app.panel != Panel::Updates {
                    return;
                }
                if let Some(frames) = frames {
                    app.release_author_avatar(cx);
                    app.author_avatar = Some(frames);
                    cx.notify();
                }
            });
        }));
    }

    pub fn focus_page(&self, window: &mut Window, cx: &mut App) {
        let state = match (self.panel, self.page) {
            (Panel::Workspace, Page::Calculator) => Some(&self.expression),
            (Panel::Workspace, Page::Converter) => self.convert.as_ref(),
            (Panel::Workspace, Page::Notes) => self.notes.input.as_ref(),
            (Panel::Workspace, Page::Programmer) => self.integer.as_ref(),
            (Panel::Workspace, Page::Dates) => self.date_inputs.as_ref().map(|inputs| &inputs[0]),
            (Panel::Workspace, Page::Currency) => self.convert.as_ref(),
            (Panel::History, _) => Some(&self.search),
            _ => None,
        };
        if let Some(state) = state {
            state.update(cx, |input, cx| input.focus(window, cx));
        } else {
            window.focus(&self.focus);
        }
    }

    pub(super) fn update_placeholders(&self, window: &mut Window, cx: &mut App) {
        let mut pairs: Vec<(&Entity<InputState>, &str)> = vec![(&self.search, "Search history")];
        if let Some(formula_search) = &self.formula_search {
            pairs.push((formula_search, "Search formulas"));
        }
        if let Some(convert) = &self.convert {
            pairs.push((convert, "Value"));
        }
        if let Some(integer) = &self.integer {
            pairs.push((integer, "Value"));
        }
        if let Some(operand) = &self.operand {
            pairs.push((operand, "Value"));
        }
        for (state, text) in pairs {
            let value = self.s(text);
            state.update(cx, |state, cx| state.set_placeholder(value, window, cx));
        }
    }

    fn palette_for(&self, window: &Window) -> Palette {
        let light = if self.notebook.follow_system_theme {
            matches!(
                window.appearance(),
                WindowAppearance::Light | WindowAppearance::VibrantLight
            )
        } else {
            self.notebook.light
        };
        let high = if self.notebook.follow_system_theme {
            super::system_high_contrast()
        } else {
            self.notebook.high_contrast
        };
        Palette::personalized(
            light,
            high,
            self.notebook.color_seed,
            self.notebook.color_style,
        )
    }

    pub fn update_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette = self.palette_for(window);
        #[cfg(windows)]
        if !self.isolated {
            let color = u32::from(self.palette.accent) >> 8;
            if self.icon_color != Some(color) {
                self.icon_color = Some(color);
                let task = cx
                    .background_executor()
                    .spawn(async move { super::themed_icon::prepare(color) });
                cx.spawn_in(window, async move |this, cx| {
                    let result = task.await;
                    let _ = this.update_in(cx, |app, window, cx| {
                        if app.icon_color != Some(color) {
                            return;
                        }
                        match result.and_then(|path| super::themed_icon::apply_file(window, &path))
                        {
                            Ok(icons) => app.themed_icons = Some(icons),
                            Err(error) => {
                                app.notice =
                                    Some(format!("Could not update the app icon: {error}"));
                                cx.notify();
                            }
                        }
                    });
                })
                .detach();
            }
        }
        let theme = Theme::global_mut(cx);
        theme.colors.foreground = self.palette.text.into();
        theme.colors.muted_foreground = self.palette.muted.into();
        theme.colors.caret = self.palette.accent.into();
        theme.colors.selection = self.palette.selected.into();
        self.update_placeholders(window, cx);
    }

    pub fn save(&mut self) {
        self.save_task = None;
        if let Some(storage) = &mut self.storage {
            match storage.save(&self.notebook) {
                Ok(()) => self.last_save_error = None,
                Err(error) => {
                    if self.last_save_error.as_deref() != Some(error.as_str()) {
                        self.last_save_error = Some(error.clone());
                        self.notice = Some(error);
                    }
                }
            }
        }
    }

    pub(super) fn schedule_save(&mut self, cx: &mut Context<Self>) {
        if self.storage.is_none() {
            return;
        }
        self.save_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            let _ = this.update(cx, |app, cx| {
                app.save();
                app.sync_notice_timer(cx);
                if app.notice.is_some() {
                    cx.notify();
                }
            });
        }));
    }

    fn sync_notice_timer(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.notice.as_deref() else {
            self.notice_timer = None;
            self.notice_task = None;
            return;
        };
        if self.notice_timer.as_deref() == Some(current) && self.notice_task.is_some() {
            return;
        }
        let message = current.to_owned();
        self.notice_timer = Some(message.clone());
        self.notice_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(4)).await;
            let _ = this.update(cx, |app, cx| {
                if app.notice.as_deref() == Some(message.as_str()) {
                    app.notice = None;
                    app.notice_timer = None;
                    app.notice_task = None;
                    cx.notify();
                }
            });
        }));
    }

    fn refresh_accessibility(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut changed = false;
        let reduced = super::system_reduced_motion();
        if self.reduced_motion != reduced {
            self.reduced_motion = reduced;
            changed = true;
        }
        if self.notebook.follow_system_theme
            && (self.palette == Palette::new(false, true)) != super::system_high_contrast()
        {
            self.update_palette(window, cx);
            changed = true;
        }
        if changed {
            cx.notify();
        }
    }

    pub fn snackbar(&self, cx: &mut Context<Self>) -> Option<Div> {
        let p = self.palette;
        self.notice.as_ref().map(|notice| {
            div()
                .absolute()
                .bottom(px(if self.show_welcome { 74. } else { 16. }))
                .left(px(16.))
                .right(px(16.))
                .flex()
                .justify_center()
                .child(
                    row()
                        .w_full()
                        .max_w(px(460.))
                        .flex_wrap()
                        .gap_3()
                        .px_4()
                        .py_3()
                        .rounded(super::m3::RADIUS_LARGE)
                        .bg(p.inverse_bg)
                        .text_color(p.inverse_text)
                        .border_1()
                        .border_color(if p.high_contrast {
                            p.line
                        } else {
                            p.inverse_bg
                        })
                        .shadow_md()
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(140.))
                                .overflow_hidden()
                                .text_sm()
                                .child(self.tr(notice)),
                        )
                        .child(
                            self.button("dismiss", self.tr("Dismiss"), false, cx, |app, _, _| {
                                app.notice = None;
                                app.notice_timer = None;
                            })
                            .flex_shrink_0()
                            .text_xs()
                            .px_3()
                            .py_1()
                            .rounded(super::m3::RADIUS_FULL)
                            .bg(p.inverse_bg)
                            .border_color(p.inverse_bg)
                            .text_color(p.inverse_accent)
                            .font_weight(FontWeight::SEMIBOLD),
                        ),
                )
        })
    }
}

impl Render for Calc {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_notice_timer(cx);
        self.ensure_active_inputs(window, cx);
        let p = self.palette;
        let zoom = self.notebook.zoom();
        window.set_rem_size(px(15. * zoom));
        if self.show_welcome {
            return div()
                .id("calculator-rs")
                .track_focus(&self.focus)
                .relative()
                .size_full()
                .bg(p.bg)
                .text_color(p.text)
                .font_family("Space Grotesk")
                .text_size(rems(1.))
                .capture_key_down(cx.listener(Self::key_down))
                .capture_action(cx.listener(Self::on_delete_action))
                .capture_action(cx.listener(Self::on_move_up_action))
                .capture_action(cx.listener(Self::on_move_down_action))
                .child(self.welcome(window, cx))
                .when_some(self.snackbar(cx), |root, bar| root.child(bar))
                .into_any_element();
        }
        let width = f32::from(window.viewport_size().width);
        let height = f32::from(window.viewport_size().height);
        let compact_width = width < 520. * zoom;
        let narrow = width < 910. * zoom;
        let history_inline = width >= 1040. * zoom;
        let pad = if compact_width {
            14.
        } else if narrow {
            18.
        } else {
            28.
        };
        let rail_w = if narrow {
            62.
        } else {
            (195. * zoom.min(1.2)).round()
        };
        let hist_w =
            if history_inline && self.panel == Panel::Workspace && self.page == Page::Calculator {
                (310. * zoom.min(1.25)).round()
            } else {
                0.
            };
        let inner_w = (width - rail_w - hist_w - pad * 2.).max(220.);
        self.narrow_layout = compact_width || inner_w < 460. * zoom;
        self.wide_layout = !self.narrow_layout && inner_w >= 660. * zoom;
        let min_calc_height = (height - pad * 2.).max(360.);
        let compact_calculator = window.viewport_size().height
            < px(if self.notebook.scientific { 950. } else { 750. } * zoom);
        let workspace = match self.panel {
            Panel::Workspace => match self.page {
                Page::Calculator => self.calculator(
                    history_inline,
                    compact_calculator,
                    inner_w < 540. * zoom,
                    min_calc_height,
                    cx,
                ),
                Page::Converter => self.converter(cx),
                Page::Programmer => self.programmer(cx),
                Page::Graph => self.graph(cx),
                Page::Formulas => self.formulas(cx),
                Page::Notes => self.math_notes(cx),
                Page::Dates => self.date_calculation(cx),
                Page::Currency => self.currency_converter(cx),
            },
            Panel::History => self.history(cx).into_any_element(),
            Panel::Settings => self.settings(cx).into_any_element(),
            Panel::Help => self.help(cx).into_any_element(),
            Panel::Updates => self.updates(cx).into_any_element(),
        };
        let content = column()
            .id("workspace")
            .flex_1()
            .w_full()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(pad))
            .child(workspace);
        let content = if self.isolated || self.reduced_motion {
            content.into_any_element()
        } else {
            content
                .with_animation(
                    ("workspace-transition", self.motion_revision),
                    super::m3::DEFAULT_SPATIAL.animation(),
                    |view, t| {
                        let eased = super::m3::DEFAULT_SPATIAL.position(t);
                        view.opacity(eased.clamp(0., 1.))
                            .relative()
                            .top(px((1. - eased) * 10.))
                    },
                )
                .into_any_element()
        };
        row()
            .id("calculator-rs")
            .track_focus(&self.focus)
            .size_full()
            .bg(p.bg)
            .text_color(p.text)
            .font_family("Space Grotesk")
            .text_size(rems(1.))
            .capture_key_down(cx.listener(Self::key_down))
            .capture_action(cx.listener(Self::on_delete_action))
            .capture_action(cx.listener(Self::on_move_up_action))
            .capture_action(cx.listener(Self::on_move_down_action))
            .child(self.navigation(narrow, cx))
            .child(
                column()
                    .relative()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .min_h_0()
                    .child(content)
                    .when_some(self.snackbar(cx), |root, bar| root.child(bar)),
            )
            .when(
                history_inline && self.panel == Panel::Workspace && self.page == Page::Calculator,
                |layout| {
                    layout.child(
                        super::theme::contain_scroll(
                            column()
                                .id("history-side")
                                .size_full()
                                .min_h_0()
                                .overflow_y_scroll()
                                .bg(p.rail)
                                .p_4()
                                .child(self.history(cx)),
                        )
                        .flex()
                        .flex_col()
                        .w(px((310. * zoom.min(1.25)).round()))
                        .h_full()
                        .min_h_0()
                        .flex_shrink_0(),
                    )
                },
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests;
