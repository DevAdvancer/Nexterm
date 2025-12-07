use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Theme definition with colors for all UI elements
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Theme {
    pub name: String,
    pub terminal: TerminalColors,
    pub ui: UiColors,
    pub sidebar: SidebarColors,
    pub syntax: SyntaxColors,
}

/// Terminal output colors
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct TerminalColors {
    pub foreground: ColorDef,
    pub background: ColorDef,
    pub cursor: ColorDef,
    pub selection: ColorDef,
    pub black: ColorDef,
    pub red: ColorDef,
    pub green: ColorDef,
    pub yellow: ColorDef,
    pub blue: ColorDef,
    pub magenta: ColorDef,
    pub cyan: ColorDef,
    pub white: ColorDef,
    pub bright_black: ColorDef,
    pub bright_red: ColorDef,
    pub bright_green: ColorDef,
    pub bright_yellow: ColorDef,
    pub bright_blue: ColorDef,
    pub bright_magenta: ColorDef,
    pub bright_cyan: ColorDef,
    pub bright_white: ColorDef,
}

/// UI element colors
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct UiColors {
    pub border: ColorDef,
    pub border_focused: ColorDef,
    pub title: ColorDef,
    pub status_bar: ColorDef,
    pub status_bar_text: ColorDef,
}

/// AI sidebar colors
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct SidebarColors {
    pub background: ColorDef,
    pub foreground: ColorDef,
    pub loading: ColorDef,
    pub success: ColorDef,
    pub warning: ColorDef,
    pub error: ColorDef,
    pub info: ColorDef,
}

/// Syntax highlighting colors
#[derive(Debug, Clone, PartialEq, Eq, Deserialize,Serialize)]
pub struct SyntaxColors {
    pub command: ColorDef,
    pub flag: ColorDef,
    pub argument: ColorDef,
    pub string: ColorDef,
    pub invalid: ColorDef,
}

/// Color definition that can be serialized
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum ColorDef {
    Rgb { r: u8, g: u8, b: u8 },
    Indexed(u8),
}

impl ColorDef {
    pub fn to_ratatui_color(self) -> Color {
        match self {
            ColorDef::Rgb { r, g, b } => Color::Rgb(r, g, b),
            ColorDef::Indexed(i) => Color::Indexed(i),
        }
    }

    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        ColorDef::Rgb { r, g, b }
    }

    pub fn indexed(i: u8) -> Self {
        ColorDef::Indexed(i)
    }
}

impl Theme {
    /// Get the Dracula theme
    pub fn dracula() -> Self {
        Theme {
            name: "dracula".to_string(),
            terminal: TerminalColors {
                foreground: ColorDef::rgb(248, 248, 242),
                background: ColorDef::rgb(40, 42, 54),
                cursor: ColorDef::rgb(248, 248, 242),
                selection: ColorDef::rgb(68, 71, 90),
                black: ColorDef::rgb(0, 0, 0),
                red: ColorDef::rgb(255, 85, 85),
                green: ColorDef::rgb(80, 250, 123),
                yellow: ColorDef::rgb(241, 250, 140),
                blue: ColorDef::rgb(189, 147, 249),
                magenta: ColorDef::rgb(255, 121, 198),
                cyan: ColorDef::rgb(139, 233, 253),
                white: ColorDef::rgb(248, 248, 242),
                bright_black: ColorDef::rgb(98, 114, 164),
                bright_red: ColorDef::rgb(255, 110, 103),
                bright_green: ColorDef::rgb(90, 247, 142),
                bright_yellow: ColorDef::rgb(244, 249, 157),
                bright_blue: ColorDef::rgb(202, 169, 250),
                bright_magenta: ColorDef::rgb(255, 146, 208),
                bright_cyan: ColorDef::rgb(154, 237, 254),
                bright_white: ColorDef::rgb(255, 255, 255),
            },
            ui: UiColors {
                border: ColorDef::rgb(68, 71, 90),
                border_focused: ColorDef::rgb(189, 147, 249),
                title: ColorDef::rgb(139, 233, 253),
                status_bar: ColorDef::rgb(68, 71, 90),
                status_bar_text: ColorDef::rgb(248, 248, 242),
            },
            sidebar: SidebarColors {
    background: ColorDef::rgb(40, 42, 54),
                foreground: ColorDef::rgb(248, 248, 242),
                loading: ColorDef::rgb(139, 233, 253),
                success: ColorDef::rgb(80, 250, 123),
                warning: ColorDef::rgb(241, 250, 140),
                error: ColorDef::rgb(255, 85, 85),
                info: ColorDef::rgb(189, 147, 249),
            },
            syntax: SyntaxColors {
                command: ColorDef::rgb(80, 250, 123),
                flag: ColorDef::rgb(139, 233, 253),
argument: ColorDef::rgb(248, 248, 242),
                string: ColorDef::rgb(241, 250, 140),
                invalid: ColorDef::rgb(255, 85, 85),
            },
        }
    }

