use super::{Calc, Page, Root, minimum_window_size};
use gpui::{AppContext as _, Entity, TestAppContext, VisualTestContext, WindowHandle, px, size};

fn demo(cx: &mut TestAppContext) -> (WindowHandle<Root>, Entity<Calc>) {
    cx.update(gpui_component::init);
    let mut entity = None;
    let window = cx.add_window(|window, cx| {
        let view = cx.new(|cx| Calc::new(&["--demo".into()], window, cx));
        entity = Some(view.clone());
        Root::new(view, window, cx)
    });
    cx.run_until_parked();
    (window, entity.unwrap())
}

#[gpui::test]
fn navigation_renders_with_motion_enabled(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.update(|window, cx| {
        view.update(cx, |app, cx| {
            app.isolated = false;
            app.reduced_motion = false;
            app.open_page(Page::Converter, window, cx);
        });
        window.draw(cx).clear();
    });
    view.read_with(&visual, |app, _| assert_eq!(app.page, Page::Converter));
}

#[gpui::test]
fn notes_edit_lines_and_switch_pages_without_committing(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.simulate_resize(minimum_window_size());
    let modifier = if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    };
    visual.simulate_keystrokes(&format!("{modifier}-6"));
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let new_page = visual.debug_bounds("notes-new").unwrap();
    visual.simulate_click(new_page.center(), Default::default());
    visual.run_until_parked();
    visual.simulate_input("Budget");
    visual.simulate_keystrokes("enter");
    visual.simulate_input("500 usd to try");
    visual.simulate_keystrokes("enter 2 + 3 up");
    view.read_with(&visual, |app, cx| {
        assert_eq!(app.notebook.notes.active, 1);
        assert_eq!(app.notebook.notes.texts[1], "Budget\n500 usd to try\n2+3");
        assert_eq!(
            app.notes
                .input
                .as_ref()
                .unwrap()
                .read(cx)
                .cursor_position()
                .line,
            1
        );
        assert_eq!(app.notebook.answer, "5040");
        assert_eq!(app.notebook.entries.len(), 4);
    });
    visual.simulate_keystrokes("down end 0");
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let editor = visual.debug_bounds("notes-editor").unwrap();
    let answer = visual.debug_bounds("note-answer-1").unwrap();
    assert!(answer.left() >= editor.right());
    assert_eq!(answer.top(), editor.top() + answer.size.height);
    assert!(answer.right() <= minimum_window_size().width);
    let prev = visual.debug_bounds("notes-prev").unwrap();
    visual.simulate_click(prev.center(), Default::default());
    visual.run_until_parked();
    view.read_with(&visual, |app, cx| {
        assert_eq!(app.notebook.notes.active, 0);
        assert_eq!(
            app.notes.input.as_ref().unwrap().read(cx).value().as_ref(),
            app.notebook.notes.texts[0]
        );
        assert_eq!(app.notebook.notes.texts[1], "Budget\n500 usd to try\n2+30");
    });
}

#[gpui::test]
fn notes_restore_each_pages_caret_scroll_and_undo(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.simulate_resize(minimum_window_size());
    let switch = |visual: &mut VisualTestContext, page| {
        visual.update(|w, cx| {
            view.update(cx, |app, cx| app.note_page(page, w, cx));
        });
        visual.run_until_parked();
        visual.update(|w, cx| w.draw(cx).clear());
    };
    visual.update(|w, cx| view.update(cx, |app, cx| app.open_page(Page::Notes, w, cx)));
    switch(&mut visual, 1);
    let long = format!("{}500 usd to try", "12+3\n".repeat(40));
    visual.simulate_input(&long);
    visual.simulate_keystrokes("left");
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let last = visual.debug_bounds("note-answer-40").unwrap();
    assert!(last.bottom() < minimum_window_size().height);
    switch(&mut visual, 2);
    visual.simulate_input("Other page");
    switch(&mut visual, 1);
    view.read_with(&visual, |app, cx| {
        assert_eq!(
            app.notes.input.as_ref().unwrap().read(cx).cursor(),
            long.len() - 1
        );
    });
    assert_eq!(
        visual.debug_bounds("note-answer-40").unwrap().top(),
        last.top()
    );
    let undo = if cfg!(target_os = "macos") {
        "cmd-z"
    } else {
        "ctrl-z"
    };
    visual.simulate_keystrokes(undo);
    view.read_with(&visual, |app, _| {
        assert_eq!(app.notebook.notes.texts[1], "");
        assert_eq!(app.notebook.notes.texts[2], "Other page");
    });
    switch(&mut visual, 2);
    visual.simulate_keystrokes(undo);
    view.read_with(&visual, |app, _| {
        assert_eq!(app.notebook.notes.texts[2], "")
    });
}

