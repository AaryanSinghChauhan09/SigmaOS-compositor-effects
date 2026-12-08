//! SigmaOS-compositor-effects — visual effect detection & audit.
//!
//! Detects the running compositor and reports which effects
//! (blur, transparency, shadows, animations) are configured,
//! by scanning known config files.

/// An effect's status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectState {
    Enabled,
    Disabled,
    Unknown,
}

/// Detected compositor.
#[derive(Debug, Clone)]
pub struct Compositor {
    pub name: &'static str,
    pub binary: &'static str,
    pub running: bool,
    pub config_paths: &'static [&'static str],
}

pub const COMPOSITORS: &[Compositor] = &[
    Compositor {
        name: "Hyprland",
        binary: "Hyprland",
        running: false,
        config_paths: &["~/.config/hypr/hyprland.conf", "/etc/hypr/hyprland.conf"],
    },
    Compositor {
        name: "KWin",
        binary: "kwin_wayland",
        running: false,
        config_paths: &["~/.config/kwinrc", "/etc/xdg/kwinrc"],
    },
    Compositor {
        name: "Mutter",
        binary: "mutter",
        running: false,
        config_paths: &["~/.config/mutter/"],
    },
    Compositor {
        name: "picom",
        binary: "picom",
        running: false,
        config_paths: &[
            "~/.config/picom.conf",
            "~/.config/picom/picom.conf",
            "/etc/xdg/picom.conf",
        ],
    },
    Compositor {
        name: "compton",
        binary: "compton",
        running: false,
        config_paths: &["~/.config/compton.conf", "/etc/xdg/compton.conf"],
    },
    Compositor {
        name: "Cinnamon",
        binary: "cinnamon",
        running: false,
        config_paths: &["~/.config/cinnamon/", "/usr/share/cinnamon/"],
    },
    Compositor {
        name: "labwc",
        binary: "labwc",
        running: false,
        config_paths: &["~/.config/labwc/rc.xml", "/etc/xdg/labwc/rc.xml"],
    },
    Compositor {
        name: "sway",
        binary: "sway",
        running: false,
        config_paths: &["~/.config/sway/config", "/etc/sway/config"],
    },
];

/// Detect running compositor by process scan.
pub fn detect_running() -> Vec<Compositor> {
    let procs = std::fs::read_to_string("/proc")
        .ok()
        .map(|_| proc_names())
        .unwrap_or_default();
    COMPOSITORS
        .iter()
        .map(|c| {
            let running = procs
                .iter()
                .any(|p| p == c.binary || p.starts_with(&format!("{} ", c.binary)));
            Compositor {
                name: c.name,
                binary: c.binary,
                running,
                config_paths: c.config_paths,
            }
        })
        .collect()
}

fn proc_names() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir("/proc") {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.chars().all(|c| c.is_ascii_digit()) {
                if let Ok(t) = std::fs::read_to_string(format!("/proc/{n}/comm")) {
                    out.push(t.trim().to_string());
                }
            }
        }
    }
    out
}

fn expand(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Ok(h) = std::env::var("HOME") {
            return format!("{h}/{rest}");
        }
    }
    path.to_string()
}

/// Read first existing config file for a compositor.
pub fn find_config(c: &Compositor) -> Option<(String, String)> {
    for p in c.config_paths {
        let real = expand(p);
        if std::path::Path::new(&real).is_file() {
            if let Ok(t) = std::fs::read_to_string(&real) {
                return Some((real, t));
            }
        }
        // dir path: look for obvious config inside
        if std::path::Path::new(&real).is_dir() {
            for cand in [
                "hyprland.conf",
                "picom.conf",
                "rc.xml",
                "config",
                "muffin.json",
            ] {
                let f = format!("{real}/{cand}");
                if let Ok(t) = std::fs::read_to_string(&f) {
                    return Some((f, t));
                }
            }
        }
    }
    None
}

/// Effect keys we audit.
pub const EFFECTS: &[&str] = &["blur", "opacity", "shadow", "animation", "fade"];

/// Scan config text for an effect keyword.
pub fn effect_state(config_text: &str, effect: &str) -> EffectState {
    let lower = config_text.to_lowercase();
    let key = effect.to_lowercase();
    // picom/compton: "blur = true", "opacity-rule", kwinrc: "Blur=true" in [Windows]
    for line in lower.lines() {
        let t = line.trim();
        if t.starts_with('#') {
            continue;
        }
        if t.contains(&key) {
            if t.contains("= true")
                || t.contains("=true")
                || t.contains("enabled")
                || t.contains("true")
            {
                return EffectState::Enabled;
            }
            if t.contains("= false") || t.contains("=false") || t.contains("disabled") {
                return EffectState::Disabled;
            }
        }
    }
    EffectState::Unknown
}

/// Full report: running compositor + effect states.
pub fn report() -> Vec<(String, EffectState)> {
    let mut out = Vec::new();
    for c in detect_running().iter().filter(|c| c.running) {
        if let Some((path, text)) = find_config(c) {
            for e in EFFECTS {
                out.push((format!("{}:{}", c.name, e), effect_state(&text, e)));
            }
            let _ = path;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picom_blur_parse() {
        let t = "corner-radius = 12;\nblur = true;\nopacity-rule = [\"80:class_g = 'Xarch'\"];\nshadow = false;\n";
        assert_eq!(effect_state(t, "blur"), EffectState::Enabled);
        assert_eq!(effect_state(t, "shadow"), EffectState::Disabled);
    }

    #[test]
    fn kwin_blur() {
        let t = "[Windows]\nBlur=true\nOpaqueMoveEnabled=false\n";
        assert_eq!(effect_state(t, "blur"), EffectState::Enabled);
    }

    #[test]
    fn detect_finds_something_or_empty_ok() {
        let v = detect_running();
        assert_eq!(v.len(), COMPOSITORS.len());
    }
}
