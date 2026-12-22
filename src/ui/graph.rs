use super::{
    app::Calc,
    m3,
    theme::{Palette, column, icon, row},
};
use calculator_rs::{
    engine::{Angle, Expression},
    plot,
};
use gpui::prelude::*;
use gpui::{
    AnyElement, App, Bounds, Context, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent,
    PathBuilder, Pixels, Point, Result, Rgba, ScrollWheelEvent, TextRun, Window, canvas, div, fill,
    point, px, size,
};
use rust_decimal::{Decimal, prelude::ToPrimitive};

type GraphCrossing = (usize, Option<usize>, f64, f64);

const GRAPH_PRESETS: [&str; 4] = ["sin(x)", "cos(x)", "x^2-4", "1/x"];

#[derive(Clone)]
pub(super) struct GraphCache {
    key: ([String; 3], plot::Viewport, bool, u64),
    compiled: [Result<Option<Expression>, calculator_rs::engine::CalcError>; 3],
    curves: std::rc::Rc<[plot::Segments; 3]>,
    crossings: std::rc::Rc<[GraphCrossing]>,
}

impl Calc {
    pub fn graph(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(plot_inputs) = &self.plots else {
            return div().into_any_element();
        };
        let p = self.palette;
        let view = self.view;
        let plot_strings = plot_inputs
            .each_ref()
            .map(|input| input.read(cx).value().to_string());
        let mut context = self.notebook.context();
        context.angle = Angle::Radians;
        let cached_hit = self.graph_cache.borrow().as_ref().is_some_and(|c| {
            c.key.0 == plot_strings
                && c.key.1 == view
                && c.key.2 == self.show_roots
                && c.key.3 == self.vars_revision
        });
        let hover_x = self.graph_hover.map(|(hx, _)| hx);
        let variables =
            (!cached_hit || hover_x.is_some()).then(|| self.notebook.engine_variables());
        let sample = |expr: &Expression, x: f64| {
            let vars = variables.as_ref()?;
            let context = calculator_rs::engine::Context {
                x: Some(Decimal::try_from(x).ok()?),
                ..context
            };
            expr.eval(&context, vars).ok()?.number.to_f64()
        };
        let (compiled, curves, crossings) = if cached_hit {
            let guard = self.graph_cache.borrow();
            let c = guard.as_ref().expect("checked cached_hit");
            (
                c.compiled.clone(),
                std::rc::Rc::clone(&c.curves),
                std::rc::Rc::clone(&c.crossings),
            )
        } else {
            let compiled = plot_strings.each_ref().map(|value| {
                if value.trim().is_empty() {
                    Ok(None)
                } else {
                    Expression::parse(value).map(Some)
                }
            });
            let curves = std::rc::Rc::new(compiled.each_ref().map(|expr| {
                expr.as_ref()
                    .ok()
                    .and_then(Option::as_ref)
                    .map(|expr| plot::sample(|x| sample(expr, x), &view, 600))
                    .unwrap_or_default()
            }));
            let mut crossings = Vec::new();
            if self.show_roots {
                for (i, expr) in compiled.iter().enumerate() {
                    let Ok(Some(expr)) = expr else { continue };
                    for x in plot::roots(|x| sample(expr, x), view.x_range(), 400) {
                        crossings.push((i, None, x, 0.));
                    }
                    for (j, other) in compiled.iter().enumerate().skip(i + 1) {
                        let Ok(Some(other)) = other else { continue };
                        for x in plot::roots(
                            |x| Some(sample(expr, x)? - sample(other, x)?),
                            view.x_range(),
                            400,
                        ) {
                            if let Some(y) = sample(expr, x) {
                                crossings.push((i, Some(j), x, y));
                            }
                        }
                    }
                }
            }
            let crossings: std::rc::Rc<[GraphCrossing]> = crossings.into();
            *self.graph_cache.borrow_mut() = Some(GraphCache {
                key: (
                    plot_strings.clone(),
                    view,
                    self.show_roots,
                    self.vars_revision,
                ),
                compiled: compiled.clone(),
                curves: std::rc::Rc::clone(&curves),
                crossings: std::rc::Rc::clone(&crossings),
            });
            (compiled, curves, crossings)
        };
        let points = std::rc::Rc::clone(&crossings);
        let hover_values: [Option<f64>; 3] = hover_x.map_or([None; 3], |hx| {
            compiled.each_ref().map(|expr| {
                let expr = expr.as_ref().ok()?.as_ref()?;
                sample(expr, hx).filter(|y| y.is_finite())
            })
        });
        let hover_overlay = hover_x.map(|hx| (hx, hover_values));
        let graph_bounds = std::rc::Rc::clone(&self.graph_bounds);
        let chart = canvas(
            move |bounds, _, _| {
                graph_bounds.set(Some(bounds));
            },
            move |bounds, (), window, cx| {
                let scene = GraphScene {
                    bounds,
                    view,
                    palette: p,
                    curves: &curves,
                    points: &points,
                    hover: hover_overlay,
                };
                paint_graph(&scene, window, cx);
            },
        )
        .size_full();
        let narrow = self.narrow_layout;
        let actions = row()
            .gap_1()
            .flex_shrink_0()
            .child(m3::tile_corners(
                self.button("zoom-out", "−", false, cx, |app, _, _| {
                    app.zoom_graph(1.25)
                }),
                m3::row_corners(0, 3),
                false,
            ))
            .child(m3::tile_corners(
                self.button("zoom-in", "+", false, cx, |app, _, _| app.zoom_graph(0.8)),
                m3::row_corners(1, 3),
                false,
            ))
            .child(m3::tile_corners(
                self.button("reset-graph", self.tr("Reset"), false, cx, |app, _, _| {
                    app.view = plot::Viewport::default();
                    app.graph_hover = None;
                    app.graph_hover_px = None;
                }),
                m3::row_corners(2, 3),
                false,
            ));
        let header: AnyElement = if narrow {
            column()
                .gap_2()
                .child(self.page_header("graph", "Plot a graph"))
                .child(actions)
                .into_any_element()
        } else {
            row()
                .gap_2()
                .flex_wrap()
                .justify_between()
                .child(self.page_header("graph", "Plot a graph"))
                .child(actions)
                .into_any_element()
        };
        let presets = row()
            .gap_2()
            .flex_wrap()
            .child(p.label(self.tr("Presets")))
            .children(GRAPH_PRESETS.iter().enumerate().map(|(i, &expr)| {
                let target = plot_inputs[0].clone();
                let active = plot_strings[0].trim() == expr;
                self.button(
                    ("graph-preset", i),
                    expr,
                    active,
                    cx,
                    move |app, window, cx| {
                        Self::set(&target, expr.to_owned(), window, cx);
                        app.graph_hover = None;
                        app.graph_hover_px = None;
                    },
                )
                .rounded(m3::RADIUS_FULL)
                .text_xs()
                .px_3()
                .py_1()
            }));
        let trace_bar = row()
            .w_full()
            .min_h(px(38.))
            .flex_shrink_0()
            .overflow_hidden()
            .rounded(m3::RADIUS_LARGE)
            .bg(p.panel)
            .px_3()
            .py_1()
            .gap_3()
            .when(p.high_contrast, |d| d.border_1().border_color(p.line))
            .child(match hover_x {
                Some(hx) => row()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .gap_3()
                    .child(
                        div()
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(format!("x = {}", plot::readout(hx))),
                    )
                    .children(hover_values.iter().enumerate().filter_map(|(i, y)| {
                        let y = (*y)?;
                        Some(
                            row()
                                .flex_shrink_0()
                                .gap_1()
                                .child(
                                    div()
                                        .size(px(8.))
                                        .flex_shrink_0()
                                        .rounded(m3::RADIUS_FULL)
                                        .bg(p.curves[i]),
                                )
                                .child(
                                    div()
                                        .whitespace_nowrap()
                                        .text_sm()
                                        .text_color(p.curves[i])
                                        .child(format!(
                                            "{}(x) = {}",
                                            ["f", "g", "h"][i],
                                            plot::readout(y)
                                        )),
                                ),
                        )
                    }))
                    .into_any_element(),
                None => div()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_sm()
                    .text_color(p.muted)
                    .child(self.tr("Hover or drag the graph to inspect coordinates"))
                    .into_any_element(),
            });
        column()
            .gap_3()
            .child(header)
            .child(presets)
            .child(
                p.card()
                    .p(px(if narrow { 12. } else { 14. }))
                    .gap_2()
                    .children(plot_inputs.iter().enumerate().map(|(i, input)| {
                        let has_text = !plot_strings[i].is_empty();
                        let clear_target = input.clone();
                        column()
                            .gap_1()
                            .child(
                                row()
                                    .gap_2()
                                    .w_full()
                                    .min_w_0()
                                    .child(
                                        row()
                                            .flex_shrink_0()
                                            .gap_2()
                                            .px_2()
                                            .py(px(5.))
                                            .rounded(m3::RADIUS_FULL)
                                            .bg(p.key)
                                            .child(
                                                div()
                                                    .size(px(8.))
                                                    .flex_shrink_0()
                                                    .rounded(m3::RADIUS_FULL)
                                                    .bg(p.curves[i]),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(p.text)
                                                    .child(format!("{}(x)", ["f", "g", "h"][i])),
                                            ),
                                    )
                                    .child(self.entry(input).flex_1().min_w(px(80.)))
                                    .when(has_text, |r| {
                                        r.child(
                                            self.button(
                                                ("clear-plot", i),
                                                "×",
                                                false,
                                                cx,
                                                move |app, window, cx| {
                                                    Self::set(
                                                        &clear_target,
                                                        String::new(),
                                                        window,
                                                        cx,
                                                    );
                                                    app.graph_hover = None;
                                                    app.graph_hover_px = None;
                                                },
                                            )
                                            .flex_shrink_0()
                                            .size(px(32.))
                                            .px_0()
                                            .py_0()
                                            .rounded(m3::RADIUS_FULL)
                                            .tooltip(
                                                move |w, cx| {
                                                    gpui_component::tooltip::Tooltip::new("Clear")
                                                        .build(w, cx)
                                                },
                                            ),
                                        )
                                    }),
                            )
                            .when_some(compiled[i].as_ref().err(), |c, error| {
                                c.child(
                                    div()
                                        .pl(px(64.))
                                        .text_color(p.danger)
                                        .text_xs()
                                        .child(self.tr(&error.message)),
                                )
                            })
                    })),
            )
            .child(
                p.card()
                    .h(px(if narrow { 270. } else { 380. }))
                    .overflow_hidden()
                    .id("plot")
                    .on_hover(cx.listener(|app, hovered: &bool, _, cx| {
                        if !*hovered
                            && app.graph_drag.is_none()
                            && (app.graph_hover.is_some() || app.graph_hover_px.is_some())
                        {
                            app.graph_hover = None;
                            app.graph_hover_px = None;
                            cx.notify();
                        }
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|app, event: &MouseDownEvent, window, cx| {
                            match plot::Viewport::reset_by_press(event.click_count) {
                                Some(view) => {
                                    app.view = view;
                                    app.graph_drag = None;
                                    app.graph_hover = None;
                                    app.graph_hover_px = None;
                                    cx.notify();
                                }
                                None => app.graph_drag = Some(event.position),
                            }
                            window.focus(&app.focus);
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|app, _, _, _| app.graph_drag = None),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|app, _, _, _| app.graph_drag = None),
                    )
                    .on_mouse_move(cx.listener(|app, event: &MouseMoveEvent, _, cx| {
                        let Some(bounds) = app.graph_bounds.get() else {
                            return;
                        };
                        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
                            return;
                        }
                        if event.pressed_button != Some(MouseButton::Left) {
                            app.graph_drag = None;
                        }
                        if let Some(last) = app.graph_drag {
                            app.graph_drag = Some(event.position);
                            app.view.pan(
                                -f64::from((event.position.x - last.x) / bounds.size.width),
                                f64::from((event.position.y - last.y) / bounds.size.height),
                            );
                            let (x0, x1) = app.view.x_range();
                            let (y0, y1) = app.view.y_range();
                            let fx =
                                f64::from((event.position.x - bounds.origin.x) / bounds.size.width);
                            let fy = f64::from(
                                (event.position.y - bounds.origin.y) / bounds.size.height,
                            );
                            if (0.0..=1.0).contains(&fx) && (0.0..=1.0).contains(&fy) {
                                app.graph_hover = Some((x0 + fx * (x1 - x0), y1 - fy * (y1 - y0)));
                                app.graph_hover_px = Some(event.position);
                            } else {
                                app.graph_hover = None;
                                app.graph_hover_px = None;
                            }
                            cx.notify();
                            return;
                        }
                        let fx =
                            f64::from((event.position.x - bounds.origin.x) / bounds.size.width);
                        let fy =
                            f64::from((event.position.y - bounds.origin.y) / bounds.size.height);
                        if !(0.0..=1.0).contains(&fx) || !(0.0..=1.0).contains(&fy) {
                            if app.graph_hover.is_some() || app.graph_hover_px.is_some() {
                                app.graph_hover = None;
                                app.graph_hover_px = None;
                                cx.notify();
                            }
                            return;
                        }
                        if let Some(prev) = app.graph_hover_px
                            && f32::from(event.position.x - prev.x).abs() < 2.
                            && f32::from(event.position.y - prev.y).abs() < 2.
                        {
                            return;
                        }
                        let (x0, x1) = app.view.x_range();
                        let (y0, y1) = app.view.y_range();
                        app.graph_hover_px = Some(event.position);
                        app.graph_hover = Some((x0 + fx * (x1 - x0), y1 - fy * (y1 - y0)));
                        cx.notify();
                    }))
                    .on_scroll_wheel(cx.listener(|app, event: &ScrollWheelEvent, _, cx| {
                        let Some(bounds) = app.graph_bounds.get() else {
                            return;
                        };
                        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
                            return;
                        }
                        let delta = f32::from(event.delta.pixel_delta(px(22.)).y);
                        if delta == 0. {
                            return;
                        }
                        let fx =
                            f64::from((event.position.x - bounds.origin.x) / bounds.size.width);
                        let fy =
                            f64::from((event.position.y - bounds.origin.y) / bounds.size.height);
                        let x = fx - 0.5;
                        let y = 0.5 - fy;
                        let view = &mut app.view;
                        view.zoom_at(
                            (f64::from(-delta) * 0.009).exp(),
                            view.center_x + x * 2. * view.span,
                            view.center_y + y * 2. * view.span,
                        );
                        if (0.0..=1.0).contains(&fx) && (0.0..=1.0).contains(&fy) {
                            let (x0, x1) = app.view.x_range();
                            let (y0, y1) = app.view.y_range();
                            app.graph_hover = Some((x0 + fx * (x1 - x0), y1 - fy * (y1 - y0)));
                            app.graph_hover_px = Some(event.position);
                        } else {
                            app.graph_hover = None;
                            app.graph_hover_px = None;
                        }
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .child(chart),
            )
            .child(trace_bar)
            .child(
                row()
                    .flex_wrap()
                    .justify_between()
                    .gap_2()
                    .child(
                        self.control(
                            "roots",
                            row()
                                .gap_2()
                                .child(
                                    icon(
                                        "graph",
                                        if self.show_roots {
                                            p.selected_text
                                        } else {
                                            p.muted
                                        },
                                    )
                                    .size(px(15.)),
                                )
                                .child(self.tr("Roots & intersections")),
                            self.show_roots,
                            cx,
                            |app, _, _| app.show_roots = !app.show_roots,
                        )
                        .rounded(m3::RADIUS_FULL)
                        .text_xs(),
                    )
                    .child(p.label(format!(
                        "x  {} … {}",
                        plot::readout(view.x_range().0),
                        plot::readout(view.x_range().1)
                    ))),
            )
            .when(self.show_roots && crossings.is_empty(), |c| {
                c.child(p.label(self.tr("No roots or intersections in view")))
            })
            .when(self.show_roots && !crossings.is_empty(), |c| {
                c.child(row().gap_2().flex_wrap().children(crossings.iter().map(
                    |&(i, other, x, y)| {
                        let name = ["f", "g", "h"];
                        let title = other.map_or_else(
                            || format!("{} = 0", name[i]),
                            |j| format!("{} = {}", name[i], name[j]),
                        );
                        row()
                            .gap_2()
                            .bg(p.key)
                            .rounded(m3::RADIUS_FULL)
                            .when(p.high_contrast, |d| d.border_1().border_color(p.line))
                            .px_3()
                            .py(px(6.))
                            .child(
                                div()
                                    .size(px(7.))
                                    .flex_shrink_0()
                                    .rounded(m3::RADIUS_FULL)
                                    .bg(p.curves[i]),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(p.text)
                                    .whitespace_nowrap()
                                    .child(format!(
                                        "{title}  ({}, {})",
                                        plot::readout(x),
                                        plot::readout(y)
                                    )),
                            )
                    },
                )))
            })
            .into_any_element()
    }

    pub fn zoom_graph(&mut self, factor: f64) {
        self.view
            .zoom_at(factor, self.view.center_x, self.view.center_y);
        self.graph_hover = None;
        self.graph_hover_px = None;
    }
}

struct GraphScene<'a> {
    bounds: Bounds<Pixels>,
    view: plot::Viewport,
    palette: Palette,
    curves: &'a [plot::Segments; 3],
    points: &'a [GraphCrossing],
    hover: Option<(f64, [Option<f64>; 3])>,
}

fn paint_graph(scene: &GraphScene<'_>, window: &mut Window, cx: &mut App) {
    let bounds = scene.bounds;
    if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
        return;
    }
    let p = scene.palette;
    let (x0, x1) = scene.view.x_range();
    let (y0, y1) = scene.view.y_range();
    let screen = |x: f64, y: f64| {
        point(
            bounds.origin.x + bounds.size.width * ((x - x0) / (x1 - x0)) as f32,
            bounds.origin.y + bounds.size.height * ((y1 - y) / (y1 - y0)) as f32,
        )
    };
    let line = |window: &mut Window, a, b, width, color: Rgba| {
        let mut path = PathBuilder::stroke(px(width));
        path.move_to(a);
        path.line_to(b);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    };
    let dot = |window: &mut Window, at: Point<Pixels>, radius: f32, color: Rgba| {
        window.paint_quad(
            fill(
                Bounds::new(
                    at - point(px(radius), px(radius)),
                    size(px(radius * 2.), px(radius * 2.)),
                ),
                color,
            )
            .corner_radii(px(radius)),
        );
    };
    let label =
        |window: &mut Window, cx: &mut App, text: String, at: Point<Pixels>, color: Rgba| {
            let run = TextRun {
                len: text.len(),
                font: window.text_style().font(),
                color: color.into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let shaped = window
                .text_system()
                .shape_line(text.into(), px(11.), &[run], None);
            let _ = shaped.paint(at, px(14.), window, cx);
        };
    let x_target = (f32::from(bounds.size.width) / 76.).round().clamp(4., 12.) as usize;
    let y_target = (f32::from(bounds.size.height) / 48.).round().clamp(4., 10.) as usize;
    let x_step = plot::tick_step(x1 - x0, x_target);
    let y_step = plot::tick_step(y1 - y0, y_target);
    let xs = plot::ticks(x0, x1, x_step);
    let ys = plot::ticks(y0, y1, y_step);
    for &x in &xs {
        line(
            window,
            screen(x, y0),
            screen(x, y1),
            1.,
            if x.abs() < 1e-12 { p.muted } else { p.line },
        );
    }
    for &y in &ys {
        line(
            window,
            screen(x0, y),
            screen(x1, y),
            1.,
            if y.abs() < 1e-12 { p.muted } else { p.line },
        );
    }
    for (i, segments) in scene.curves.iter().enumerate() {
        let mut path = PathBuilder::stroke(px(2.4));
        for segment in segments {
            for pair in segment.windows(2) {
                if let Some((a, b)) = plot::clip(pair[0], pair[1], (x0, x1), (y0, y1)) {
                    path.move_to(screen(a.0, a.1));
                    path.line_to(screen(b.0, b.1));
                }
            }
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, p.curves[i]);
        }
    }
    for &(i, _, x, y) in scene.points {
        if !(y0..=y1).contains(&y) {
            continue;
        }
        let at = screen(x, y);
        dot(window, at, 5.5, p.panel);
        dot(window, at, 3.8, p.curves[i]);
    }
    let mut last_x_end = f32::NEG_INFINITY;
    for &x in &xs {
        let at = screen(x, y0);
        let text = plot::tick_label(x, x_step);
        let est_w = (text.len() as f32) * 6.5 + 8.;
        let lx = f32::from(at.x) + 3.;
        if at.x > bounds.origin.x + px(42.)
            && at.x + px(est_w) < bounds.origin.x + bounds.size.width - px(12.)
            && lx >= last_x_end
        {
            label(window, cx, text, at + point(px(3.), px(-20.)), p.muted);
            last_x_end = lx + est_w;
        }
    }
    let mut last_y_bottom = f32::NEG_INFINITY;
    for &y in ys.iter().rev() {
        let at = screen(x0, y);
        let ly = f32::from(at.y) - 16.;
        if at.y > bounds.origin.y + px(18.)
            && at.y < bounds.origin.y + bounds.size.height - px(28.)
            && ly >= last_y_bottom
        {
            label(
                window,
                cx,
                plot::tick_label(y, y_step),
                at + point(px(10.), px(-16.)),
                p.muted,
            );
            last_y_bottom = ly + 16.;
        }
    }
    if let Some((hx, ys_at_x)) = scene.hover {
        let cross_color = Rgba {
            a: 0.45,
            ..p.accent
        };
        let sx = screen(hx, y0).x;
        line(
            window,
            point(sx, bounds.origin.y),
            point(sx, bounds.origin.y + bounds.size.height),
            1.2,
            cross_color,
        );
        for (i, y_opt) in ys_at_x.iter().enumerate() {
            let Some(y) = *y_opt else { continue };
            if !(y0..=y1).contains(&y) {
                continue;
            }
            let at = screen(hx, y);
            let guide = Rgba {
                a: 0.28,
                ..p.curves[i]
            };
            line(
                window,
                point(bounds.origin.x, at.y),
                point(bounds.origin.x + bounds.size.width, at.y),
                1.,
                guide,
            );
            dot(window, at, 7., p.panel);
            dot(window, at, 4.5, p.curves[i]);
        }
        let pill_text = format!("x = {}", plot::readout(hx));
        let run = TextRun {
            len: pill_text.len(),
            font: window.text_style().font(),
            color: p.inverse_text.into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let shaped = window
            .text_system()
            .shape_line(pill_text.into(), px(11.), &[run], None);
        let pill_w = f32::from(shaped.width) + 16.;
        let pill_h = 22.;
        let max_x = f32::from(bounds.origin.x + bounds.size.width) - pill_w - 10.;
        let min_x = f32::from(bounds.origin.x) + 10.;
        let pill_x = (f32::from(sx) - pill_w * 0.5).clamp(min_x, max_x.max(min_x));
        let pill_y = f32::from(bounds.origin.y) + 10.;
        window.paint_quad(
            fill(
                Bounds::new(point(px(pill_x), px(pill_y)), size(px(pill_w), px(pill_h))),
                p.inverse_bg,
            )
            .corner_radii(px(11.)),
        );
        let _ = shaped.paint(point(px(pill_x + 8.), px(pill_y + 4.)), px(14.), window, cx);
    }
}
