//! Log (#3810): recent log output, kept so it can be read and copied.
//! Help › Log… and a click on the status bar log button open the window; the
//! control channel reads them as `ui.log`.

use egui::RichText;
use serde_json::{Value, json};

use crate::SolveApp;
use tanit_theme::Tokens;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LogLevelFilter {
    #[default]
    All,
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevelFilter {
    pub fn name(&self) -> &'static str {
        match self {
            LogLevelFilter::All => "All",
            LogLevelFilter::Trace => "Trace",
            LogLevelFilter::Debug => "Debug",
            LogLevelFilter::Info => "Info",
            LogLevelFilter::Warn => "Warn",
            LogLevelFilter::Error => "Error",
        }
    }

    pub fn matches(&self, level_str: &str) -> bool {
        let l = level_str.to_lowercase();
        match self {
            LogLevelFilter::All => true,
            LogLevelFilter::Trace => l == "trace",
            LogLevelFilter::Debug => l == "debug" || l == "trace",
            LogLevelFilter::Info => l == "info" || l == "debug" || l == "trace",
            LogLevelFilter::Warn => l == "warn" || l == "info" || l == "debug" || l == "trace",
            LogLevelFilter::Error => l == "error",
        }
    }
}

pub struct LogWindow {
    pub open: bool,
    pub paused: bool,
    pub auto_scroll: bool,
    pub search_query: String,
    pub level_filter: LogLevelFilter,
    pub paused_buffer: Vec<crate::log_file::LogEntry>,
    pub displayed_entries: Vec<crate::log_file::LogEntry>,
}

impl Default for LogWindow {
    fn default() -> Self {
        Self {
            open: false,
            paused: false,
            auto_scroll: true,
            search_query: String::new(),
            level_filter: LogLevelFilter::All,
            paused_buffer: Vec::new(),
            displayed_entries: Vec::new(),
        }
    }
}

impl LogWindow {
    pub fn sync_logs(&mut self) {
        let memory = crate::log_file::get_memory_logs();
        if self.paused {
            let current_len = self.displayed_entries.len() + self.paused_buffer.len();
            if memory.len() > current_len {
                let new_items = memory.iter().skip(current_len).cloned();
                self.paused_buffer.extend(new_items);
            }
        } else {
            if !self.paused_buffer.is_empty() {
                self.displayed_entries.append(&mut self.paused_buffer);
            }
            if memory.is_empty() {
                let disk_lines = crate::log_file::tail(1000, 200_000);
                self.displayed_entries = disk_lines
                    .into_iter()
                    .map(|l| crate::log_file::LogEntry { timestamp: String::new(), level: "info".to_string(), target: String::new(), message: l })
                    .collect();
            } else {
                self.displayed_entries = memory;
            }
        }
    }

    pub fn lines(&self, app: &SolveApp) -> Vec<String> {
        let memory = crate::log_file::get_memory_logs();
        let lines: Vec<String> = if memory.is_empty() {
            crate::log_file::tail(500, 200_000)
        } else {
            memory.iter().map(|e| format!("{} [{} {}] {}", e.timestamp, e.level, e.target, e.message)).collect()
        };
        if lines.is_empty() { app.messages.iter().map(|m| format!("{}{}", if m.error { "error: " } else { "" }, m.text)).collect() } else { lines }
    }
}

pub fn control(app: &mut SolveApp, p: &Value) -> Value {
    if let Some(open) = p.get("open").and_then(Value::as_bool) {
        app.log_window.open = open;
    }
    if let Some(paused) = p.get("paused").and_then(Value::as_bool) {
        app.log_window.paused = paused;
    }
    let lines = app.log_window.lines(app);
    json!({ "log": lines, "open": app.log_window.open, "paused": app.log_window.paused })
}

