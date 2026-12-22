use super::app::{Calc, Page, Panel};
use gpui::{Context, Focusable, KeyDownEvent, Keystroke, Window};
use gpui_component::input::{Delete, MoveDown, MoveUp, SelectAll};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Command {
    Page(Page),
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Settings,
    Help,
    SelectExpression,
    CopyResult,
}

impl Command {
    pub const ALL: [Self; 15] = [
        Self::Page(Page::Calculator),
        Self::Page(Page::Converter),
        Self::Page(Page::Programmer),
        Self::Page(Page::Graph),
        Self::Page(Page::Formulas),
        Self::Page(Page::Notes),
        Self::Page(Page::Dates),
        Self::Page(Page::Currency),
        Self::ZoomIn,
        Self::ZoomOut,
        Self::ZoomReset,
        Self::Settings,
        Self::Help,
        Self::SelectExpression,
        Self::CopyResult,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Page(page) => page.key(),
            Self::ZoomIn => "zoom_in",
            Self::ZoomOut => "zoom_out",
            Self::ZoomReset => "zoom_reset",
            Self::Settings => "settings",
            Self::Help => "help",
            Self::SelectExpression => "select_expression",
            Self::CopyResult => "copy_result",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Page(Page::Calculator) => "Calculator workspace",
            Self::Page(Page::Converter) => "Converter workspace",
            Self::Page(Page::Programmer) => "Programmer workspace",
            Self::Page(Page::Graph) => "Graph workspace",
            Self::Page(Page::Formulas) => "Formulas workspace",
            Self::Page(Page::Notes) => "Math notes",
            Self::Page(Page::Dates) => "Date calculation",
            Self::Page(Page::Currency) => "Currency",
            Self::ZoomIn => "Enlarge the text",
            Self::ZoomOut => "Shrink the text",
            Self::ZoomReset => "Reset the text size",
            Self::Settings => "Open settings",
            Self::Help => "Open help",
            Self::SelectExpression => "Select and edit the expression",
            Self::CopyResult => "Copy result",
        }
    }

    fn default(self) -> &'static str {
        match self {
            Self::Page(Page::Calculator) => "Ctrl+1",
            Self::Page(Page::Converter) => "Ctrl+2",
            Self::Page(Page::Programmer) => "Ctrl+3",
            Self::Page(Page::Graph) => "Ctrl+4",
            Self::Page(Page::Formulas) => "Ctrl+5",
            Self::Page(Page::Notes) => "Ctrl+6",
            Self::Page(Page::Dates) => "Ctrl+7",
            Self::Page(Page::Currency) => "Ctrl+8",
            Self::ZoomIn => "Ctrl+Plus",
            Self::ZoomOut => "Ctrl+Minus",
            Self::ZoomReset => "Ctrl+0",
            Self::Settings => "Ctrl+Comma",
            Self::Help => "F1",
            Self::SelectExpression => "Ctrl+L",
            Self::CopyResult => "Ctrl+Shift+C",
        }
    }
}

pub(super) fn binding(saved: &BTreeMap<String, String>, command: Command) -> Option<&str> {
    let value = saved
        .get(command.id())
        .map_or(command.default(), String::as_str);
    (!value.is_empty()).then_some(value)
}

fn set(saved: &mut BTreeMap<String, String>, command: Command, key: Option<&str>) {
    if key == Some(command.default()) {
        saved.remove(command.id());
    } else {
        saved.insert(command.id().into(), key.unwrap_or_default().into());
    }
}

pub(super) fn assign(saved: &mut BTreeMap<String, String>, command: Command, key: Option<&str>) {
    if key.is_some() {
        for other in Command::ALL {
            if other != command && binding(saved, other) == key {
                set(saved, other, None);
            }
        }
    }
    set(saved, command, key);
}

pub(super) fn display(key: &str) -> String {
    let mut text = if cfg!(target_os = "macos") {
        key.replace("Ctrl+", "Cmd+")
    } else {
        key.to_owned()
    };
    for (name, symbol) in [
        ("Comma", ","),
        ("Period", "."),
        ("Plus", "+"),
        ("Minus", "−"),
    ] {
        if let Some(prefix) = text.strip_suffix(name) {
            text = format!("{prefix}{symbol}");
        }
    }
    text
}