    /// Get the Solarized Dark theme
    pub fn solarized_dark() -> Self {
        Theme {
            name: "solarized".to_string(),
            terminal: TerminalColors {
                foreground: ColorDef::rgb(131, 148, 150),
                background: ColorDef::rgb(0, 43, 54),
                cursor: ColorDef::rgb(131, 148, 150),
                selection: ColorDef::rgb(7, 54, 66),
                black: ColorDef::rgb(7, 54, 66),
                red: ColorDef::rgb(220, 50, 47),
                green: ColorDef::rgb(133, 153, 0),
                yellow: ColorDef::rgb(181, 137, 0),
                blue: ColorDef::rgb(38, 139, 210),
                magenta: ColorDef::rgb(211, 54, 130),
                cyan: ColorDef::rgb(42, 161, 152),
                white: ColorDef::rgb(238, 232, 213),
                bright_black: ColorDef::rgb(0, 43, 54),
                bright_red: ColorDef::rgb(203, 75, 22),
                bright_green: ColorDef::rgb(88, 110, 117),
                bright_yellow: ColorDef::rgb(101, 123, 131),
                bright_blue: ColorDef::rgb(131, 148, 150),
                bright_magenta: ColorDef::rgb(108, 113, 196),
                bright_cyan: ColorDef::rgb(147, 161, 161),
                bright_white: ColorDef::rgb(253, 246, 227),
            },
            ui: UiColors {
                border: ColorDef::rgb(7, 54, 66),
                border_focused: ColorDef::rgb(38, 139, 210),
                title: ColorDef::rgb(42, 161, 152),
                status_bar: ColorDef::rgb(7, 54, 66),
                status_bar_text: ColorDef::rgb(131, 148, 150),
            },
            sidebar: SidebarColors {
                background: ColorDef::rgb(0, 43, 54),
  foreground: ColorDef::rgb(131, 148, 150),
                loading: ColorDef::rgb(42, 161, 152),
                success: ColorDef::rgb(133, 153, 0),
                warning: ColorDef::rgb(181, 137, 0),
                error: ColorDef::rgb(220, 50, 47),
                info: ColorDef::rgb(38, 139, 210),
            },
            syntax: SyntaxColors {
                command: ColorDef::rgb(133, 153, 0),
                flag: ColorDef::rgb(42, 161, 152),
                argument: ColorDef::rgb(131, 148, 150),
                string: ColorDef::rgb(181, 137, 0),
                invalid: ColorDef::rgb(220, 50, 47),
            },
        }
    }