#[gpui::test]
fn notes_follow_the_caret_on_paste_and_keep_rates_when_offline(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.simulate_resize(minimum_window_size());
    visual.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.open_page(Page::Notes, w, cx);
            app.note_page(1, w, cx);
            cx.notify();
        })
    });
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let text = format!(
        "{}\n{}1/0\n500 usd to try",
        "Long note ".repeat(60),
        "12+3\n".repeat(40)
    );
    visual.simulate_input(&text);
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let last = visual.debug_bounds("note-answer-42").unwrap();
    assert!(
        last.top() > px(0.) && last.bottom() < minimum_window_size().height,
        "{last:?}"
    );
    view.update(&mut visual, |app, cx| {
        assert_eq!(app.notebook.notes.texts[1], text);
        app.request_rates(cx, || {
            let json = r#"{"base":"EUR","date":"2100-01-01","rates":{"USD":1.25,"TRY":50}}"#;
            Some((json.to_owned(), calculator_rs::notes::Rates::parse(json)?))
        });
    });
    visual.run_until_parked();
    view.update(&mut visual, |app, cx| {
        assert!(app.notebook.notes.cached_rates.is_some());
        app.request_rates(cx, || None);
    });
    visual.run_until_parked();
    view.read_with(&visual, |app, _| {
        assert!(
            app.notice
                .as_deref()
                .is_some_and(|s| s.contains("Previous rates kept"))
        );
        assert!(
            app.notebook
                .notes
                .cached_rates
                .as_deref()
                .is_some_and(|s| s.contains("2100-01-01"))
        );
    });
}

#[gpui::test]
fn all_calculator_keys_fit_the_minimum_window(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    for viewport in [
        size(px(1200.), px(1000.)),
        minimum_window_size(),
        size(px(1200.), px(810.)),
    ] {
        for scientific in [false, true] {
            visual.simulate_resize(viewport);
            view.update(&mut visual, |app, cx| {
                app.notebook.scientific = scientific;
                app.notebook.language = calculator_rs::i18n::Language::English;
                cx.notify();
            });
            visual.run_until_parked();
            visual.update(|window, cx| {
                window.draw(cx).clear();
            });
            let keys = "clear_entry clear ( ) backspace / 7 8 9 % * 4 5 6 ^2 - 1 2 3 sqrt( + negate 0 . ans equals";
            let scientific_keys =
                "sin( cos( tan( ln( log( asin( acos( atan( exp( abs( pi e ^ ! reciprocal";
            for key in keys
                .split_whitespace()
                .chain(scientific_keys.split_whitespace().filter(|_| scientific))
            {
                let bounds = visual.debug_bounds(key).unwrap_or_else(|| {
                    panic!("{key} is missing at {viewport:?}, scientific={scientific}")
                });
                assert!(
                    bounds.left() >= px(0.)
                        && bounds.top() >= px(0.)
                        && bounds.right() <= viewport.width
                        && bounds.bottom() <= viewport.height,
                    "{key} is clipped: {bounds:?}, viewport={viewport:?}, scientific={scientific}"
                );
                assert!(bounds.size.width >= px(32.) && bounds.size.height >= px(32.));
            }
        }
    }
}