fn key_name(keystroke: &Keystroke) -> String {
    let m = keystroke.modifiers;
    let key = match keystroke.key.as_str() {
        "=" | "+" if m.platform || m.control => "Plus".into(),
        "-" => "Minus".into(),
        "," => "Comma".into(),
        "." => "Period".into(),
        "left" => "ArrowLeft".into(),
        "right" => "ArrowRight".into(),
        "up" => "ArrowUp".into(),
        "down" => "ArrowDown".into(),
        "pageup" => "PageUp".into(),
        "pagedown" => "PageDown".into(),
        "backspace" => "Backspace".into(),
        "delete" => "Delete".into(),
        "home" => "Home".into(),
        "end" => "End".into(),
        "space" => "Space".into(),
        key => key.to_ascii_uppercase(),
    };
    let mut prefix = String::new();
    if m.platform || m.control {
        prefix.push_str("Ctrl+");
    }
    if m.alt {
        prefix.push_str("Alt+");
    }
    if m.shift && key != "Plus" {
        prefix.push_str("Shift+");
    }
    prefix.push_str(&key);
    prefix
}

impl Calc {
    fn can_step_history(&self, window: &Window, cx: &Context<Self>) -> bool {
        self.panel == Panel::Workspace
            && self.page == Page::Calculator
            && !self.show_welcome
            && self.shortcut_capture.is_none()
            && !self.search.read(cx).focus_handle(cx).is_focused(window)
            && !self.notebook.entries.is_empty()
    }

    fn step_history(&mut self, up: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.can_step_history(window, cx) {
            return false;
        }
        let entries = &self.notebook.entries;
        if up {
            let next = match self.history_cursor {
                None => {
                    let draft = if self.committed.is_some() {
                        String::new()
                    } else {
                        self.expression.read(cx).value().to_string()
                    };
                    self.history_draft = Some(draft);
                    entries.len() - 1
                }
                Some(index) => index.min(entries.len().saturating_sub(1)).saturating_sub(1),
            };
            self.history_cursor = Some(next);
            self.committed = None;
            Self::set(
                &self.expression,
                entries[next].expression.clone(),
                window,
                cx,
            );
            self.focus_expression(window, cx);
            true
        } else if let Some(index) = self.history_cursor {
            if index + 1 < entries.len() {
                let next = index + 1;
                self.history_cursor = Some(next);
                self.committed = None;
                Self::set(
                    &self.expression,
                    entries[next].expression.clone(),
                    window,
                    cx,
                );
            } else {
                self.history_cursor = None;
                self.committed = None;
                let draft = self.history_draft.take().unwrap_or_default();
                Self::set(&self.expression, draft, window, cx);
            }
            self.focus_expression(window, cx);
            true
        } else {
            false
        }
    }

    pub(super) fn on_delete_action(
        &mut self,
        _: &Delete,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(command) = self.shortcut_capture
            && !self.show_welcome
        {
            assign(&mut self.notebook.shortcuts, command, None);
            self.shortcut_capture = None;
            self.save();
            cx.stop_propagation();
            cx.notify();
            return;
        }
        if self.panel == Panel::Workspace
            && self.page == Page::Calculator
            && !self.show_welcome
            && !self.search.read(cx).focus_handle(cx).is_focused(window)
        {
            self.flash_key("clear_entry", cx);
            self.calc_action("clear_entry", window, cx);
            cx.stop_propagation();
            cx.notify();
        }
    }

    pub(super) fn on_move_up_action(
        &mut self,
        _: &MoveUp,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.step_history(true, window, cx) {
            cx.stop_propagation();
            cx.notify();
        }
    }

    pub(super) fn on_move_down_action(
        &mut self,
        _: &MoveDown,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.step_history(false, window, cx) {
            cx.stop_propagation();
            cx.notify();
        }
    }

