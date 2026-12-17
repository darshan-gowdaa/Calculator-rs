use super::{storage::Storage, theme::*};
use calculator_rs::{formulas, i18n::Language, model::Notebook, plot, programmer, units};
use gpui::{prelude::*, *};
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
    pub color_input: Entity<InputState>,
    pub date_inputs: [Entity<InputState>; 5],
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
    pub author_avatar: Option<Vec<std::sync::Arc<RenderImage>>>,
    pub avatar_fetching: bool,
    pub narrow_layout: bool,
    pub key_flash: Option<(&'static str, usize)>,
    pub(super) key_flash_seq: usize,
    pub(super) key_flash_task: Option<Task<()>>,
    last_save_error: Option<String>,
    notice_timer: Option<(String, std::time::Instant)>,
    pub convert: Entity<InputState>,
    pub integer: Entity<InputState>,
    pub operand: Entity<InputState>,
    pub plots: [Entity<InputState>; 3],
    pub formula_search: Entity<InputState>,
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
    pub scientific_second: bool,
    pub show_roots: bool,
    pub pending_history: Option<Vec<calculator_rs::model::Entry>>,
    pub file_busy: bool,
    pub update: super::settings::Update,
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
    unsafe {
        let _ =
            windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
    }
}

pub(super) fn run(args: Vec<String>) -> Result<()> {
    #[cfg(windows)]
    set_app_user_model_id();
    let outcome = std::rc::Rc::new(std::cell::RefCell::new(Ok(())));
    let startup = outcome.clone();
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
            notebook.entries[0].pinned = true;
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
        let plot_values = notebook
            .plots
            .clone()
            .unwrap_or_else(|| ["sin(x)".into(), String::new(), String::new()]);
        let formula_id = notebook.formula_selected.clone().unwrap_or_default();
        let show_welcome = has("--welcome") || (!isolated && !notebook.welcome_seen);
        let key_probe = if show_welcome || has("--settings") {
            super::key_binding::probe()
        } else {
            Default::default()
        };
        let mut app = Self {
            expression: Self::input(
                Field::Expression,
                committed.as_deref().unwrap_or_default(),
                "",
                window,
                cx,
            ),
            search: Self::input(Field::Search, "", "Search history", window, cx),
            color_input: Self::input(
                Field::Color,
                &format!("#{:06X}", notebook.color_seed.unwrap_or(DEFAULT_SEED)),
                "#0078D4",
                window,
                cx,
            ),
            date_inputs: std::array::from_fn(|i| {
                let today = calculator_rs::dates::format(calculator_rs::dates::today(), false);
                Self::input(
                    Field::Date,
                    if i < 2 { &today } else { "0" },
                    "",
                    window,
                    cx,
                )
            }),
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
            author_avatar: None,
            avatar_fetching: false,
            narrow_layout: false,
            key_flash: None,
            key_flash_seq: 0,
            key_flash_task: None,
            last_save_error: None,
            notice_timer: None,
            convert: Self::input(Field::Convert, "1", "Value", window, cx),
            integer: Self::input(
                Field::Integer,
                if has("--demo") { "255" } else { "0" },
                "Value",
                window,
                cx,
            ),
            operand: Self::input(Field::Operand, "1", "Value", window, cx),
            plots: std::array::from_fn(|i| {
                Self::input(
                    Field::Plot(i),
                    &plot_values[i],
                    ["sin(x)", "cos(x)", "x/2"][i],
                    window,
                    cx,
                )
            }),
            formula_search: Self::input(Field::FormulaSearch, "", "Search formulas", window, cx),
            focus: cx.focus_handle(),
            notes: super::notes::Editor::new(&mut notebook, has("--demo"), window, cx),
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
            scientific_second: false,
            show_roots: true,
            pending_history: None,
            file_busy: false,
            update: super::settings::Update::Idle,
            isolated,
            shortcut_capture: None,
            screenshot,
        };
        if app.formula().is_none() {
            app.formula_id = formulas::builtins()[0].id.clone();
        }
        app.reset_formula_inputs(window, cx);
        app.update_palette(window, cx);
        app.refresh_rates_on_launch(cx);
        app.focus_page(window, cx);
        cx.observe_window_appearance(window, |app, window, cx| {
            app.update_palette(window, cx);
            cx.notify();
        })
        .detach();
        cx.on_app_quit(|app, _| {
            app.save();
            std::future::ready(())
        })
        .detach();
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if this
                    .update_in(cx, |app, window, cx| app.tick(window, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        app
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
                    if let Field::Plot(i) = field {
                        let plots = app
                            .notebook
                            .plots
                            .get_or_insert_with(|| [String::new(), String::new(), String::new()]);
                        *plots = app
                            .plots
                            .each_ref()
                            .map(|state| state.read(cx).value().to_string());
                        debug_assert!(i < plots.len());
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

    #[allow(clippy::too_many_arguments)]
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
        let keyboard = on_click.clone();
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
                column()
                    .id("nav-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap_2()
                    .mt_2()
                    .child(column().gap_2().children(Page::ALL.map(|page| {
                        let active = self.page == page && self.panel == Panel::Workspace;
                        let title = self.tr(page.title());
                        let tooltip = title.clone();
                        self.control(
                            page.key(),
                            row()
                                .gap_3()
                                .child(icon(
                                    page.icon(),
                                    if active { p.selected_text } else { p.muted },
                                ))
                                .when(!narrow, |r| r.child(div().flex_1().min_w_0().child(title))),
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
                    })))
                    .child(div().flex_1())
                    .children(
                        [
                            (Panel::Help, "help", "Help"),
                            (Panel::Updates, "info", "About"),
                            (Panel::Settings, "settings", "Settings"),
                        ]
                        .map(|(panel, glyph, title)| {
                            let active = self.panel == panel;
                            let title = self.tr(title);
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
    }

    pub fn open_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != page || self.panel != Panel::Workspace {
            self.motion_revision = self.motion_revision.wrapping_add(1);
        }
        self.page = page;
        self.notebook.workspace = page.key().into();
        self.panel = Panel::Workspace;
        self.focus_page(window, cx);
        self.save();
    }

    pub fn open_panel(&mut self, panel: Panel, window: &mut Window, cx: &mut Context<Self>) {
        self.motion_revision = self.motion_revision.wrapping_add(1);
        self.panel = if self.panel == panel {
            Panel::Workspace
        } else {
            panel
        };
        if self.panel == Panel::Settings {
            self.key_probe = super::key_binding::probe();
        }
        if self.panel == Panel::Updates {
            self.fetch_author_avatar(cx);
        }
        self.shortcut_capture = None;
        self.focus_page(window, cx);
    }

    pub(super) fn fetch_author_avatar(&mut self, cx: &mut Context<Self>) {
        if self.isolated || self.avatar_fetching {
            return;
        }
        self.avatar_fetching = true;
        let cache_bust = super::unix_now();
        let task = cx.background_executor().spawn(async move {
            let url = format!("https://github.com/darshan-gowdaa.png?size=256&_={cache_bust}");
            let config = ureq::Agent::config_builder()
                .https_only(true)
                .timeout_global(Some(Duration::from_secs(10)))
                .max_redirects(4)
                .build();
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
            Some(super::m3::bake_morph_avatar_frames(&rgba, 30, 144))
        });
        cx.spawn(async move |this, cx| {
            let frames = task.await;
            let _ = this.update(cx, |app, cx| {
                app.avatar_fetching = false;
                if let Some(frames) = frames {
                    if let Some(old) = app.author_avatar.replace(frames) {
                        for frame in old {
                            cx.drop_image(frame, None);
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn focus_page(&self, window: &mut Window, cx: &mut App) {
        let state = match (self.panel, self.page) {
            (Panel::Workspace, Page::Calculator) => Some(&self.expression),
            (Panel::Workspace, Page::Converter) => Some(&self.convert),
            (Panel::Workspace, Page::Notes) => Some(&self.notes.input),
            (Panel::Workspace, Page::Programmer) => Some(&self.integer),
            (Panel::Workspace, Page::Dates) => Some(&self.date_inputs[0]),
            (Panel::Workspace, Page::Currency) => Some(&self.convert),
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
        for (state, text) in [
            (&self.search, "Search history"),
            (&self.formula_search, "Search formulas"),
            (&self.convert, "Value"),
            (&self.integer, "Value"),
            (&self.operand, "Value"),
        ] {
            let value = self.tr(text);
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

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.save();
        self.reduced_motion = super::system_reduced_motion();
        if let Some(current) = &self.notice {
            let now = std::time::Instant::now();
            match &self.notice_timer {
                Some((prev, started)) if prev == current => {
                    if now.duration_since(*started) >= Duration::from_secs(4) {
                        self.notice = None;
                        self.notice_timer = None;
                        cx.notify();
                    }
                }
                _ => self.notice_timer = Some((current.clone(), now)),
            }
        } else {
            self.notice_timer = None;
        }
        if self.notebook.follow_system_theme
            && (self.palette == Palette::new(false, true)) != super::system_high_contrast()
        {
            self.update_palette(window, cx);
            cx.notify();
        }
        self.capture_screenshot(window, cx);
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
                        column()
                            .id("history-side")
                            .w(px((310. * zoom.min(1.25)).round()))
                            .h_full()
                            .min_h_0()
                            .flex_shrink_0()
                            .overflow_y_scroll()
                            .bg(p.rail)
                            .p_4()
                            .child(self.history(cx)),
                    )
                },
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests;
