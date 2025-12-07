use super::parser::AnsiParser;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

/// Terminal renderer that converts terminal state to ratatui widgets
pub struct TerminalRenderer {
    parser: AnsiParser,
}

impl TerminalRenderer {
    /// Create a new terminal renderer with specified dimensions
    pub fn new(rows: u16, cols: u16) -> Self {
        Self {
            parser: AnsiParser::new(rows, cols),
        }
    }

    /// Process output from PTY and update internal state
    pub fn process_output(&mut self, data: &[u8]) {
        self.parser.parse(data);
    }

    /// Render the terminal state to a ratatui buffer
    pub fn render(&self, area: Rect, buf: &mut Buffer) {
        let state = self.parser.get_state();

        // Convert terminal buffer to ratatui Lines
        let mut lines = Vec::new();

        for (row_idx, row) in state.buffer.iter().enumerate() {
            let mut spans = Vec::new();
            let mut current_text = String::new();
            let mut current_style = Style::default();

            for (col_idx, cell) in row.iter().enumerate() {
                let cell_style = Style::default()
                    .fg(cell.fg)
                    .bg(cell.bg)
                    .add_modifier(cell.modifiers);

                // If style changes, push the accumulated text with the previous style
                if cell_style != current_style && !current_text.is_empty() {
                    spans.push(Span::styled(current_text.clone(), current_style));
                    current_text.clear();
                }

                current_style = cell_style;
                current_text.push(cell.ch);

                // Highlight cursor position
                if row_idx == state.cursor_y as usize && col_idx == state.cursor_x as usize {
                    // Push accumulated text before cursor
                    if !current_text.is_empty() {
                        // Remove the cursor character from current_text
                        current_text.pop();
                        if !current_text.is_empty() {
                            spans.push(Span::styled(current_text.clone(), current_style));
                            current_text.clear();
                        }
                    }

                    // Add cursor with inverted colors
                    let cursor_style = Style::default()
                        .fg(cell.bg)
                        .bg(cell.fg)
                        .add_modifier(cell.modifiers);
                    spans.push(Span::styled(cell.ch.to_string(), cursor_style));
                    current_text.clear();
                    current_style = cell_style;
                }
            }

            // Push any remaining text
            if !current_text.is_empty() {
                spans.push(Span::styled(current_text, current_style));
            }

            lines.push(Line::from(spans));
        }

        // Create paragraph widget
        let paragraph = Paragraph::new(lines);

        // Render the paragraph
        paragraph.render(area, buf);
    }

    /// Get a reference to the internal parser
    pub fn parser(&self) -> &AnsiParser {
        &self.parser
    }

    /// Get a mutable reference to the internal parser
    pub fn parser_mut(&mut self) -> &mut AnsiParser {
        &mut self.parser
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;
    use ratatui::style::Color;

    #[test]
    fn test_renderer_creation() {
        let renderer = TerminalRenderer::new(24, 80);
        let state = renderer.parser().get_state();
        assert_eq!(state.cursor_x, 0);
        assert_eq!(state.cursor_y, 0);
    }

    #[test]
    fn test_process_output() {
        let mut renderer = TerminalRenderer::new(24, 80);
        renderer.process_output(b"Hello, World!");

        let state = renderer.parser().get_state();
        assert_eq!(state.buffer[0][0].ch, 'H');
        assert_eq!(state.buffer[0][1].ch, 'e');
        assert_eq!(state.cursor_x, 13);
    }

    #[test]
    fn test_render_simple_text() {
        let mut renderer = TerminalRenderer::new(24, 80);
        renderer.process_output(b"Test");

        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);

        renderer.render(area, &mut buffer);

        // Verify the buffer contains our text
        // Note: We can't easily test the exact rendering without more complex setup,
        // but we can verify it doesn't panic
    }

    #[test]
    fn test_render_with_colors() {
        let mut renderer = TerminalRenderer::new(24, 80);
        renderer.process_output(b"\x1b[31mRed Text\x1b[0m");

        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);

        renderer.render(area, &mut buffer);