    pub fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.handle_key(&event.keystroke, window, cx) {
            window.prevent_default();
            cx.stop_propagation();
            cx.notify();
        }
    }

    fn handle_key(
        &mut self,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        let m = keystroke.modifiers;
        let search_focused = self.search.read(cx).focus_handle(cx).is_focused(window);
        let text_preview = keystroke
            .key_char
            .as_deref()
            .or_else(|| (key.len() == 1).then_some(key));
        if self.panel == Panel::Workspace
            && self.page == Page::Calculator
            && !self.show_welcome
            && self.shortcut_capture.is_none()
            && !m.control
            && !m.platform
            && !m.alt
            && !search_focused
            && let Some(action) = calc_key_action(key, text_preview)
        {
            self.flash_key(action, cx);
        }
        if key == "tab" && !m.control && !m.platform && !m.alt && self.shortcut_capture.is_none() {
            if m.shift {
                window.focus_prev();
            } else {
                window.focus_next();
            }
            return true;
        }
        let name = key_name(keystroke);
        if let Some(command) = self.shortcut_capture
            && !self.show_welcome
        {
            if key == "escape" {
                self.shortcut_capture = None;
            } else if key == "delete" && m == gpui::Modifiers::default() {
                assign(&mut self.notebook.shortcuts, command, None);
                self.shortcut_capture = None;
                self.save();
            } else if !matches!(
                key,
                "tab" | "enter" | "shift" | "control" | "alt" | "cmd" | "win"
            ) && (m.control
                || m.platform
                || m.alt
                || key
                    .strip_prefix('f')
                    .is_some_and(|s| s.parse::<u8>().is_ok()))
            {
                assign(&mut self.notebook.shortcuts, command, Some(&name));
                self.shortcut_capture = None;
                self.save();
            }
            return true;
        }
        if !self.show_welcome
            && let Some(command) = Command::ALL
                .into_iter()
                .find(|&command| binding(&self.notebook.shortcuts, command) == Some(&name))
        {
            match command {
                Command::Page(page) => self.open_page(page, window, cx),
                Command::Settings => self.open_panel(Panel::Settings, window, cx),
                Command::Help => self.open_panel(Panel::Help, window, cx),
                Command::ZoomIn => self.notebook.step_zoom(1),
                Command::ZoomOut => self.notebook.step_zoom(-1),
                Command::ZoomReset => self.notebook.zoom = 1.,
                Command::SelectExpression => {
                    self.open_page(Page::Calculator, window, cx);
                    self.committed = None;
                    window.dispatch_action(Box::new(SelectAll), cx);
                }
                Command::CopyResult => self.copy_result(cx),
            }
            return true;
        }
        if key == "escape" {
            if self.show_welcome {
                self.finish_welcome(window, cx);
                return true;
            }
            if self.pending_history.take().is_some() {
                return true;
            }
            if search_focused && !self.search.read(cx).value().is_empty() {
                Self::set(&self.search, "", window, cx);
                return true;
            }
            if search_focused {
                self.focus_expression(window, cx);
                return true;
            }
            if self.panel != Panel::Workspace {
                self.open_panel(self.panel, window, cx);
                return true;
            }
            if self.draft_form.take().is_some() || self.unit_menu.take().is_some() {
                return true;
            }
            if self.page == Page::Calculator {
                self.clear_expression(window, cx);
                return true;
            }
        }
        if self.panel == Panel::Workspace
            && !self.show_welcome
            && self.page == Page::Graph
            && self.focus.is_focused(window)
            && !m.control
            && !m.platform
            && !m.alt
        {
            match key {
                "home" => {
                    self.view = calculator_rs::plot::Viewport::default();
                    self.graph_hover = None;
                    self.graph_hover_px = None;
                    self.graph_drag = None;
                    return true;
                }
                "=" | "+" => {
                    self.zoom_graph(0.8);
                    return true;
                }
                "-" => {
                    self.zoom_graph(1.25);
                    return true;
                }
                _ => {}
            }
            let pan = match key {
                "left" => Some((-0.1, 0.)),
                "right" => Some((0.1, 0.)),
                "up" => Some((0., 0.1)),
                "down" => Some((0., -0.1)),
                _ => None,
            };
            if let Some((dx, dy)) = pan {
                self.view.pan(dx, dy);
                self.graph_hover = None;
                self.graph_hover_px = None;
                return true;
            }
        }
        if key == "f9"
            && !m.control
            && !m.platform
            && !m.alt
            && self.panel == Panel::Workspace
            && self.page == Page::Calculator
            && !self.show_welcome
            && !search_focused
        {
            self.calc_action("negate", window, cx);
            return true;
        }
        if matches!(key, "delete" | "clear")
            && !m.control
            && !m.platform
            && !m.alt
            && self.panel == Panel::Workspace
            && self.page == Page::Calculator
            && !self.show_welcome
            && !search_focused
        {
            self.calc_action("clear_entry", window, cx);
            return true;
        }
        if matches!(key, "up" | "down")
            && !m.control
            && !m.platform
            && !m.alt
            && !search_focused
            && self.step_history(key == "up", window, cx)
        {
            return true;
        }
        let text = keystroke
            .key_char
            .as_deref()
            .or_else(|| (key.len() == 1).then_some(key));
        if text == Some("±")
            && !m.control
            && !m.platform
            && !m.alt
            && self.panel == Panel::Workspace
            && self.page == Page::Calculator
            && !self.show_welcome
            && !search_focused
        {
            self.calc_action("negate", window, cx);
            return true;
        }
        if self.panel != Panel::Workspace
            || self.page != Page::Calculator
            || self.show_welcome
            || search_focused
        {
            return false;
        }
        let editor = self.expression.read(cx).focus_handle(cx).is_focused(window);
        if !editor && !self.focus.is_focused(window) {
            return false;
        }
        if (m.control || m.platform) && !m.shift && !m.alt && key == "v" && self.committed.is_some()
        {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                self.insert(text.lines().next().unwrap_or_default(), window, cx);
            }
            return true;
        }
        if m.control || m.platform || m.alt {
            return false;
        }
        if key == "backspace" && !editor {
            self.calc_action("backspace", window, cx);
            return true;
        }
        if key == "enter" && !editor {
            self.calculate(window, cx);
            return true;
        }
        if text == Some("=") {
            let expression = self.expression.read(cx).value();
            let comparison = expression.trim_end().ends_with(['<', '>', '!', '=']);
            let assignment = calculator_rs::model::check_variable_name(expression.trim()).is_ok();
            if self.committed.is_some() || !(comparison || assignment) {
                self.calculate(window, cx);
                return true;
            }
        }
        if let Some(text) = text.filter(|text| !text.chars().any(char::is_control))
            && (self.committed.is_some() || !editor)
        {
            self.insert(text, window, cx);
            return true;
        }
        false
    }
}

