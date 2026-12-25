//! Native half of the window's look: the blurred macOS material behind the
//! title bar and the side panes, and the light / dark appearance it follows.
//! The page paints those areas see-through (`data-translucent` in
//! `tokens.css`) and keeps the chat, the editor and dialogs opaque.

use aictl_core::config;
use tauri::window::{Color, Effect, EffectState, EffectsBuilder};
use tauri::{AppHandle, Manager, Theme};

/// Translucent unless switched off explicitly.
fn is_translucent(value: Option<&str>) -> bool {
    !matches!(value.map(str::trim), Some("false" | "0"))
}

/// Same fallback as `applyAppearance` in the webview: dark. `None` follows
/// the system.
fn window_theme(value: Option<&str>) -> Option<Theme> {
    match value.map(str::trim) {
        Some("system") => None,
        Some("light") => Some(Theme::Light),
        _ => Some(Theme::Dark),
    }
}

/// Apply the saved appearance to the main window. Runs at startup and after
/// a change in Settings.
pub fn apply(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    // The material takes its tint from the window's appearance, so it has to
    // match the app's theme even when the system uses the other one.
    let theme = window_theme(config::config_get("AICTL_DESKTOP_THEME").as_deref());
    if let Err(e) = window.set_theme(theme) {
        eprintln!("failed to set the window theme: {e}");
    }
    let translucent = is_translucent(config::config_get("AICTL_DESKTOP_TRANSPARENCY").as_deref());
    let effects = translucent.then(|| {
        let _ = window.set_background_color(Some(Color(0, 0, 0, 0)));
        EffectsBuilder::new()
            .effect(Effect::Sidebar)
            .state(EffectState::FollowsWindowActiveState)
            .build()
    });
    if let Err(e) = window.set_effects(effects) {
        eprintln!("failed to set the window material: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translucent_unless_switched_off() {
        assert!(is_translucent(None));
        assert!(is_translucent(Some("true")));
        assert!(!is_translucent(Some("false")));
        assert!(!is_translucent(Some("0")));
    }

    #[test]
    fn window_theme_matches_the_setting() {
        assert_eq!(window_theme(None), Some(Theme::Dark));
        assert_eq!(window_theme(Some("light")), Some(Theme::Light));
        assert_eq!(window_theme(Some("system")), None);
    }
}