#[gpui::test]
fn keyboard_calculates_and_continues_after_a_committed_result(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    cx.simulate_keystrokes(window.into(), "4 2 enter");
    view.read_with(cx, |app, cx| {
        assert_eq!(app.expression.read(cx).value().as_ref(), "42");
        assert_eq!(app.notebook.answer, "42");
        assert_eq!(app.notebook.entries.last().unwrap().expression, "42");
    });
    cx.simulate_keystrokes(window.into(), "+ 8 enter");
    view.read_with(cx, |app, _| {
        assert_eq!(app.notebook.answer, "50");
        assert_eq!(app.notebook.entries.last().unwrap().expression, "ans+8");
    });
}

#[gpui::test]
fn history_search_does_not_commit_a_calculation(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    window
        .update(cx, |_, window, cx| {
            view.update(cx, |app, cx| {
                app.search.update(cx, |input, cx| input.focus(window, cx));
            })
        })
        .unwrap();
    cx.run_until_parked();
    cx.simulate_keystrokes(window.into(), "1 2 enter");
    view.read_with(cx, |app, cx| {
        assert_eq!(app.search.read(cx).value().as_ref(), "12");
        assert_eq!(app.notebook.entries.len(), 4);
        assert_eq!(app.notebook.answer, "5040");
    });
    cx.simulate_keystrokes(window.into(), "escape");
    view.read_with(cx, |app, cx| {
        assert!(app.search.read(cx).value().is_empty())
    });
}

#[gpui::test]
fn equals_after_a_comparison_operator_remains_part_of_the_expression(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    cx.simulate_keystrokes(window.into(), "3 < = 4 enter");
    view.read_with(cx, |app, cx| {
        assert_eq!(app.expression.read(cx).value().as_ref(), "3<=4");
        assert_eq!(app.notebook.answer, "1");
    });
}

#[gpui::test]
fn shortcut_navigation_keeps_the_saved_notebook_and_returns_to_the_calculator(
    cx: &mut TestAppContext,
) {
    let (window, view) = demo(cx);
    for (key, page) in [
        ("2", Page::Converter),
        ("3", Page::Programmer),
        ("4", Page::Graph),
        ("5", Page::Formulas),
        ("6", Page::Notes),
        ("1", Page::Calculator),
    ] {
        let modifier = if cfg!(target_os = "macos") {
            "cmd"
        } else {
            "ctrl"
        };
        cx.simulate_keystrokes(window.into(), &format!("{modifier}-{key}"));
        view.read_with(cx, |app, _| {
            assert_eq!(app.page, page);
            assert_eq!(app.notebook.workspace, page.key());
            assert_eq!(app.notebook.answer, "5040");
        });
    }
}