pub fn show(app: &mut SolveApp, ctx: &egui::Context) {
    if !app.log_window.open {
        return;
    }
    app.log_window.sync_logs();
    let t = Tokens::get();

    let (closed, _) =
        crate::ui_kit::Window::new(egui::Id::unique("sc_log"), "log", tr!("log.title")).fields().actions("", "", None).show(ctx, true, |ui| {
            ui.horizontal(|ui| {
                let pause_label = if app.log_window.paused { "▶ Resume" } else { "⏸ Pause" };
                if ui.button(pause_label).clicked() {
                    app.log_window.paused = !app.log_window.paused;
                    if !app.log_window.paused && !app.log_window.paused_buffer.is_empty() {
                        app.log_window.displayed_entries.append(&mut app.log_window.paused_buffer);
                    }
                }

                ui.checkbox(&mut app.log_window.auto_scroll, "Auto-scroll");

                if ui.button("Clear View").clicked() {
                    app.log_window.displayed_entries.clear();
                    app.log_window.paused_buffer.clear();
                    crate::log_file::clear_memory_logs();
                }

                if ui.button("Refresh").clicked() {
                    app.log_window.sync_logs();
                }

                let lines_to_copy: Vec<String> =
                    app.log_window.displayed_entries.iter().map(|e| format!("{} [{} {}] {}", e.timestamp, e.level, e.target, e.message)).collect();
                let copy = crate::ui_kit::button(ui, tr!("log.copy_all"), crate::ui_kit::Button::Enabled(!lines_to_copy.is_empty()));
                crate::scenario::publish_handle("log:copy", copy.rect.center());
                if copy.clicked() {
                    ctx.copy_text(lines_to_copy.join("\n"));
                }

                if ui.button("Export…").clicked() {
                    let text = lines_to_copy.join("\n");
                    ctx.copy_text(text);
                    app.set_status("Log copied to clipboard for export.", false);
                }
            });

            ui.horizontal(|ui| {
                ui.label("Search:");
                ui.add(egui::TextEdit::singleline(&mut app.log_window.search_query).hint_text("Filter log messages..."));

                ui.label("Level:");
                egui::ComboBox::from_id_salt("log_level_filter").selected_text(app.log_window.level_filter.name()).show_ui(ui, |ui| {
                    for filter in [
                        LogLevelFilter::All,
                        LogLevelFilter::Trace,
                        LogLevelFilter::Debug,
                        LogLevelFilter::Info,
                        LogLevelFilter::Warn,
                        LogLevelFilter::Error,
                    ] {
                        ui.selectable_value(&mut app.log_window.level_filter, filter, filter.name());
                    }
                });
            });

            ui.separator();

            let entries = &app.log_window.displayed_entries;
            if entries.is_empty() {
                ui.label(RichText::new(tr!("log.none")).color(t.text_dim));
                return;
            }

            let query = app.log_window.search_query.to_lowercase();
            let filtered: Vec<&crate::log_file::LogEntry> = entries
                .iter()
                .filter(|e| {
                    if !app.log_window.level_filter.matches(&e.level) {
                        return false;
                    }
                    if !query.is_empty() {
                        let combined = format!("{} {} {}", e.timestamp, e.target, e.message).to_lowercase();
                        if !combined.contains(&query) {
                            return false;
                        }
                    }
                    true
                })
                .collect();

            if filtered.is_empty() {
                ui.label(RichText::new("No matching log entries.").color(t.text_dim));
                return;
            }

            let height = ui.available_height().max(200.0);
            egui::ScrollArea::vertical().max_height(height).auto_shrink([false, false]).stick_to_bottom(app.log_window.auto_scroll).show(ui, |ui| {
                for entry in filtered {
                    ui.horizontal_top(|ui| {
                        let level_lower = entry.level.to_lowercase();
                        let level_color = if level_lower.contains("error") {
                            egui::Color32::RED
                        } else if level_lower.contains("warn") {
                            egui::Color32::YELLOW
                        } else if level_lower.contains("debug") {
                            t.text_dim
                        } else if level_lower.contains("trace") {
                            egui::Color32::GRAY
                        } else {
                            t.text
                        };
                        let line_str = format!("{} [{} {}] {}", entry.timestamp, entry.level, entry.target, entry.message);
                        let text = RichText::new(line_str).color(level_color);
                        ui.add(egui::Label::new(text).wrap().selectable(true));
                    });
                }
            });
        });
    if closed {
        app.log_window.open = false;
    }
}

#[cfg(test)]
mod tests {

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
