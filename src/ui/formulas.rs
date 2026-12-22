use super::{
    app::{Calc, Field},
    m3,
    theme::{AlignStart, column, icon, icon_badge, row},
};
use calculator_rs::{
    formulas::{self, Format, Formula, Kind},
    i18n, numfmt,
};
use gpui::prelude::*;
use gpui::{
    AnyElement, ClipboardItem, Context, Div, Entity, FontWeight, IntoElement, PromptButton,
    PromptLevel, SharedString, Window, div, px, rems,
};
use gpui_component::input::InputState;

/// What clicking a result puts on the clipboard. `display` is the row's whole
/// shown text and `unit` its translated suffix.
///
/// docs/FORMULAS.md: “Click a result to copy it. Money, percent and number
/// results copy as plain numbers”, and CHANGELOG.md “copy as shown (988.86, not
/// all 28 digits)” — the same digits the row shows, without the decoration. So
/// the `%` sign (which the engine reads as dividing by 100), the `≈` marker, the
/// thousands separators and the unit label stay on screen, exactly as
/// `NumberStyle::copy` already leaves every other copy in the app plain. A date
/// or weekday row is not a number, so it copies as shown.
fn copy_text(display: &str, unit: &str, format: Format) -> String {
    if matches!(format, Format::Date | Format::Weekday) {
        return display.to_owned();
    }
    let number = if unit.is_empty() {
        display
    } else {
        display.strip_suffix(&format!(" {unit}")).unwrap_or(display)
    };
    number
        .trim_start_matches('≈')
        .trim_start()
        .trim_end_matches('%')
        .trim_start_matches('%')
        .replace(numfmt::GROUP_SEPARATOR, "")
}

struct DraftInput {
    name: Entity<InputState>,
    label: Entity<InputState>,
    value: Entity<InputState>,
    kind: Kind,
}
struct DraftOutput {
    name: Entity<InputState>,
    label: Entity<InputState>,
    value: Entity<InputState>,
    unit: Entity<InputState>,
    format: Format,
}
pub(super) struct DraftForm {
    id: String,
    name: Entity<InputState>,
    category: Entity<InputState>,
    description: Entity<InputState>,
    inputs: Vec<DraftInput>,
    outputs: Vec<DraftOutput>,
}

fn editor(
    value: &str,
    placeholder: &str,
    window: &mut Window,
    cx: &mut Context<Calc>,
) -> Entity<InputState> {
    Calc::input(Field::Draft, value, placeholder, window, cx)
}

impl DraftInput {
    fn new(field: &formulas::Field, window: &mut Window, cx: &mut Context<Calc>) -> Self {
        Self {
            name: editor(&field.name, "amount", window, cx),
            label: editor(&field.label, "", window, cx),
            value: editor(&field.default, "", window, cx),
            kind: field.kind,
        }
    }
}
impl DraftOutput {
    fn new(output: &formulas::Output, window: &mut Window, cx: &mut Context<Calc>) -> Self {
        Self {
            name: editor(&output.name, "total", window, cx),
            label: editor(&output.label, "", window, cx),
            value: editor(&output.expression, "", window, cx),
            unit: editor(&output.unit, "", window, cx),
            format: output.format,
        }
    }
}

fn formula_icon(formula: &Formula) -> &'static str {
    match formula.id.as_str() {
        "loan" | "savings" | "pay" => "wallet",
        "compound" | "margin" | "change" => "trending",
        "vat_add" | "vat_remove" | "discount" | "share" => "percent",
        "bill" | "unit_price" => "receipt",
        "fuel" => "car",
        "travel" => "clock",
        "electricity" => "bolt",
        "bmi" => "heart",
        "between" | "add_days" | "add_workdays" | "add_months" | "age" => "dates",
        _ => match formula.category.as_str() {
            "Finance" => "wallet",
            "Dates" => "dates",
            "Health" => "heart",
            "Everyday" => "receipt",
            _ => "sparkles",
        },
    }
}

