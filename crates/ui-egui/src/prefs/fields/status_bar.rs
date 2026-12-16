//! Stored preferences on the Status Bar page (`PAGE_STATUS_BAR`).
//!
//! Each entry is one field of `Prefs`, in `preference_settings!`'s form:
//! `field: Type = default, PAGE[, accept(range)][ => control(...)];`. Add a new preference
//! to the file of the page whose Defaults resets it, in alphabetical order by field name, so
//! two new preferences rarely land on the same line.

macro_rules! status_bar_preferences {
    ($next:ident $(, $rest:ident)* ; $($fields:tt)*) => {
        $next! { $($rest),* ; $($fields)*
            /// Show or hide the status bar.
            status_bar: bool = true, PAGE_STATUS_BAR;
            /// Show or hide AI and Report buttons in the status bar.
            status_bar_ai_report: bool = true, PAGE_STATUS_BAR;
            /// Start the status bar collapsed.
            status_bar_collapsed: bool = false, PAGE_STATUS_BAR;
            /// Show or hide workspace info, units and navigation in the status bar.
            status_bar_info: bool = true, PAGE_STATUS_BAR;
            /// Show or hide system load meters (RAM, CPU, GPU) in the status bar.
            status_bar_meters: bool = true, PAGE_STATUS_BAR;
            /// Status bar metrics refresh frequency in seconds (0.5s up to 2.0s).
            status_bar_refresh_secs: f32 = 1.0, PAGE_STATUS_BAR, accept(0.5..=2.0);
            /// Show or hide viewport tools and pick modes in the status bar.
            status_bar_tools: bool = true, PAGE_STATUS_BAR;
        }
    };
}
