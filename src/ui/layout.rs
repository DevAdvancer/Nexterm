use crate::config::settings::UiConfig;
use ratatui::layout::{Constraint, Direction, Layout, Rect};

/// UI Layout Manager
/// Manages the terminal layout and sidebar positioning
pub struct LayoutManager {
    show_sidebar: bool,
    sidebar_width: u16,
}

impl LayoutManager {
    /// Create a new layout manager from UI configuration
    pub fn new(config: &UiConfig) -> Self {
        Self {
            show_sidebar: config.show_ai_sidebar,
            sidebar_width: config.sidebar_width,
        }
    }

    /// Create a layout manager with custom settings
    pub fn with_settings(show_sidebar: bool, sidebar_width: u16) -> Self {
        Self {
            show_sidebar,
            sidebar_width,
        }
    }

    /// Calculate the layout for the terminal and sidebar
    /// Returns (terminal_area, sidebar_area)
    /// If sidebar is hidden, sidebar_area will be None
    pub fn layout(&self, area: Rect) -> (Rect, Option<Rect>) {
        if !self.show_sidebar {
            // Sidebar hidden, terminal takes full area
            return (area, None);
        }

        // Calculate sidebar width as percentage of total width
        // Ensure minimum terminal width of 40 columns
        let min_terminal_width = 40;
        let available_width = area.width;

        if available_width < min_terminal_width + 20 {
            // Not enough space for sidebar, hide it
            return (area, None);
        }

        // Calculate actual sidebar width (percentage of total)
        let sidebar_width = std::cmp::min(
            (available_width * self.sidebar_width / 100).max(20),
            available_width - min_terminal_width,
        );

        // Split horizontally: terminal on left, sidebar on right
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Min(min_terminal_width),
                Constraint::Length(sidebar_width),
            ])
            .split(area);

        (chunks[0], Some(chunks[1]))
    }

    /// Toggle the sidebar visibility
    pub fn toggle_sidebar(&mut self) {
        self.show_sidebar = !self.show_sidebar;
    }

    /// Show the sidebar
    pub fn show_sidebar(&mut self) {
        self.show_sidebar = true;
    }

    /// Hide the sidebar
    pub fn hide_sidebar(&mut self) {
        self.show_sidebar = false;
    }

    /// Check if sidebar is currently visible
    pub fn is_sidebar_visible(&self) -> bool {
        self.show_sidebar
    }

    /// Get the configured sidebar width percentage
    pub fn sidebar_width(&self) -> u16 {
        self.sidebar_width
    }

    /// Set the sidebar width percentage (0-100)
    pub fn set_sidebar_width(&mut self, width: u16) {
        self.sidebar_width = width.min(100);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_config() -> UiConfig {
        UiConfig {
            theme: "dracula".to_string(),
            show_ai_sidebar: true,
            font_size: 14,
            sidebar_width: 40,
        }
    }

    #[test]
    fn test_layout_manager_creation() {
        let config = create_test_config();
        let manager = LayoutManager::new(&config);

        assert!(manager.is_sidebar_visible());
        assert_eq!(manager.sidebar_width(), 40);
    }

    #[test]
    fn test_layout_manager_with_settings() {
        let manager = LayoutManager::with_settings(false, 30);

        assert!(!manager.is_sidebar_visible());
        assert_eq!(manager.sidebar_width(), 30);
    }

    #[test]
    fn test_layout_with_sidebar_visible() {
        let config = create_test_config();
        let manager = LayoutManager::new(&config);

        let area = Rect::new(0, 0, 100, 30);
        let (terminal, sidebar) = manager.layout(area);

        assert!(sidebar.is_some());
        let sidebar = sidebar.unwrap();

        // Terminal should be on the left
        assert_eq!(terminal.x, 0);
        assert_eq!(terminal.height, 30);

        // Sidebar should be on the right
        assert!(sidebar.x > 0);
        assert_eq!(sidebar.height, 30);

        // Total width should equal area width
        assert_eq!(terminal.width + sidebar.width, area.width);
    }

    #[test]
    fn test_layout_with_sidebar_hidden() {
        let mut config = create_test_config();
        config.show_ai_sidebar = false;
        let manager = LayoutManager::new(&config);

        let area = Rect::new(0, 0, 100, 30);
        let (terminal, sidebar) = manager.layout(area);

        assert!(sidebar.is_none());
        assert_eq!(terminal, area);
    }

    #[test]
    fn test_toggle_sidebar() {
        let config = create_test_config();
        let mut manager = LayoutManager::new(&config);

        assert!(manager.is_sidebar_visible());

        manager.toggle_sidebar();
        assert!(!manager.is_sidebar_visible());

        manager.toggle_sidebar();
        assert!(manager.is_sidebar_visible());
    }

    #[test]
    fn test_show_hide_sidebar() {
        let config = create_test_config();
        let mut manager = LayoutManager::new(&config);

        manager.hide_sidebar();
        assert!(!manager.is_sidebar_visible());

        manager.show_sidebar();
        assert!(manager.is_sidebar_visible());
    }

    #[test]
    fn test_set_sidebar_width() {
        let config = create_test_config();
        let mut manager = LayoutManager::new(&config);

        manager.set_sidebar_width(50);
        assert_eq!(manager.sidebar_width(), 50);

        // Should cap at 100
        manager.set_sidebar_width(150);
        assert_eq!(manager.sidebar_width(), 100);
    }

    #[test]
    fn test_layout_minimum_terminal_width() {
        let config = create_test_config();
        let manager = LayoutManager::new(&config);

        // Small area that can't fit both terminal and sidebar
        let area = Rect::new(0, 0, 50, 30);
        let (terminal, sidebar) = manager.layout(area);

        // Should hide sidebar when not enough space
        assert!(sidebar.is_none());
        assert_eq!(terminal, area);
    }

    #[test]
    fn test_layout_respects_sidebar_width_percentage() {
        let config = create_test_config();
        let manager = LayoutManager::new(&config);

        let area = Rect::new(0, 0, 200, 30);
        let (terminal, sidebar) = manager.layout(area);

        assert!(sidebar.is_some());
        let sidebar = sidebar.unwrap();

        // Sidebar should be approximately 40% of width
        // (with some tolerance for rounding and minimum constraints)
        let expected_sidebar_width = 200 * 40 / 100;
        assert!((sidebar.width as i32 - expected_sidebar_width as i32).abs() <= 5);
    }

    #[test]
    fn test_layout_preserves_height() {
        let config = create_test_config();
        let manager = LayoutManager::new(&config);

        let area = Rect::new(0, 0, 100, 50);
        let (terminal, sidebar) = manager.layout(area);

        assert_eq!(terminal.height, 50);
        if let Some(sidebar) = sidebar {
            assert_eq!(sidebar.height, 50);
        }
    }

    #[test]
    fn test_layout_with_different_widths() {
        let config = create_test_config();
        let manager = LayoutManager::new(&config);

        // Test with various terminal widths
        for width in [80, 120, 160, 200] {
            let area = Rect::new(0, 0, width, 30);
            let (terminal, sidebar) = manager.layout(area);

            if let Some(sidebar) = sidebar {
                // Ensure terminal has minimum width
                assert!(terminal.width >= 40);
                // Ensure sidebar has reasonable width
                assert!(sidebar.width >= 20);
                // Ensure total width matches
                assert_eq!(terminal.width + sidebar.width, width);
            }
        }
    }

    #[test]
    fn test_layout_edge_case_exact_minimum() {
        let config = create_test_config();
        let manager = LayoutManager::new(&config);

        // Exactly at the threshold (40 + 20 = 60)
        let area = Rect::new(0, 0, 60, 30);
        let (terminal, sidebar) = manager.layout(area);

        // Should show sidebar at minimum size
        assert!(sidebar.is_some());
    }

    #[test]
    fn test_layout_edge_case_below_minimum() {
        let config = create_test_config();
        let manager = LayoutManager::new(&config);

        // Just below threshold
        let area = Rect::new(0, 0, 59, 30);
        let (terminal, sidebar) = manager.layout(area);

        // Should hide sidebar
        assert!(sidebar.is_none());
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    // Generate random terminal dimensions
    prop_compose! {
        fn terminal_dimensions()(
            width in 60u16..300u16,
            height in 20u16..100u16
        ) -> (u16, u16) {
            (width, height)
        }
    }

    // Generate random sidebar width percentage
    prop_compose! {
        fn sidebar_width_percentage()(
            width in 20u16..=80u16
        ) -> u16 {
            width
        }
    }

    // **Feature: nexterm, Property 4: Sidebar toggle preserves terminal state**
    // **Validates: Requirements 2.2**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_sidebar_toggle_preserves_layout_dimensions(
            (width, height) in terminal_dimensions(),
            sidebar_width in sidebar_width_percentage()
        ) {
            let mut manager = LayoutManager::with_settings(true, sidebar_width);
            let area = Rect::new(0, 0, width, height);

            // Get initial layout with sidebar visible
            let (terminal1, sidebar1) = manager.layout(area);
            prop_assert!(sidebar1.is_some());

            // Toggle sidebar off
            manager.toggle_sidebar();
            let (terminal2, sidebar2) = manager.layout(area);
            prop_assert!(sidebar2.is_none());
            prop_assert_eq!(terminal2, area); // Terminal should take full area

            // Toggle sidebar back on
            manager.toggle_sidebar();
            let (terminal3, sidebar3) = manager.layout(area);

            // Terminal and sidebar dimensions should be restored
            prop_assert_eq!(terminal1, terminal3, "Terminal area should be preserved after toggle");
            prop_assert_eq!(sidebar1, sidebar3, "Sidebar area should be preserved after toggle");
        }

        #[test]
        fn test_sidebar_toggle_preserves_total_area(
            (width, height) in terminal_dimensions(),
            sidebar_width in sidebar_width_percentage()
        ) {
            let mut manager = LayoutManager::with_settings(true, sidebar_width);
            let area = Rect::new(0, 0, width, height);

            // With sidebar visible
            let (terminal, sidebar) = manager.layout(area);
            if let Some(sidebar) = sidebar {
                // Total width should equal area width
                prop_assert_eq!(
                    terminal.width + sidebar.width,
                    area.width,
                    "Total width should equal area width"
                );
                // Heights should match area height
                prop_assert_eq!(terminal.height, area.height);
                prop_assert_eq!(sidebar.height, area.height);
            }

            // Toggle off and back on
            manager.toggle_sidebar();
            manager.toggle_sidebar();

            // Check again
            let (terminal, sidebar) = manager.layout(area);
            if let Some(sidebar) = sidebar {
                prop_assert_eq!(
                    terminal.width + sidebar.width,
                    area.width,
                    "Total width should still equal area width after toggle"
                );
            }
        }

        #[test]
        fn test_sidebar_width_setting_preserved_across_toggles(
            (width, height) in terminal_dimensions(),
            initial_width in sidebar_width_percentage(),
            new_width in sidebar_width_percentage()
        ) {
            let mut manager = LayoutManager::with_settings(true, initial_width);

            // Change sidebar width
            manager.set_sidebar_width(new_width);
            prop_assert_eq!(manager.sidebar_width(), new_width);

            // Toggle sidebar off and on
            manager.toggle_sidebar();
            prop_assert_eq!(manager.sidebar_width(), new_width, "Width should be preserved when hidden");

            manager.toggle_sidebar();
            prop_assert_eq!(manager.sidebar_width(), new_width, "Width should be preserved when shown again");

            // Verify layout uses the correct width
            let area = Rect::new(0, 0, width, height);
            let (terminal, sidebar) = manager.layout(area);

            if let Some(sidebar) = sidebar {
                // Sidebar width should respect minimum constraints
                // The actual width may differ from percentage due to:
                // 1. Minimum sidebar width (20)
                // 2. Minimum terminal width (40)
                // 3. Rounding
                prop_assert!(sidebar.width >= 20, "Sidebar should have minimum width of 20");
                prop_assert!(terminal.width >= 40, "Terminal should have minimum width of 40");
                prop_assert_eq!(
                    terminal.width + sidebar.width,
                    width,
                    "Total width should equal area width"
                );
            }
        }

        #[test]
        fn test_multiple_toggles_maintain_consistency(
            (width, height) in terminal_dimensions(),
            sidebar_width in sidebar_width_percentage(),
            toggle_count in 1usize..10usize
        ) {
            let mut manager = LayoutManager::with_settings(true, sidebar_width);
            let area = Rect::new(0, 0, width, height);

            // Get initial layout
            let (initial_terminal, initial_sidebar) = manager.layout(area);

            // Toggle multiple times
            for _ in 0..toggle_count {
                manager.toggle_sidebar();
                manager.toggle_sidebar();
            }

            // Should end up in same state (visible)
            prop_assert!(manager.is_sidebar_visible());

            // Layout should be identical
            let (final_terminal, final_sidebar) = manager.layout(area);
            prop_assert_eq!(initial_terminal, final_terminal);
            prop_assert_eq!(initial_sidebar, final_sidebar);
        }
    }
}