impl Calc {
    pub fn formula(&self) -> Option<&Formula> {
        formulas::builtins()
            .iter()
            .chain(&self.notebook.formulas)
            .find(|f| f.id == self.formula_id)
    }

    pub fn reset_formula_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let values = self
            .formula()
            .map(|formula| {
                self.formula_values
                    .get(&formula.id)
                    .filter(|values| values.len() == formula.inputs.len())
                    .cloned()
                    .unwrap_or_else(|| formula.defaults())
            })
            .unwrap_or_default();
        self.formula_inputs = values
            .iter()
            .enumerate()
            .map(|(i, default)| Self::input(Field::Formula(i), default, "", window, cx))
            .collect();
        self.notebook.formula_selected = Some(self.formula_id.clone());
    }

    pub fn formulas(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(draft) = &self.draft_form {
            return self.formula_editor(draft, cx).into_any_element();
        }
        let Some(formula_search) = &self.formula_search else {
            return div().into_any_element();
        };
        let p = self.palette;
        let query = i18n::fold(&formula_search.read(cx).value());
        let mut categories: Vec<String> = Vec::new();
        for f in formulas::builtins().iter().chain(&self.notebook.formulas) {
            let cat = if f.category.trim().is_empty() {
                "Custom"
            } else {
                f.category.as_str()
            };
            if !categories.iter().any(|existing| existing == cat) {
                categories.push(cat.to_owned());
            }
        }
        let active_cat = self.formula_category.as_deref();
        let library: Vec<&Formula> = formulas::builtins()
            .iter()
            .chain(&self.notebook.formulas)
            .filter(|f| {
                let cat = if f.category.trim().is_empty() {
                    "Custom"
                } else {
                    f.category.as_str()
                };
                if let Some(selected_cat) = active_cat
                    && cat != selected_cat
                {
                    return false;
                }
                if query.is_empty() {
                    return true;
                }
                let matches = |text: &str| i18n::fold(&self.tr(text)).contains(&query);
                matches(&f.name) || matches(cat) || matches(&f.description)
            })
            .collect();
        let lib_len = library.len();
        let category_chips = row()
            .gap_2()
            .flex_wrap()
            .child(
                self.button(
                    "formula-cat-all",
                    self.tr("All"),
                    active_cat.is_none(),
                    cx,
                    |app, _, _| app.formula_category = None,
                )
                .rounded(m3::RADIUS_FULL)
                .text_xs()
                .px_3()
                .py_1(),
            )
            .children(categories.into_iter().enumerate().map(|(i, cat)| {
                let selected = active_cat == Some(cat.as_str());
                let label = self.tr(&cat);
                let next = cat;
                self.button(("formula-cat", i), label, selected, cx, move |app, _, _| {
                    app.formula_category = if app.formula_category.as_deref() == Some(next.as_str())
                    {
                        None
                    } else {
                        Some(next.clone())
                    };
                })
                .rounded(m3::RADIUS_FULL)
                .text_xs()
                .px_3()
                .py_1()
            }));
        let list_content: AnyElement = if library.is_empty() {
            p.card()
                .p_5()
                .gap_3()
                .items_center()
                .child(icon_badge("formulas", 40., 20., p.hero, p.hero_text))
                .child(
                    div()
                        .text_sm()
                        .text_color(p.muted)
                        .child(self.tr("No matching formulas")),
                )
                .child(
                    self.button(
                        "formula-clear-filters",
                        self.tr("Clear filters"),
                        false,
                        cx,
                        |app, window, cx| {
                            app.formula_category = None;
                            if let Some(search) = app.formula_search.clone() {
                                Self::set(&search, String::new(), window, cx);
                            }
                        },
                    )
                    .rounded(m3::RADIUS_FULL)
                    .text_xs()
                    .px_3()
                    .py_1(),
                )
                .into_any_element()
        } else {
            super::theme::contain_scroll(
                div()
                    .id("formula-library")
                    .max_h(px((if self.wide_layout { 540. } else { 256. })
                        * self.notebook.zoom().min(1.2)))
                    .overflow_y_scroll()
                    .pr_1()
                    .child(
                        column()
                            .gap(px(3.))
                            .children(library.into_iter().enumerate().map(|(i, f)| {
                                let id = f.id.clone();
                                let selected = self.formula_id == id;
                                let glyph = formula_icon(f);
                                let category = self.tr(if f.category.trim().is_empty() {
                                    "Custom"
                                } else {
                                    &f.category
                                });
                                m3::tile_corners(
                                    self.control(
                                        SharedString::from(format!("pick-formula-{id}")),
                                        row()
                                            .w_full()
                                            .min_w_0()
                                            .gap_3()
                                            .child(icon_badge(
                                                glyph,
                                                34.,
                                                17.,
                                                if selected { p.accent } else { p.panel },
                                                if selected { p.accent_text } else { p.accent },
                                            ))
                                            .child(
                                                column()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .items_start()
                                                    .child(
                                                        div()
                                                            .w_full()
                                                            .min_w_0()
                                                            .overflow_hidden()
                                                            .whitespace_nowrap()
                                                            .text_sm()
                                                            .font_weight(if selected {
                                                                FontWeight::SEMIBOLD
                                                            } else {
                                                                FontWeight::NORMAL
                                                            })
                                                            .child(self.tr(&f.name)),
                                                    )
                                                    .when(!category.is_empty(), |c| {
                                                        c.child(
                                                            div()
                                                                .text_xs()
                                                                .whitespace_nowrap()
                                                                .text_color(if selected {
                                                                    p.selected_text
                                                                } else {
                                                                    p.muted
                                                                })
                                                                .child(category),
                                                        )
                                                    }),
                                            ),
                                        selected,
                                        cx,
                                        move |app, window, cx| {
                                            let values = app
                                                .formula_inputs
                                                .iter()
                                                .map(|input| input.read(cx).value().to_string())
                                                .collect();
                                            app.formula_values
                                                .insert(app.formula_id.clone(), values);
                                            app.formula_id.clone_from(&id);
                                            app.reset_formula_inputs(window, cx);
                                        },
                                    )
                                    .w_full()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .justify_start()
                                    .px_3()
                                    .py_2(),
                                    m3::list_corners(i, lib_len),
                                    selected,
                                )
                            })),
                    ),
            )
            .w_full()
            .min_w_0()
            .into_any_element()
        };
        let list_panel = column()
            .gap_3()
            .child(self.entry(formula_search))
            .child(category_chips)
            .child(list_content);
        let detail_panel = self.formula().map(|formula| {
            let builtin = formulas::is_builtin(&formula.id);
            let glyph = formula_icon(formula);
            let run = formulas::run(
                formula,
                &self
                    .formula_inputs
                    .iter()
                    .map(|input| input.read(cx).value().to_string())
                    .collect::<Vec<_>>(),
                calculator_rs::engine::Context {
                    today: Some(calculator_rs::dates::today()),
                    ..self.notebook.context()
                },
            );
            p.card()
                .p(px(if self.narrow_layout { 16. } else { 20. }))
                .gap_4()
                .child(
                    row()
                        .gap_3()
                        .flex_wrap()
                        .child(icon_badge(glyph, 42., 21., p.hero, p.hero_text))
                        .child(
                            column()
                                .flex_1()
                                .min_w(px(120.))
                                .gap(px(2.))
                                .child(
                                    div()
                                        .text_lg()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(self.tr(&formula.name)),
                                )
                                .child(
                                    div()
                                        .self_start()
                                        .px_2()
                                        .py(px(1.))
                                        .rounded(m3::RADIUS_FULL)
                                        .bg(p.tertiary)
                                        .text_color(p.tertiary_text)
                                        .text_xs()
                                        .child(self.tr(if formula.category.trim().is_empty() {
                                            "Custom"
                                        } else {
                                            &formula.category
                                        })),
                                ),
                        )
                        .child(
                            self.control(
                                "edit-formula",
                                row()
                                    .gap_1()
                                    .child(icon("edit", p.text).size(px(14.)))
                                    .child(self.tr(if builtin { "Customize" } else { "Edit" })),
                                false,
                                cx,
                                move |app, window, cx| {
                                    if let Some(formula) = app.formula() {
                                        let draft = if builtin {
                                            formula.localized_copy(app.notebook.language)
                                        } else {
                                            formula.clone()
                                        };
                                        app.edit_formula(draft, window, cx);
                                    }
                                },
                            )
                            .flex_shrink_0()
                            .rounded(m3::RADIUS_FULL)
                            .text_xs(),
                        )
                        .when(!builtin, |r| {
                            r.child(
                                self.control(
                                    "delete-formula",
                                    row()
                                        .gap_1()
                                        .child(icon("trash", p.danger).size(px(14.)))
                                        .child(self.tr("Delete")),
                                    false,
                                    cx,
                                    |app, window, cx| {
                                        let prompt = window.prompt(
                                            PromptLevel::Warning,
                                            &app.tr("Delete formula?"),
                                            None,
                                            &[
                                                PromptButton::ok(app.tr("Delete")),
                                                PromptButton::cancel(app.tr("Cancel")),
                                            ],
                                            cx,
                                        );
                                        let id = app.formula_id.clone();
                                        cx.spawn_in(window, async move |this, cx| {
                                            if prompt.await == Ok(0) {
                                                let _ = this.update_in(cx, |app, window, cx| {
                                                    app.notebook.formulas.retain(|f| f.id != id);
                                                    app.formula_values.remove(&id);
                                                    if app
                                                        .draft_form
                                                        .as_ref()
                                                        .is_some_and(|draft| draft.id == id)
                                                    {
                                                        app.draft_form = None;
                                                    }
                                                    if app.formula_id == id
                                                        && let Some(first) =
                                                            formulas::builtins().first()
                                                    {
                                                        app.formula_id.clone_from(&first.id);
                                                    }
                                                    if let Some(active) =
                                                        app.formula_category.as_deref()
                                                    {
                                                        let still_exists = formulas::builtins()
                                                            .iter()
                                                            .chain(&app.notebook.formulas)
                                                            .any(|f| {
                                                                let cat =
                                                                    if f.category.trim().is_empty()
                                                                    {
                                                                        "Custom"
                                                                    } else {
                                                                        f.category.as_str()
                                                                    };
                                                                cat == active
                                                            });
                                                        if !still_exists {
                                                            app.formula_category = None;
                                                        }
                                                    }
                                                    if app.panel == super::app::Panel::Workspace
                                                        && app.page == super::app::Page::Formulas
                                                    {
                                                        app.reset_formula_inputs(window, cx);
                                                    }
                                                    app.save();
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .detach();
                                    },
                                )
                                .flex_shrink_0()
                                .text_color(p.danger)
                                .rounded(m3::RADIUS_FULL)
                                .text_xs(),
                            )
                        }),
                )
                .when(!formula.description.is_empty(), |c| {
                    c.child(p.label(self.tr(&formula.description)))
                })
                .child(
                    row().items_start().gap_3().flex_wrap().children(
                        formula
                            .inputs
                            .iter()
                            .zip(&self.formula_inputs)
                            .zip(run.inputs)
                            .map(|((field, input), evaluated)| {
                                column()
                                    .flex_1()
                                    .min_w(px(140.))
                                    .gap_1()
                                    .child(p.label(self.tr(&field.label)))
                                    .child(self.entry(input))
                                    .when_some(evaluated.err(), |c, error| {
                                        c.child(
                                            div()
                                                .text_sm()
                                                .text_color(p.danger)
                                                .child(self.tr(error)),
                                        )
                                    })
                            }),
                    ),
                )
                .child(column().gap(px(3.)).children(
                    formula.outputs.iter().zip(run.outputs).enumerate().map(
                        |(i, (output, result))| {
                            let out_count = formula.outputs.len();
                            let value = result.and_then(|value| {
                                formulas::format(
                                    value,
                                    output.format,
                                    self.notebook.language,
                                    self.notebook.numbers,
                                )
                            });
                            let result_view = match value {
                                Ok(value) => {
                                    let unit = self.tr(&output.unit);
                                    let text = if unit.is_empty() {
                                        value
                                    } else {
                                        format!("{value} {unit}")
                                    };
                                    let copy = copy_text(&text, &unit, output.format);
                                    row()
                                        .flex_wrap()
                                        .gap_2()
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w(px(120.))
                                                .overflow_hidden()
                                                .text_color(p.hero_text)
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_size(rems(1.5))
                                                .child(text),
                                        )
                                        .child(
                                            self.button(
                                                ("copy-formula", i),
                                                self.tr("Copy"),
                                                false,
                                                cx,
                                                move |app, _, cx| {
                                                    cx.write_to_clipboard(
                                                        ClipboardItem::new_string(copy.clone()),
                                                    );
                                                    app.notice = Some(app.tr("Result copied"));
                                                },
                                            )
                                            .flex_shrink_0()
                                            .rounded(m3::RADIUS_FULL)
                                            .text_xs(),
                                        )
                                }
                                Err(error) => row().text_color(p.danger).child(self.tr(error)),
                            };
                            m3::tile_corners(
                                column()
                                    .bg(p.hero)
                                    .p_3()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(p.hero_text)
                                            .opacity(0.85)
                                            .child(self.tr(&output.label)),
                                    )
                                    .child(result_view),
                                m3::list_corners(i, out_count),
                                false,
                            )
                            .when(p.high_contrast, |c| c.border_1().border_color(p.line))
                        },
                    ),
                ))
        });
        let body: AnyElement = if self.wide_layout {
            row()
                .items_start()
                .gap_4()
                .child(
                    list_panel
                        .w(px((300. * self.notebook.zoom().min(1.2)).round()))
                        .flex_shrink_0(),
                )
                .when_some(detail_panel, |r, detail| r.child(detail.flex_1().min_w_0()))
                .into_any_element()
        } else {
            column()
                .gap_4()
                .child(list_panel)
                .when_some(detail_panel, Div::child)
                .into_any_element()
        };
        let header_actions = row()
            .gap_2()
            .flex_wrap()
            .child(
                self.control(
                    "import-formulas",
                    row()
                        .gap_1()
                        .child(icon("upload", p.text).size(px(15.)))
                        .child(self.tr("Import")),
                    false,
                    cx,
                    |app, window, cx| app.formula_file(false, window, cx),
                )
                .flex_shrink_0()
                .rounded(m3::RADIUS_FULL)
                .text_xs(),
            )
            .when(!self.notebook.formulas.is_empty(), |r| {
                r.child(
                    self.control(
                        "export-formulas",
                        row()
                            .gap_1()
                            .child(icon("download", p.text).size(px(15.)))
                            .child(self.tr("Export")),
                        false,
                        cx,
                        |app, window, cx| app.formula_file(true, window, cx),
                    )
                    .flex_shrink_0()
                    .rounded(m3::RADIUS_FULL)
                    .text_xs(),
                )
            })
            .child(
                self.accent_button(
                    "new-formula",
                    row()
                        .gap_1()
                        .child(icon("plus", p.accent_text).size(px(15.)))
                        .child(self.tr("New formula")),
                    cx,
                    |app, window, cx| {
                        app.edit_formula(Formula::blank(app.notebook.language), window, cx);
                    },
                )
                .flex_shrink_0()
                .text_xs(),
            );
        let header: AnyElement = if self.narrow_layout {
            column()
                .gap_2()
                .child(self.page_header("formulas", "Formulas"))
                .child(header_actions)
                .into_any_element()
        } else {
            row()
                .gap_2()
                .flex_wrap()
                .justify_between()
                .child(self.page_header("formulas", "Formulas"))
                .child(header_actions)
                .into_any_element()
        };
        column()
            .gap_4()
            .child(header)
            .child(body)
            .into_any_element()
    }

    pub(super) fn edit_formula(
        &mut self,
        formula: Formula,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if formula.id.is_empty() && self.notebook.formulas.len() >= formulas::MAX_FORMULAS {
            self.notice = Some("A formula file can contain at most 200 formulas".into());
            return;
        }
        let name = editor(&formula.name, "", window, cx);
        name.update(cx, |input, cx| input.focus(window, cx));
        self.draft_form = Some(DraftForm {
            id: formula.id,
            name,
            category: editor(&formula.category, "", window, cx),
            description: editor(&formula.description, "", window, cx),
            inputs: formula
                .inputs
                .iter()
                .map(|field| DraftInput::new(field, window, cx))
                .collect(),
            outputs: formula
                .outputs
                .iter()
                .map(|output| DraftOutput::new(output, window, cx))
                .collect(),
        });
    }

    fn formula_editor(&self, draft: &DraftForm, cx: &mut Context<Self>) -> Div {
        let p = self.palette;
        let field = |title, state| {
            column()
                .flex_1()
                .min_w(px(110.))
                .gap_1()
                .child(p.label(self.tr(title)))
                .child(self.entry(state))
        };
        column()
            .gap_4()
            .child(
                row()
                    .gap_2()
                    .flex_wrap()
                    .child(self.title("Formula editor"))
                    .child(div().flex_1())
                    .child(self.button(
                        "cancel-draft",
                        self.tr("Cancel"),
                        false,
                        cx,
                        |app, _, _| app.draft_form = None,
                    ))
                    .child(self.button(
                        "save-draft",
                        self.tr("Save"),
                        true,
                        cx,
                        |app, window, cx| app.save_formula(window, cx),
                    )),
            )
            .child(
                p.card()
                    .p_4()
                    .gap_3()
                    .child(field("Name", &draft.name))
                    .child(field("Category", &draft.category))
                    .child(field("Description", &draft.description)),
            )
            .child(p.label(self.tr("Inputs")))
            .children(draft.inputs.iter().enumerate().map(|(i, input)| {
                p.card()
                    .p_3()
                    .gap_2()
                    .child(
                        row()
                            .gap_2()
                            .flex_wrap()
                            .child(field("Name", &input.name))
                            .child(field("Label", &input.label)),
                    )
                    .child(
                        row()
                            .gap_2()
                            .flex_wrap()
                            .items_end()
                            .child(field("Default", &input.value))
                            .child(self.button(
                                ("kind", i),
                                self.tr(if input.kind == Kind::Date {
                                    "Date"
                                } else {
                                    "Number"
                                }),
                                false,
                                cx,
                                move |app, _, _| {
                                    if let Some(draft) = &mut app.draft_form
                                        && let Some(input) = draft.inputs.get_mut(i)
                                    {
                                        input.kind = if input.kind == Kind::Date {
                                            Kind::Number
                                        } else {
                                            Kind::Date
                                        };
                                    }
                                },
                            ))
                            .child(self.button(
                                ("remove-input", i),
                                "×",
                                false,
                                cx,
                                move |app, _, _| {
                                    if let Some(draft) = &mut app.draft_form
                                        && i < draft.inputs.len()
                                    {
                                        draft.inputs.remove(i);
                                    }
                                },
                            )),
                    )
            }))
            .when(draft.inputs.len() < formulas::MAX_FIELDS, |c| {
                c.child(
                    self.button(
                        "add-input",
                        self.tr("+ Add input"),
                        false,
                        cx,
                        |app, window, cx| {
                            if let Some(draft) = &mut app.draft_form {
                                draft
                                    .inputs
                                    .push(DraftInput::new(&Default::default(), window, cx));
                            }
                        },
                    )
                    .self_start(),
                )
            })
            .child(p.label(self.tr("Results")))
            .children(draft.outputs.iter().enumerate().map(|(i, output)| {
                p.card()
                    .p_3()
                    .gap_2()
                    .child(
                        row()
                            .flex_wrap()
                            .gap_2()
                            .child(field("Name", &output.name))
                            .child(field("Label", &output.label)),
                    )
                    .child(
                        row()
                            .flex_wrap()
                            .gap_2()
                            .child(field("Expression", &output.value))
                            .child(field("Unit", &output.unit)),
                    )
                    .child(
                        row()
                            .flex_wrap()
                            .gap_2()
                            .children(Format::ALL.map(|format| {
                                self.button(
                                    ("format", i * Format::ALL.len() + format as usize),
                                    self.tr(format.title()),
                                    output.format == format,
                                    cx,
                                    move |app, _, _| {
                                        if let Some(draft) = &mut app.draft_form
                                            && let Some(output) = draft.outputs.get_mut(i)
                                        {
                                            output.format = format;
                                        }
                                    },
                                )
                            }))
                            .child(div().flex_1())
                            .child(self.button(
                                ("remove-output", i),
                                "×",
                                false,
                                cx,
                                move |app, _, _| {
                                    if let Some(draft) = &mut app.draft_form
                                        && i < draft.outputs.len()
                                    {
                                        draft.outputs.remove(i);
                                    }
                                },
                            )),
                    )
            }))
            .when(draft.outputs.len() < formulas::MAX_FIELDS, |c| {
                c.child(
                    self.button(
                        "add-output",
                        self.tr("+ Add result"),
                        false,
                        cx,
                        |app, window, cx| {
                            if let Some(draft) = &mut app.draft_form {
                                draft.outputs.push(DraftOutput::new(
                                    &Default::default(),
                                    window,
                                    cx,
                                ));
                            }
                        },
                    )
                    .self_start(),
                )
            })
    }

    fn save_formula(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = &self.draft_form else {
            return;
        };
        let value = |input: &Entity<InputState>| input.read(cx).value().trim().to_owned();
        let id = if draft.id.is_empty() {
            formulas::new_id(&self.notebook.formulas, super::unix_now())
        } else {
            draft.id.clone()
        };
        let formula = Formula {
            id,
            name: value(&draft.name),
            category: value(&draft.category),
            description: value(&draft.description),
            inputs: draft
                .inputs
                .iter()
                .map(|input| formulas::Field {
                    name: value(&input.name),
                    label: value(&input.label),
                    default: value(&input.value),
                    kind: input.kind,
                })
                .collect(),
            outputs: draft
                .outputs
                .iter()
                .map(|output| formulas::Output {
                    name: value(&output.name),
                    label: value(&output.label),
                    expression: value(&output.value),
                    unit: value(&output.unit),
                    format: output.format,
                })
                .collect(),
        };
        if let Err(error) = formulas::validate(&formula) {
            self.notice = Some(error);
            return;
        }
        self.formula_id.clone_from(&formula.id);
        self.formula_values.remove(&formula.id);
        let saved_cat = if formula.category.trim().is_empty() {
            "Custom"
        } else {
            formula.category.as_str()
        };
        if let Some(active) = self.formula_category.as_deref()
            && active != saved_cat
        {
            self.formula_category = None;
        }
        if let Some(old) = self
            .notebook
            .formulas
            .iter_mut()
            .find(|old| old.id == formula.id)
        {
            *old = formula;
        } else {
            self.notebook.formulas.push(formula);
        }
        self.draft_form = None;
        self.vars_revision = self.vars_revision.wrapping_add(1);
        self.reset_formula_inputs(window, cx);
        self.save();
    }

    fn formula_file(&mut self, export: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.file_busy {
            return;
        }
        self.file_busy = true;
        let formulas = self.notebook.formulas.clone();
        let task = cx.background_executor().spawn(async move {
            let dialog = rfd::FileDialog::new().add_filter("JSON", &["json"]);
            if export {
                if let Some(path) = dialog
                    .set_file_name("calculator-rs-formulas.json")
                    .save_file()
                {
                    formulas::write_file(&path, &formulas)?;
                }
                return Ok(None);
            }
            dialog
                .pick_file()
                .map(|path| formulas::read_file(&path))
                .transpose()
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |app, _, cx| {
                app.file_busy = false;
                match result {
                    Ok(Some(incoming)) => {
                        let mut candidate = app.notebook.formulas.clone();
                        match formulas::merge(&mut candidate, incoming, super::unix_now()) {
                            Ok(_) => {
                                app.notebook.formulas = candidate;
                                app.formula_category = None;
                                app.save();
                            }
                            Err(error) => app.notice = Some(error),
                        }
                    }
                    Err(error) => app.notice = Some(error),
                    Ok(None) => {}
                }
                cx.notify();
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::copy_text;
    use calculator_rs::{
        engine::{self, Value},
        formulas::{self, Format},
        i18n::Language,
        numfmt::NumberStyle,
    };
    use rust_decimal::Decimal;
    use std::str::FromStr;

    fn value(expression: &str) -> Value {
        engine::evaluate(expression, Default::default())
            .unwrap_or_else(|error| panic!("{expression}: {error}"))
    }

    /// The row's shown text, built by the production formatter.
    fn shown(expression: &str, format: Format, language: Language) -> String {
        formulas::format(value(expression), format, language, NumberStyle::default())
            .unwrap_or_else(|error| panic!("{expression}: {error}"))
    }

    /// Contract: docs/FORMULAS.md “Click a result to copy it. Money, percent and
    /// number results copy as plain numbers”, with CHANGELOG.md “copy as shown
    /// (988.86, not all 28 digits)”.
    #[test]
    fn a_result_copies_a_plain_number() {
        // Controls that also explain the harm: the percent sign is an operator
        // and the marker is not a number, so what the row shows today does not
        // paste back as the value the user just read.
        assert_eq!(
            engine::evaluate("12.5%", Default::default())
                .unwrap_or_else(|error| panic!("12.5%: {error}"))
                .number,
            Decimal::from_str("0.125").unwrap(),
            "SETUP BROKEN: a trailing % divides by 100"
        );
        assert!(
            engine::evaluate("≈ 1.5", Default::default()).is_err(),
            "SETUP BROKEN: the marker is not a number"
        );

        let percent = shown("12.5", Format::Percent, Language::English);
        assert_eq!(
            percent, "12.5%",
            "SETUP BROKEN: the row shows a percent sign"
        );
        assert_eq!(
            copy_text(&percent, "", Format::Percent),
            "12.5",
            "a percent result copies the number, not the sign"
        );

        let comma = formulas::format(
            value("12.5"),
            Format::Percent,
            Language::English,
            NumberStyle {
                mark: calculator_rs::numfmt::DecimalMark::Comma,
                ..NumberStyle::default()
            },
        )
        .unwrap();
        assert_eq!(
            comma, "12,5%",
            "SETUP BROKEN: comma decimal mark is shown before percent"
        );
        assert_eq!(
            copy_text(&comma, "", Format::Percent),
            "12,5",
            "the chosen decimal mark stays, the sign goes"
        );

        let approximate = shown("1/3", Format::Number, Language::English);
        assert_eq!(
            approximate, "≈ 0.3333333333",
            "SETUP BROKEN: an approximate result carries the marker"
        );
        assert_eq!(
            copy_text(&approximate, "", Format::Number),
            "0.3333333333",
            "the marker is not part of the copied number"
        );

        let money = shown("1234.56", Format::Money, Language::English);
        assert_eq!(money, "1\u{A0}234.56", "SETUP BROKEN: money is grouped");
        assert_eq!(
            copy_text(&money, "", Format::Money),
            "1234.56",
            "a grouped row copies as a plain number, as every other copy in the app does"
        );

        assert_eq!(
            copy_text(&format!("{percent} months"), "months", Format::Percent),
            "12.5",
            "the unit is a label, not part of the number"
        );

        // Control: a date row is not a number, so it copies exactly what it shows.
        let date = shown("date(2026;10;21)", Format::Date, Language::English);
        assert_eq!(
            copy_text(&date, "", Format::Date),
            date,
            "SETUP BROKEN: date results still copy as shown"
        );
    }
}