#[gpui::test]
fn welcome_screen_changes_theme_and_finishes_into_calculator(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let mut entity = None;
    let window = cx.add_window(|window, cx| {
        let view = cx.new(|cx| Calc::new(&["--demo".into(), "--welcome".into()], window, cx));
        entity = Some(view.clone());
        Root::new(view, window, cx)
    });
    cx.run_until_parked();
    let view = entity.unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.simulate_resize(minimum_window_size());
    visual.update(|w, cx| {
        view.update(cx, |app, _| {
            app.reduced_motion = false;
        });
        w.draw(cx).clear();
    });
    visual.run_until_parked();
    cx.background_executor
        .advance_clock(std::time::Duration::from_secs(1));
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    view.read_with(&visual, |app, _| {
        assert!(app.show_welcome);
        assert!(!app.notebook.welcome_seen);
    });
    // Real mouse clicks across theme, swatch, and Start button with animations active.
    let light_btn = visual.debug_bounds("welcome-appearance-2").unwrap();
    visual.simulate_click(light_btn.center(), Default::default());
    visual.run_until_parked();
    cx.background_executor
        .advance_clock(std::time::Duration::from_secs(1));
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let swatch_btn = visual.debug_bounds("welcome-swatch-3").unwrap();
    visual.simulate_click(swatch_btn.center(), Default::default());
    visual.run_until_parked();
    cx.background_executor
        .advance_clock(std::time::Duration::from_secs(1));
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let start_btn = visual.debug_bounds("welcome-start").unwrap();
    assert!(
        start_btn.bottom() <= minimum_window_size().height,
        "welcome-start clipped below minimum height: {start_btn:?}"
    );
    visual.simulate_click(start_btn.center(), Default::default());
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    view.read_with(&visual, |app, _| {
        assert!(!app.show_welcome);
        assert!(app.notebook.welcome_seen);
        assert!(app.notebook.light);
        assert_eq!(app.notebook.color_seed, Some(0x008577));
    });
    // Verify all 8 workspaces + Help + About + Settings + History render cleanly at compact and expanded sizes.
    for viewport in [minimum_window_size(), size(px(1200.), px(810.))] {
        visual.simulate_resize(viewport);
        for page in Page::ALL {
            visual.update(|w, cx| {
                view.update(cx, |app, cx| app.open_page(page, w, cx));
            });
            visual.run_until_parked();
            visual.update(|w, cx| w.draw(cx).clear());
        }
        for panel in [
            super::Panel::History,
            super::Panel::Help,
            super::Panel::Updates,
            super::Panel::Settings,
        ] {
            visual.update(|w, cx| {
                view.update(cx, |app, cx| app.open_panel(panel, w, cx));
            });
            visual.run_until_parked();
            visual.update(|w, cx| w.draw(cx).clear());
        }
    }
}

#[gpui::test]
fn keyboard_ce_negate_and_history_recall_work(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    cx.simulate_keystrokes(window.into(), "1 2 + 5 f9");
    view.read_with(cx, |app, cx| {
        assert_eq!(app.expression.read(cx).value().as_ref(), "12+(-5)");
    });
    cx.simulate_keystrokes(window.into(), "f9 delete");
    view.read_with(cx, |app, cx| {
        assert_eq!(app.expression.read(cx).value().as_ref(), "12+");
    });
    cx.simulate_keystrokes(window.into(), "8 enter");
    view.read_with(cx, |app, _| {
        assert_eq!(app.notebook.answer, "20");
    });
    cx.simulate_keystrokes(window.into(), "up");
    view.read_with(cx, |app, cx| {
        assert_eq!(app.expression.read(cx).value().as_ref(), "12+8");
    });
    cx.simulate_keystrokes(window.into(), "down");
    view.read_with(cx, |app, cx| {
        assert_eq!(app.expression.read(cx).value().as_ref(), "");
    });
}

#[gpui::test]
fn keyboard_press_triggers_and_clears_keypress_flash(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    cx.simulate_keystrokes(window.into(), "7");
    view.read_with(cx, |app, _| {
        assert_eq!(app.key_flash.map(|(k, _)| k), Some("7"));
    });
    cx.simulate_keystrokes(window.into(), "+");
    view.read_with(cx, |app, _| {
        assert_eq!(app.key_flash.map(|(k, _)| k), Some("+"));
    });
    cx.background_executor
        .advance_clock(std::time::Duration::from_millis(300));
    cx.run_until_parked();
    view.read_with(cx, |app, _| {
        assert_eq!(app.key_flash, None);
    });
}