        let state = renderer.parser().get_state();
        assert_eq!(state.buffer[0][0].fg, Color::Red);
    }

    #[test]
    fn test_render_with_cursor() {
        let mut renderer = TerminalRenderer::new(24, 80);
        renderer.process_output(b"Hello");

        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);

        renderer.render(area, &mut buffer);

        let state = renderer.parser().get_state();
        assert_eq!(state.cursor_x, 5);
        assert_eq!(state.cursor_y, 0);
    }

    #[test]
    fn test_render_multiline() {
        let mut renderer = TerminalRenderer::new(24, 80);
        renderer.process_output(b"Line 1\nLine 2\nLine 3");

        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);

        renderer.render(area, &mut buffer);

        let state = renderer.parser().get_state();
        assert_eq!(state.buffer[0][0].ch, 'L');
        assert_eq!(state.buffer[1][0].ch, 'L');
        assert_eq!(state.buffer[2][0].ch, 'L');
    }

    #[test]
    fn test_render_with_ansi_sequences() {
        let mut renderer = TerminalRenderer::new(24, 80);
        renderer.process_output(b"\x1b[1;1HTop\x1b[24;1HBottom");

        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);

        renderer.render(area, &mut buffer);

        let state = renderer.parser().get_state();
        assert_eq!(state.buffer[0][0].ch, 'T');
        assert_eq!(state.buffer[23][0].ch, 'B');
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    use ratatui::style::Color;

    // Generate random color codes
    prop_compose! {
        fn color_code()(code in 30u8..48u8) -> u8 {
            // Generate valid ANSI color codes (30-37 for fg, 40-47 for bg)
            code
        }
    }

    // Generate random text with color codes
    prop_compose! {
        fn colored_text()(
            fg_code in color_code(),
            bg_code in 40u8..48u8,
            text in "[a-zA-Z0-9 ]{1,20}"
        ) -> Vec<u8> {
            format!("\x1b[{};{}m{}\x1b[0m", fg_code, bg_code, text).into_bytes()
        }
    }

    // **Feature: nexterm, Property 5: Theme application is complete**
    // **Validates: Requirements 2.5, 11.2**
    // Note: This is a simplified version that tests color application from ANSI codes.
    // Full theme support will be tested when the theme system is implemented.
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_colors_applied_to_rendered_cells(data in colored_text()) {
            let mut renderer = TerminalRenderer::new(24, 80);
            renderer.process_output(&data);

            let state = renderer.parser().get_state();

            // Check if any cell has color information applied
            // This includes space characters with background colors
            let mut found_colored_cell = false;
            for row in &state.buffer {
                for cell in row {
                    // Check if the cell has any color information
                    // (either fg or bg is not Reset, or has modifiers)
                    if cell.fg != Color::Reset || cell.bg != Color::Reset || !cell.modifiers.is_empty() {
                        found_colored_cell = true;
                        break;
                    }
                }
                if found_colored_cell {
                    break;
                }
            }

            // If the input contained color codes, we should find colored cells
            // The test data always includes color codes, so this should pass
            prop_assert!(found_colored_cell, "No colored cells found in rendered output");
        }

        #[test]
        fn test_render_preserves_colors(fg_code in 30u8..38u8, bg_code in 40u8..48u8) {
            let data = format!("\x1b[{};{}mX\x1b[0m", fg_code, bg_code).into_bytes();
            let mut renderer = TerminalRenderer::new(24, 80);
            renderer.process_output(&data);

            let area = Rect::new(0, 0, 80, 24);
            let mut buffer = Buffer::empty(area);

            // Render should not panic and should preserve color information
            renderer.render(area, &mut buffer);

            let state = renderer.parser().get_state();
            let cell = &state.buffer[0][0];

            // Verify the character was written
            prop_assert_eq!(cell.ch, 'X');

            // Verify colors were applied (not Reset after the colored character)
            // The actual color depends on the ANSI code mapping
            prop_assert!(cell.fg != Color::Reset || cell.bg != Color::Reset,
                "Colors should be applied to the cell");
        }
    }
}