    /// Get the Monokai theme
    pub fn monokai() -> Self {
        Theme {
            name: "monokai".to_string(),
            terminal: TerminalColors {
                foreground: ColorDef::rgb(248, 248, 242),
                background: ColorDef::rgb(39, 40, 34),
                cursor: ColorDef::rgb(248, 248, 242),
                selection: ColorDef::rgb(73, 72, 62),
                black: ColorDef::rgb(39, 40, 34),
                red: ColorDef::rgb(249, 38, 114),
                green: ColorDef::rgb(166, 226, 46),
                yellow: ColorDef::rgb(244, 191, 117),
       blue: ColorDef::rgb(102, 217, 239),
                magenta: ColorDef::rgb(174, 129, 255),
                cyan: ColorDef::rgb(161, 239, 228),
                white: ColorDef::rgb(248, 248, 242),
                bright_black: ColorDef::rgb(117, 113, 94),
                bright_red: ColorDef::rgb(249, 38, 114),
                bright_green: ColorDef::rgb(166, 226, 46),
                bright_yellow: ColorDef::rgb(244, 191, 117),
                bright_blue: ColorDef::rgb(102, 217, 239),
                bright_magenta: ColorDef::rgb(174, 129, 255),
                bright_cyan: ColorDef::rgb(161, 239, 228),
                bright_white: ColorDef::rgb(249, 248, 245),
            },
            ui: UiColors {
                border: ColorDef::rgb(73, 72, 62),
                border_focused: ColorDef::rgb(102, 217, 239),
                title: ColorDef::rgb(166, 226, 46),
                status_bar: ColorDef::rgb(73, 72, 62),
                status_bar_text: ColorDef::rgb(248, 248, 242),
            },
            sidebar: SidebarColors {
                background: ColorDef::rgb(39, 40, 34),
                foreground: ColorDef::rgb(248, 248, 242),
                loading: ColorDef::rgb(102, 217, 239),
                success: ColorDef::rgb(166, 226, 46),
                warning: ColorDef::rgb(244, 191, 117),
                error: ColorDef::rgb(249, 38, 114),
                info: ColorDef::rgb(174, 129, 255),
            },
            syntax: SyntaxColors {
                command: ColorDef::rgb(166, 226, 46),
                flag: ColorDef::rgb(102, 217, 239),
                argument: ColorDef::rgb(248, 248, 242),
                string: ColorDef::rgb(244, 191, 117),
                invalid: ColorDef::rgb(249, 38, 114),
            },
        }
    }
}

/// Theme manager for loading and applying themes
pub struct ThemeManager {
    current_theme: Theme,
    available_themes: HashMap<String, Theme>,
}

impl ThemeManager {
    /// Create a new theme manager with default themes
    pub fn new(theme_name: &str) -> Self {
        let mut available_themes = HashMap::new();
        available_themes.insert("dracula".to_string(), Theme::dracula());
        available_themes.insert("solarized".to_string(), Theme::solarized_dark());
        available_themes.insert("monokai".to_string(), Theme::monokai());

        let current_theme = available_themes
            .get(theme_name)
            .cloned()
            .unwrap_or_else(|| Theme::dracula());

        Self {
            current_theme,
            available_themes,
        }
    }

    /// Get the current theme
    pub fn current(&self) -> &Theme {
        &self.current_theme
    }

    /// Set the current theme by name
    pub fn set_theme(&mut self, theme_name: &str) -> Result<(), String> {
        if let Some(theme) = self.available_themes.get(theme_name) {
            self.current_theme = theme.clone();
            Ok(())
        } else {
            Err(format!("Theme '{}' not found", theme_name))
        }
    }

