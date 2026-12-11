//! What the page needs to draw its own title bar (docs/style-guide.md,
//! "Title bar"): which system it runs on, and whether a tiling window
//! manager arranges the windows, where minimise and maximise buttons mean
//! nothing and are left out.

use serde::Serialize;

/// Sent to the page as `{ "platform": "linux", "tiling": false }`.
#[derive(Serialize)]
pub struct WindowFrame {
    platform: &'static str,
    tiling: bool,
}

/// Tiling window managers, as they name themselves in the session's
/// environment (`XDG_CURRENT_DESKTOP` and similar), in lower case.
const TILING: &[&str] = &[
    "hyprland",
    "sway",
    "i3",
    "niri",
    "river",
    "bspwm",
    "dwm",
    "awesome",
    "qtile",
    "xmonad",
    "herbstluftwm",
    "leftwm",
    "spectrwm",
    "cosmic-comp",
];

/// Variables only a tiling window manager sets.
const TILING_SOCKETS: &[&str] = &[
    "HYPRLAND_INSTANCE_SIGNATURE",
    "SWAYSOCK",
    "I3SOCK",
    "NIRI_SOCKET",
];

#[tauri::command]
pub fn window_frame() -> WindowFrame {
    // `cfg!` is decided when the app is compiled, so each build knows its
    // own system without asking at run time.
    let platform = if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    };
    WindowFrame {
        platform,
        tiling: platform == "linux" && is_tiling(|name| std::env::var(name).ok()),
    }
}

/// `read` looks up an environment variable; passed in so tests can give
/// their own environment.
fn is_tiling(read: impl Fn(&str) -> Option<String>) -> bool {
    if TILING_SOCKETS.iter().any(|name| read(name).is_some()) {
        return true;
    }
    [
        "XDG_CURRENT_DESKTOP",
        "XDG_SESSION_DESKTOP",
        "DESKTOP_SESSION",
    ]
    .iter()
    .filter_map(|name| read(name))
    // XDG_CURRENT_DESKTOP may list several names: "sway:wlroots".
    .flat_map(|value| {
        value
            .split(':')
            .map(|part| part.trim().to_lowercase())
            .collect::<Vec<_>>()
    })
    .any(|desktop| TILING.contains(&desktop.as_str()))
}

#[cfg(test)]
mod tests {
    use super::is_tiling;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        }
    }

    #[test]
    fn knows_tiling_window_managers() {
        assert!(is_tiling(env(&[("XDG_CURRENT_DESKTOP", "Hyprland")])));
        assert!(is_tiling(env(&[("XDG_CURRENT_DESKTOP", "sway:wlroots")])));
        assert!(is_tiling(env(&[("I3SOCK", "/run/user/1000/i3/ipc")])));
    }

    #[test]
    fn leaves_floating_desktops_alone() {
        assert!(!is_tiling(env(&[("XDG_CURRENT_DESKTOP", "GNOME")])));
        assert!(!is_tiling(env(&[
            ("XDG_CURRENT_DESKTOP", "KDE"),
            ("DESKTOP_SESSION", "plasma")
        ])));
        assert!(!is_tiling(env(&[])));
    }
}
