# Statera theme system

Statera has exactly two modes: Dark and Light. `apps/statera-desktop/src/theme.rs` defines semantic tokens for application background, sidebar, surfaces, borders, text hierarchy, interactive accent, error states, and scientific chart colors. Components and chart painters consume these tokens instead of maintaining their own color constants.

Dark uses neutral surfaces based on `#1F1F1F` and a darker `#181818` sidebar. Light uses a white workspace and `#F8F8F8` sidebar. Both use a restrained blue accent; chart blue/green/orange are reserved for distinct data and reference series. There are no gradients or card shadows.

The hamburger menu exposes a theme switch. The selected mode is saved as `dark` or `light` in `XDG_CONFIG_HOME/statera/theme` on Linux, or `~/.config/statera/theme` if XDG is absent. On Windows, `%APPDATA%/Statera/theme` is used. GPUI's global preference and `refresh_windows` update all open windows without restarting. A save failure is reported in the UI rather than silently changing only the current session.

Unit tests verify palette hierarchy and preference file round trips. Visual checks were made on Ubuntu GNOME/XWayland; Windows and macOS appearance still requires platform runs.