fn calc_key_action(key: &str, text: Option<&str>) -> Option<&'static str> {
    match key {
        "enter" => return Some("equals"),
        "backspace" => return Some("backspace"),
        "delete" | "clear" => return Some("clear_entry"),
        "escape" => return Some("clear"),
        "f9" => return Some("negate"),
        _ => {}
    }
    match text {
        Some("0") => Some("0"),
        Some("1") => Some("1"),
        Some("2") => Some("2"),
        Some("3") => Some("3"),
        Some("4") => Some("4"),
        Some("5") => Some("5"),
        Some("6") => Some("6"),
        Some("7") => Some("7"),
        Some("8") => Some("8"),
        Some("9") => Some("9"),
        Some(".") | Some(",") => Some("decimal"),
        Some("+") => Some("+"),
        Some("-") | Some("−") => Some("-"),
        Some("*") | Some("×") => Some("*"),
        Some("/") | Some("÷") => Some("/"),
        Some("(") => Some("("),
        Some(")") => Some(")"),
        Some("%") => Some("%"),
        Some("!") => Some("!"),
        Some("^") => Some("^"),
        Some("=") => Some("equals"),
        Some("±") => Some("negate"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assigning_an_existing_shortcut_unbinds_the_previous_command() {
        let mut saved = BTreeMap::new();
        assign(&mut saved, Command::Help, Some("Ctrl+1"));
        assert_eq!(binding(&saved, Command::Page(Page::Calculator)), None);
        assert_eq!(binding(&saved, Command::Help), Some("Ctrl+1"));
        assign(&mut saved, Command::Help, Some("F1"));
        assert!(!saved.contains_key("help"));
    }
}
