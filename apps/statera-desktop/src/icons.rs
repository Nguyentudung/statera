//! Small embedded Lucide SVG assets for general desktop controls.
use gpui::{AssetSource, Result, SharedString, Styled, Svg, px, rgb, svg};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiIcon {
    Menu,
    Minimize,
    Maximize,
    Restore,
    Close,
}
impl UiIcon {
    pub const ALL: [Self; 5] = [
        Self::Menu,
        Self::Minimize,
        Self::Maximize,
        Self::Restore,
        Self::Close,
    ];
    pub const fn path(self) -> &'static str {
        match self {
            Self::Menu => "lucide/menu.svg",
            Self::Minimize => "lucide/minus.svg",
            Self::Maximize => "lucide/square.svg",
            Self::Restore => "lucide/copy.svg",
            Self::Close => "lucide/x.svg",
        }
    }
}
pub fn ui(icon: UiIcon, size: f32, ink: u32) -> Svg {
    svg()
        .path(icon.path())
        .w(px(size))
        .h(px(size))
        .text_color(rgb(ink))
}

pub struct Icons;
impl AssetSource for Icons {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: &'static [u8] = match path {
            "lucide/menu.svg" => include_bytes!("../assets/icons/lucide/menu.svg"),
            "lucide/minus.svg" => include_bytes!("../assets/icons/lucide/minus.svg"),
            "lucide/square.svg" => include_bytes!("../assets/icons/lucide/square.svg"),
            "lucide/copy.svg" => include_bytes!("../assets/icons/lucide/copy.svg"),
            "lucide/x.svg" => include_bytes!("../assets/icons/lucide/x.svg"),
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(bytes)))
    }
    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(UiIcon::ALL
            .into_iter()
            .map(UiIcon::path)
            .filter(|name| name.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_icons_are_embedded() {
        for path in UiIcon::ALL.into_iter().map(UiIcon::path) {
            let bytes = Icons.load(path).unwrap().unwrap();
            assert!(std::str::from_utf8(&bytes).unwrap().contains("<svg"));
        }
    }
}
