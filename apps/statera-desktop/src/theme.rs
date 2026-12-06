//! Shared semantic desktop tokens and persisted two-mode preference.
use gpui::{App, Global};
use std::{fs, io, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}
impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }
    pub fn opposite(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub background: u32,
    pub sidebar: u32,
    pub surface: u32,
    pub surface_secondary: u32,
    pub surface_elevated: u32,
    pub surface_hover: u32,
    pub border: u32,
    pub text_primary: u32,
    pub text_secondary: u32,
    pub text_muted: u32,
    pub accent: u32,
    pub accent_hover: u32,
    pub accent_text: u32,
    pub success: u32,
    pub warning: u32,
    pub error: u32,
    pub error_surface: u32,
    pub chart_background: u32,
    pub chart_grid: u32,
    pub chart_axis: u32,
    pub chart_primary: u32,
    pub chart_comparison: u32,
    pub chart_secondary: u32,
    pub chart_error: u32,
    pub chart_selection: u32,
}
impl ThemeMode {
    pub fn palette(self) -> Palette {
        match self {
            Self::Dark => Palette {
                background: 0x1f1f1f,
                sidebar: 0x181818,
                surface: 0x1f1f1f,
                surface_secondary: 0x252526,
                surface_elevated: 0x2d2d2d,
                surface_hover: 0x2a2d2e,
                border: 0x3c3c3c,
                text_primary: 0xcccccc,
                text_secondary: 0x9d9d9d,
                text_muted: 0x6e7681,
                accent: 0x007acc,
                accent_hover: 0x1177bb,
                accent_text: 0xffffff,
                success: 0x4ec9a0,
                warning: 0xd7ba7d,
                error: 0xf48771,
                error_surface: 0x3b2929,
                chart_background: 0x1f1f1f,
                chart_grid: 0x343434,
                chart_axis: 0x858585,
                chart_primary: 0x4da8e8,
                chart_comparison: 0xd9a15a,
                chart_secondary: 0x68b89c,
                chart_error: 0xe07770,
                chart_selection: 0xd9a15a,
            },
            Self::Light => Palette {
                background: 0xffffff,
                sidebar: 0xf8f8f8,
                surface: 0xffffff,
                surface_secondary: 0xf3f3f3,
                surface_elevated: 0xffffff,
                surface_hover: 0xe8e8e8,
                border: 0xd4d4d4,
                text_primary: 0x3b3b3b,
                text_secondary: 0x616161,
                text_muted: 0x858585,
                accent: 0x007acc,
                accent_hover: 0x005a9e,
                accent_text: 0xffffff,
                success: 0x248265,
                warning: 0x9b6918,
                error: 0xb34137,
                error_surface: 0xffeeee,
                chart_background: 0xffffff,
                chart_grid: 0xe5e5e5,
                chart_axis: 0x777777,
                chart_primary: 0x006ab1,
                chart_comparison: 0xb66c20,
                chart_secondary: 0x258264,
                chart_error: 0xb34137,
                chart_selection: 0xb66c20,
            },
        }
    }
}

#[derive(Clone, Copy)]
pub struct ThemePreference {
    pub mode: ThemeMode,
}
impl Global for ThemePreference {}

fn config_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    if let Some(root) = std::env::var_os("APPDATA") {
        return Some(PathBuf::from(root).join("Statera").join("theme"));
    }
    #[cfg(not(target_os = "windows"))]
    if let Some(root) = std::env::var_os("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(root).join("statera").join("theme"));
    }
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join(".config")
            .join("statera")
            .join("theme")
    })
}

fn read_mode(path: &std::path::Path) -> ThemeMode {
    match fs::read_to_string(path).ok().as_deref().map(str::trim) {
        Some("light") => ThemeMode::Light,
        _ => ThemeMode::Dark,
    }
}
fn write_mode(path: &std::path::Path, mode: ThemeMode) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        path,
        match mode {
            ThemeMode::Dark => "dark\n",
            ThemeMode::Light => "light\n",
        },
    )
}

pub fn initialize(cx: &mut App) {
    let mode = config_path().map_or(ThemeMode::Dark, |path| read_mode(&path));
    cx.set_global(ThemePreference { mode });
}
pub fn mode(cx: &App) -> ThemeMode {
    cx.global::<ThemePreference>().mode
}
pub fn palette(cx: &App) -> Palette {
    mode(cx).palette()
}
pub fn select(cx: &mut App, mode: ThemeMode) -> io::Result<()> {
    let path = config_path().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "configuration directory unavailable",
        )
    })?;
    write_mode(&path, mode)?;
    cx.set_global(ThemePreference { mode });
    cx.refresh_windows();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exactly_two_palettes_have_distinct_hierarchy() {
        let dark = ThemeMode::Dark.palette();
        let light = ThemeMode::Light.palette();
        assert_eq!(ThemeMode::Dark.opposite(), ThemeMode::Light);
        assert_eq!(ThemeMode::Light.opposite(), ThemeMode::Dark);
        assert_ne!(dark.background, light.background);
        assert_ne!(dark.sidebar, dark.surface);
        assert_ne!(light.sidebar, light.surface);
        assert_ne!(dark.chart_grid, dark.chart_background);
        assert_ne!(light.chart_grid, light.chart_background);
    }
    #[test]
    fn preference_round_trip() {
        let path = std::env::temp_dir().join(format!("statera-theme-test-{}", std::process::id()));
        write_mode(&path, ThemeMode::Light).unwrap();
        assert_eq!(read_mode(&path), ThemeMode::Light);
        write_mode(&path, ThemeMode::Dark).unwrap();
        assert_eq!(read_mode(&path), ThemeMode::Dark);
        let _ = fs::remove_file(path);
    }
}