#[gpui::test]
fn all_pages_and_editors_render_across_viewports_and_zooms(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    for (viewport, zoom) in [
        (minimum_window_size(), 1.0_f32),
        (minimum_window_size(), 1.25_f32),
        (size(px(700.), px(700.)), 1.0_f32),
        (size(px(1040.), px(810.)), 1.0_f32),
    ] {
        visual.simulate_resize(viewport);
        visual.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.notebook.zoom = zoom;
                app.unit_menu = Some(3);
                app.open_page(Page::Currency, w, cx);
            });
        });
        visual.run_until_parked();
        visual.update(|w, cx| w.draw(cx).clear());

        visual.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.unit_menu = Some(1);
                app.open_page(Page::Converter, w, cx);
            });
        });
        visual.run_until_parked();
        visual.update(|w, cx| w.draw(cx).clear());

        visual.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.unit_menu = None;
                app.open_page(Page::Formulas, w, cx);
                app.edit_formula(calculator_rs::formulas::builtins()[0].clone(), w, cx);
            });
        });
        visual.run_until_parked();
        visual.update(|w, cx| w.draw(cx).clear());

        visual.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.draft_form = None;
                app.notebook.scientific = true;
                app.open_page(Page::Calculator, w, cx);
            });
        });
        visual.run_until_parked();
        visual.update(|w, cx| w.draw(cx).clear());

        for page in [Page::Programmer, Page::Graph, Page::Notes, Page::Dates] {
            visual.update(|w, cx| {
                view.update(cx, |app, cx| app.open_page(page, w, cx));
            });
            visual.run_until_parked();
            visual.update(|w, cx| w.draw(cx).clear());
        }
        for panel in [
            super::Panel::History,
            super::Panel::Help,
            super::Panel::Updates,
            super::Panel::Settings,
        ] {
            visual.update(|w, cx| {
                view.update(cx, |app, cx| app.open_panel(panel, w, cx));
            });
            visual.run_until_parked();
            visual.update(|w, cx| w.draw(cx).clear());
        }
    }
}

#[gpui::test]
fn notes_sum_overflow_and_history_delete_do_not_panic(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.simulate_keystrokes("up");
    visual.update(|_, cx| {
        view.update(cx, |app, cx| {
            app.notebook.clear_unpinned_history();
            cx.notify();
        });
    });
    visual.simulate_keystrokes("up");
    visual.update(|w, cx| {
        view.update(cx, |app, cx| {
            *app.notebook.notes.current() =
                "70000000000000000000000000000\n70000000000000000000000000000".into();
            app.open_page(Page::Notes, w, cx);
        });
    });
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
}

#[gpui::test]
fn inactive_tab_resources_and_workers_unload_on_switch(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    for page in [
        Page::Converter,
        Page::Programmer,
        Page::Graph,
        Page::Formulas,
        Page::Notes,
        Page::Dates,
        Page::Currency,
    ] {
        visual.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.open_page(page, w, cx);
                if page == Page::Notes {
                    app.request_rates(cx, || None);
                    assert!(app.notes.refresh.is_some());
                }
            });
        });
        visual.update(|w, cx| {
            view.update(cx, |app, cx| app.open_page(Page::Calculator, w, cx));
        });
        view.read_with(&visual, |app, _| {
            assert!(app.convert.is_none());
            assert!(app.integer.is_none());
            assert!(app.operand.is_none());
            assert!(app.plots.is_none());
            assert!(app.graph_cache.borrow().is_none());
            assert!(app.formula_search.is_none());
            assert!(app.formula_inputs.is_empty());
            assert!(app.draft_form.is_none());
            assert!(app.date_inputs.is_none());
            assert!(app.notes.input.is_none());
            assert!(app.notes.refresh.is_none());
        });
    }
    visual.update(|w, cx| {
        view.update(cx, |app, cx| app.open_panel(super::Panel::Settings, w, cx));
    });
    view.read_with(&visual, |app, _| assert!(app.color_input.is_some()));
    visual.update(|w, cx| {
        view.update(cx, |app, cx| app.open_page(Page::Calculator, w, cx));
    });
    view.read_with(&visual, |app, _| {
        assert!(app.color_input.is_none());
        assert!(app.key_probe_task.is_none());
        assert!(app.avatar_task.is_none());
        assert!(app.author_avatar.is_none());
        assert!(app.rollback_ready.is_none());
    });
}