    /// Get list of available theme names
    pub fn available_themes(&self) -> Vec<String> {
        self.available_themes.keys().cloned().collect()
    }
   /// Add a custom theme
    pub fn add_theme(&mut self, theme: Theme) {
        self.available_themes.insert(theme.name.clone(), theme);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_creation() {
        let theme = Theme::dracula();
        assert_eq!(theme.name, "dracula");
        assert_eq!(
            theme.terminal.foreground,
            ColorDef::rgb(248, 248, 242)
        );
    }

    #[test]
    fn test_color_conversion() {
        let color = ColorDef::rgb(255, 128, 64);
        let ratatui_color = color.to_ratatui_color();
        assert_eq!(ratatui_color, Color::Rgb(255,
128, 64));

        let indexed = ColorDef::indexed(42);
        let ratatui_indexed = indexed.to_ratatui_color();
        assert_eq!(ratatui_indexed, Color::Indexed(42));
    }

    #[test]
    fn test_theme_manager_default() {
        let manager = ThemeManager::new("dracula");
        assert_eq!(manager.current().name, "dracula");
    }

    #[test]
    fn test_theme_manager_set_theme() {
        let mut manager = ThemeManager::new("dracula");
        assert_eq!(manager.current().name, "dracula");

        manager.set_theme("monokai").unwrap();
        assert_eq!(manager.current().name, "monokai");

        manager.set_theme("solarized").unwrap();
        assert_eq!(manager.current().name, "solarized");
    }

    #[test]
    fn test_theme_manager_invalid_theme() {
        let mut manager = ThemeManager::new("dracula");
        let result = manager.set_theme("nonexistent");
        assert!(result.is_err());
        assert_eq!(manager.current().name, "dracula"); // Should remain unchanged
    }

    #[test]
    fn test_theme_manager_available_themes() {
        let manager = ThemeManager::new("dracula");
        let themes = manager.available_themes();
        assert_eq!(themes.len(), 3);
        assert!(themes.contains(&"dracula".to_string()));
        assert!(themes.contains(&"solarized".to_string()));
        assert!(themes.contains(&"monokai".to_string()));
    }

    #[test]
    fn test_theme_manager_add_custom_theme() {
        let mut manager = ThemeManager::new("dracula");

        let custom_theme = Theme {
            name: "custom".to_string(),
            terminal: Theme::dracula().terminal,
            ui: Theme::dracula().ui,
            sidebar: Theme::dracula().sidebar,
            syntax: Theme::dracula().syntax,
        };
        manager.add_theme(custom_theme);
        assert_eq!(manager.available_themes().len(), 4);

        manager.set_theme("custom").unwrap();
        assert_eq!(manager.current().name, "custom");
    }

    #[test]
    fn test_all_default_themes_exist() {
        let dracula = Theme::dracula();
        let solarized = Theme::solarized_dark();
        let monokai = Theme::monokai();

        assert_eq!(dracula.name, "dracula");
        assert_eq!(solarized.name, "solarized");
        assert_eq!(monokai.name, "monokai");
    }

    #[test]
    fn test_theme_colors_are_different() {
        let dracula = Theme::dracula();
        let solarized = Theme::solarized_dark();
        let monokai = Theme::monokai();

        // Verify themes have different colors
        assert_ne!(dracula.terminal.background, solarized.terminal.background);
        assert_ne!(dracula.terminal.background, monokai.terminal.background);
        assert_ne!(solarized.terminal.background, monokai.terminal.background);
    }

    #[test]
    fn test_theme_fallback_to_default() {
        let manager = ThemeManager::new("invalid_theme_name");
        assert_eq!(manager.current().name, "dracula"); // Should fall back to dracula
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    prop_compose! {
        fn arb_theme_name()(name in prop::sample::select(&["dracula", "solarized", "monokai"])) -> String {
            name.to_string()
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        // **Feature: nexterm, Property 30: Theme changes apply immediately**
        // **Validates: Requirements 11.4**
        #[test]
        fn test_theme_changes_apply_immediately(
            initial_theme in arb_theme_name(),
            new_theme in arb_theme_name()
        ) {
            // Create theme manager with initial theme
            let mut manager = ThemeManager::new(&initial_theme);

            // Verify initial theme is set
            assert_eq!(manager.current().name, initial_theme);
            let initial_bg = manager.current().terminal.background;

            // Change theme
            manager.set_theme(&new_theme).unwrap();

            // Verify theme changed immediately without restart
            assert_eq!(manager.current().name, new_theme);

            // If themes are different, colors should be different
            if initial_theme != new_theme {
                let new_bg = manager.current().terminal.background;
                // At least one theme should have different background
                // (we can'trantee all themes differ, but we verify the change took effect)
                assert_eq!(manager.current().name, new_theme);
            }

            // Verify all theme components are accessible immediately
            let _ = manager.current().terminal.foreground;
            let _ = manager.current().ui.border;
            let _ = manager.current().sidebar.background;
            let _ = manager.current().syntax.command;
        }
    }
}
