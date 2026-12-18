//! Log (#3810): recent log output, kept so it can be read and copied.
//! Help › Log… and a click on the status bar log button open the window; the
//! control channel reads them as `ui.log`.

use egui::RichText;
use serde_json::{Value, json};

use crate::SolveApp;
use solidcraft_theme::Tokens;

#[derive(Default)]
pub struct LogWindow {
    pub open: bool,
}

impl LogWindow {
    pub fn lines(&self, app: &SolveApp) -> Vec<String> {
        let lines = crate::log_file::tail(200, 100_000);
        if lines.is_empty() {
            app.messages.iter().map(|m| format!("{}{}", if m.error { "error: " } else { "" }, m.text)).collect()
        } else {
            lines
        }
    }
}

pub fn control(app: &mut SolveApp, p: &Value) -> Value {
    if let Some(open) = p.get("open").and_then(Value::as_bool) {
        app.log_window.open = open;
    }
    let lines = app.log_window.lines(app);
    json!({ "log": lines, "open": app.log_window.open })
}

pub fn show(app: &mut SolveApp, ctx: &egui::Context) {
    if !app.log_window.open {
        return;
    }
    let t = Tokens::get();
    let lines = app.log_window.lines(app);
    let (closed, _) = crate::ui_kit::Window::new(egui::Id::unique("sc_log"), "log", tr!("log.title")).fields().actions("", "", None).show(
        ctx,
        true,
        |ui| {
            ui.horizontal(|ui| {
                let copy = crate::ui_kit::button(ui, tr!("log.copy_all"), crate::ui_kit::Button::Enabled(!lines.is_empty()));
                crate::scenario::publish_handle("log:copy", copy.rect.center());
                if copy.clicked() {
                    ctx.copy_text(lines.join("\n"));
                }
            });
            ui.separator();
            if lines.is_empty() {
                ui.label(RichText::new(tr!("log.none")).color(t.text_dim));
                return;
            }
            egui::ScrollArea::vertical().max_height(solidcraft_theme::Tokens::get().form_card_width).auto_shrink([false, true]).show(ui, |ui| {
                for line in lines.iter().rev() {
                    ui.horizontal_top(|ui| {
                        let text = RichText::new(line).color(t.text);
                        ui.add(egui::Label::new(text).wrap().selectable(true));
                    });
                }
            });
        },
    );
    if closed {
        app.log_window.open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_window_opens_and_copies() {
        use serde_json::json;
        let mut h = crate::scenario::Harness::new();
        h.app.home.open = false;
        h.app.set_status("Test status message", false);
        h.frames(2);
        let log_btn = crate::scenario::handle_at("status:log").expect("status:log button should be present");
        h.call("ui.click", json!({"x": log_btn.x, "y": log_btn.y}));
        h.frames(2);
        assert!(h.app.log_window.open, "a click on the log status button opens the log window");
        assert!(crate::scenario::handle_at("log:copy").is_some());
        let out = h.call("ui.log", json!({}));
        let logs: Vec<&str> = out["result"]["log"].as_array().into_iter().flatten().filter_map(|m| m.as_str()).collect();
        assert!(!logs.is_empty(), "{out}");
        let out = h.call("ui.log", json!({"open": false}));
        assert_eq!(out["result"]["open"].as_bool(), Some(false));
    }
}
