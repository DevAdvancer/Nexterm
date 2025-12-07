use ratatui::style::{Color, Modifier};
use std::collections::VecDeque;

/// A single cell in the terminal buffer
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Color,
    pub bg: Color,
    pub modifiers: Modifier,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg: Color::Reset,
            bg: Color::Reset,
            modifiers: Modifier::empty(),
        }
    }
}

/// Terminal state including cursor position, colors, and buffer
#[derive(Debug, Clone)]
pub struct TerminalState {
    pub cursor_x: u16,
    pub cursor_y: u16,
    pub fg_color: Color,
    pub bg_color: Color,
    pub bold: bool,
    pub underline: bool,
    pub italic: bool,
    pub buffer: Vec<Vec<Cell>>,
    pub scrollback: VecDeque<Vec<Cell>>,
    rows: u16,
    cols: u16,
}

impl TerminalState {
    pub fn new(rows: u16, cols: u16) -> Self {
        let buffer = vec![vec![Cell::default(); cols as usize]; rows as usize];
        Self {
            cursor_x: 0,
            cursor_y: 0,
            fg_color: Color::Reset,
            bg_color: Color::Reset,
            bold: false,
            underline: false,
            italic: false,
            buffer,
            scrollback: VecDeque::new(),
            rows,
            cols,
        }
    }

    /// Get the current modifiers as a Modifier bitfield
    pub fn current_modifiers(&self) -> Modifier {
        let mut mods = Modifier::empty();
        if self.bold {
            mods |= Modifier::BOLD;
        }
        if self.underline {
            mods |= Modifier::UNDERLINED;
        }
        if self.italic {
            mods |= Modifier::ITALIC;
        }
        mods
    }

    /// Write a character at the current cursor position
    pub fn write_char(&mut self, ch: char) {
        if self.cursor_y >= self.rows {
            self.scroll_up();
        }

        if self.cursor_x < self.cols && self.cursor_y < self.rows {
            let cell = Cell {
                ch,
                fg: self.fg_color,
                bg: self.bg_color,
                modifiers: self.current_modifiers(),
            };
            self.buffer[self.cursor_y as usize][self.cursor_x as usize] = cell;
            self.cursor_x += 1;

            // Wrap to next line if we exceed columns
            if self.cursor_x >= self.cols {
                self.cursor_x = 0;
                self.cursor_y += 1;
            }
        }
    }

    /// Move cursor to the beginning of the next line
    pub fn newline(&mut self) {
        self.cursor_x = 0;
        self.cursor_y += 1;

        if self.cursor_y >= self.rows {
            self.scroll_up();
        }
    }

    /// Carriage return - move cursor to beginning of current line
    pub fn carriage_return(&mut self) {
        self.cursor_x = 0;
    }

    /// Scroll the buffer up by one line
    fn scroll_up(&mut self) {
        if !self.buffer.is_empty() {
            let first_line = self.buffer.remove(0);
            self.scrollback.push_back(first_line);

            // Limit scrollback size to 1000 lines
            if self.scrollback.len() > 1000 {
                self.scrollback.pop_front();
            }

            // Add new empty line at bottom
            self.buffer.push(vec![Cell::default(); self.cols as usize]);
            self.cursor_y = self.rows.saturating_sub(1);
        }
    }

    /// Clear the entire screen
    pub fn clear_screen(&mut self) {
        self.buffer = vec![vec![Cell::default(); self.cols as usize]; self.rows as usize];
        self.cursor_x = 0;
        self.cursor_y = 0;
    }

    /// Clear from cursor to end of screen
    pub fn clear_to_end_of_screen(&mut self) {
        // Clear from cursor to end of current line
        for x in self.cursor_x..self.cols {
            if self.cursor_y < self.rows {
                self.buffer[self.cursor_y as usize][x as usize] = Cell::default();
            }
        }

        // Clear all lines below cursor
        for y in (self.cursor_y + 1)..self.rows {
            for x in 0..self.cols {
                self.buffer[y as usize][x as usize] = Cell::default();
            }
        }
    }

    /// Clear from beginning of screen to cursor
    pub fn clear_to_beginning_of_screen(&mut self) {
        // Clear all lines above cursor
        for y in 0..self.cursor_y {
            for x in 0..self.cols {
                self.buffer[y as usize][x as usize] = Cell::default();
            }
        }

        // Clear from beginning of current line to cursor
        for x in 0..=self.cursor_x {
            if self.cursor_y < self.rows {
                self.buffer[self.cursor_y as usize][x as usize] = Cell::default();
            }
        }
    }

    /// Clear the current line
    pub fn clear_line(&mut self) {
        if self.cursor_y < self.rows {
            for x in 0..self.cols {
                self.buffer[self.cursor_y as usize][x as usize] = Cell::default();
            }
        }
    }

    /// Clear from cursor to end of line
    pub fn clear_to_end_of_line(&mut self) {
        if self.cursor_y < self.rows {
            for x in self.cursor_x..self.cols {
                self.buffer[self.cursor_y as usize][x as usize] = Cell::default();
            }
        }
    }

    /// Clear from beginning of line to cursor
    pub fn clear_to_beginning_of_line(&mut self) {
        if self.cursor_y < self.rows {
            for x in 0..=self.cursor_x {
                self.buffer[self.cursor_y as usize][x as usize] = Cell::default();
            }
        }
    }

    /// Set cursor position (1-indexed as per ANSI standard)
    pub fn set_cursor_position(&mut self, row: u16, col: u16) {
        // ANSI uses 1-indexed positions, convert to 0-indexed
        self.cursor_y = row.saturating_sub(1).min(self.rows - 1);
        self.cursor_x = col.saturating_sub(1).min(self.cols - 1);
    }

    /// Move cursor up by n lines
    pub fn cursor_up(&mut self, n: u16) {
        self.cursor_y = self.cursor_y.saturating_sub(n);
    }

    /// Move cursor down by n lines
    pub fn cursor_down(&mut self, n: u16) {
        self.cursor_y = (self.cursor_y + n).min(self.rows - 1);
    }

    /// Move cursor forward by n columns
    pub fn cursor_forward(&mut self, n: u16) {
        self.cursor_x = (self.cursor_x + n).min(self.cols - 1);
    }

    /// Move cursor backward by n columns
    pub fn cursor_backward(&mut self, n: u16) {
        self.cursor_x = self.cursor_x.saturating_sub(n);
    }
}

/// ANSI escape sequence parser
pub struct AnsiParser {
    state: TerminalState,
}

impl AnsiParser {
    pub fn new(rows: u16, cols: u16) -> Self {
        Self {
            state: TerminalState::new(rows, cols),
        }
    }

    /// Get a reference to the current terminal state
    pub fn get_state(&self) -> &TerminalState {
        &self.state
    }

    /// Parse ANSI escape sequences and update terminal state
    pub fn parse(&mut self, data: &[u8]) {
        let mut i = 0;
        while i < data.len() {
            let byte = data[i];

            match byte {
                b'\x1b' => {
                    // Escape sequence
                    if i + 1 < data.len() && data[i + 1] == b'[' {
                        // CSI sequence
                        i += 2;
                        let (consumed, _) = self.parse_csi(&data[i..]);
                        i += consumed;
                    } else {
                        // Unknown escape sequence, skip
                        i += 1;
                    }
                }
                b'\n' => {
                    self.state.newline();
                    i += 1;
                }
                b'\r' => {
                    self.state.carriage_return();
                    i += 1;
                }
                b'\t' => {
                    // Tab - move to next tab stop (every 8 columns)
                    let next_tab = ((self.state.cursor_x / 8) + 1) * 8;
                    self.state.cursor_x = next_tab.min(self.state.cols - 1);
                    i += 1;
                }
                b'\x08' => {
                    // Backspace
                    self.state.cursor_backward(1);
                    i += 1;
                }
                0x20..=0x7E => {
                    // Printable ASCII
                    self.state.write_char(byte as char);
                    i += 1;
                }
                _ => {
                    // Try to parse as UTF-8
                    if let Some(ch) = self.try_parse_utf8(&data[i..]) {
                        self.state.write_char(ch.0);
                        i += ch.1;
                    } else {
                        // Skip unknown byte
                        i += 1;
                    }
                }
            }
        }
    }

    /// Try to parse a UTF-8 character from the byte slice
    /// Returns (character, bytes_consumed) if successful
    fn try_parse_utf8(&self, data: &[u8]) -> Option<(char, usize)> {
        if data.is_empty() {
            return None;
        }

        // Determine UTF-8 sequence length
        let len = if data[0] & 0x80 == 0 {
            1
        } else if data[0] & 0xE0 == 0xC0 {
            2
        } else if data[0] & 0xF0 == 0xE0 {
            3
        } else if data[0] & 0xF8 == 0xF0 {
            4
        } else {
            return None;
        };

        if data.len() < len {
            return None;
        }

        std::str::from_utf8(&data[..len])
            .ok()
            .and_then(|s| s.chars().next())
            .map(|ch| (ch, len))
    }

    /// Parse CSI (Control Sequence Introducer) sequence
    /// Returns (bytes_consumed, render_op)
    fn parse_csi(&mut self, data: &[u8]) -> (usize, Option<()>) {
        let mut i = 0;
        let mut params = Vec::new();
        let mut current_param = String::new();

        // Parse parameters
        while i < data.len() {
            let byte = data[i];
            match byte {
                b'0'..=b'9' => {
                    current_param.push(byte as char);
                    i += 1;
                }
                b';' => {
                    if !current_param.is_empty() {
                        if let Ok(num) = current_param.parse::<u16>() {
                            params.push(num);
                        }
                        current_param.clear();
                    } else {
                        params.push(0);
                    }
                    i += 1;
                }
                b'A'..=b'Z' | b'a'..=b'z' => {
                    // Final byte - command
                    if !current_param.is_empty() {
                        if let Ok(num) = current_param.parse::<u16>() {
                            params.push(num);
                        }
                    }
                    self.execute_csi_command(byte, &params);
                    return (i + 1, Some(()));
                }
                _ => {
                    // Unknown character, stop parsing
                    return (i, None);
                }
            }
        }

        (i, None)
    }

    /// Execute a CSI command
    fn execute_csi_command(&mut self, command: u8, params: &[u16]) {
        match command {
            b'H' | b'f' => {
                // Cursor Position
                let row = params.first().copied().unwrap_or(1);
                let col = params.get(1).copied().unwrap_or(1);
                self.state.set_cursor_position(row, col);
            }
            b'A' => {
                // Cursor Up
                let n = params.first().copied().unwrap_or(1);
                self.state.cursor_up(n);
            }
            b'B' => {
                // Cursor Down
                let n = params.first().copied().unwrap_or(1);
                self.state.cursor_down(n);
            }
            b'C' => {
                // Cursor Forward
                let n = params.first().copied().unwrap_or(1);
                self.state.cursor_forward(n);
            }
            b'D' => {
                // Cursor Backward
                let n = params.first().copied().unwrap_or(1);
                self.state.cursor_backward(n);
            }
            b'J' => {
                // Erase in Display
                let mode = params.first().copied().unwrap_or(0);
                match mode {
                    0 => self.state.clear_to_end_of_screen(),
                    1 => self.state.clear_to_beginning_of_screen(),
                    2 | 3 => self.state.clear_screen(),
                    _ => {}
                }
            }
            b'K' => {
                // Erase in Line
                let mode = params.first().copied().unwrap_or(0);
                match mode {
                    0 => self.state.clear_to_end_of_line(),
                    1 => self.state.clear_to_beginning_of_line(),
                    2 => self.state.clear_line(),
                    _ => {}
                }
            }
            b'm' => {
                // SGR - Select Graphic Rendition
                if params.is_empty() {
                    // Reset all attributes
                    self.state.fg_color = Color::Reset;
                    self.state.bg_color = Color::Reset;
                    self.state.bold = false;
                    self.state.underline = false;
                    self.state.italic = false;
                } else {
                    self.parse_sgr(params);
                }
            }
            _ => {
                // Unknown command, ignore
            }
        }
    }

    /// Parse SGR (Select Graphic Rendition) parameters
    fn parse_sgr(&mut self, params: &[u16]) {
        let mut i = 0;
        while i < params.len() {
            match params[i] {
                0 => {
                    // Reset all
                    self.state.fg_color = Color::Reset;
                    self.state.bg_color = Color::Reset;
                    self.state.bold = false;
                    self.state.underline = false;
                    self.state.italic = false;
                }
                1 => self.state.bold = true,
                3 => self.state.italic = true,
                4 => self.state.underline = true,
                22 => self.state.bold = false,
                23 => self.state.italic = false,
                24 => self.state.underline = false,
                // Foreground colors (30-37)
                30 => self.state.fg_color = Color::Black,
                31 => self.state.fg_color = Color::Red,
                32 => self.state.fg_color = Color::Green,
                33 => self.state.fg_color = Color::Yellow,
                34 => self.state.fg_color = Color::Blue,
                35 => self.state.fg_color = Color::Magenta,
                36 => self.state.fg_color = Color::Cyan,
                37 => self.state.fg_color = Color::White,
                39 => self.state.fg_color = Color::Reset,
                // Background colors (40-47)
                40 => self.state.bg_color = Color::Black,
                41 => self.state.bg_color = Color::Red,
                42 => self.state.bg_color = Color::Green,
                43 => self.state.bg_color = Color::Yellow,
                44 => self.state.bg_color = Color::Blue,
                45 => self.state.bg_color = Color::Magenta,
                46 => self.state.bg_color = Color::Cyan,
                47 => self.state.bg_color = Color::White,
                49 => self.state.bg_color = Color::Reset,
                // Bright foreground colors (90-97)
                90 => self.state.fg_color = Color::DarkGray,
                91 => self.state.fg_color = Color::LightRed,
                92 => self.state.fg_color = Color::LightGreen,
                93 => self.state.fg_color = Color::LightYellow,
                94 => self.state.fg_color = Color::LightBlue,
                95 => self.state.fg_color = Color::LightMagenta,
                96 => self.state.fg_color = Color::LightCyan,
                97 => self.state.fg_color = Color::Gray,
                // Bright background colors (100-107)
                100 => self.state.bg_color = Color::DarkGray,
                101 => self.state.bg_color = Color::LightRed,
                102 => self.state.bg_color = Color::LightGreen,
                103 => self.state.bg_color = Color::LightYellow,
                104 => self.state.bg_color = Color::LightBlue,
                105 => self.state.bg_color = Color::LightMagenta,
                106 => self.state.bg_color = Color::LightCyan,
                107 => self.state.bg_color = Color::Gray,
                // 256-color mode
                38 => {
                    if i + 2 < params.len() && params[i + 1] == 5 {
                        // 256-color foreground
                        self.state.fg_color = Color::Indexed(params[i + 2] as u8);
                        i += 2;
                    }
                }
                48 => {
                    if i + 2 < params.len() && params[i + 1] == 5 {
                        // 256-color background
                        self.state.bg_color = Color::Indexed(params[i + 2] as u8);
                        i += 2;
                    }
                }
                _ => {
                    // Unknown SGR parameter, ignore
                }
            }
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ansi_parser_creation() {
        let parser = AnsiParser::new(24, 80);
        let state = parser.get_state();
        assert_eq!(state.cursor_x, 0);
        assert_eq!(state.cursor_y, 0);
        assert_eq!(state.rows, 24);
        assert_eq!(state.cols, 80);
    }

    #[test]
    fn test_simple_text_output() {
        let mut parser = AnsiParser::new(24, 80);
        parser.parse(b"Hello");

        let state = parser.get_state();
        assert_eq!(state.cursor_x, 5);
        assert_eq!(state.buffer[0][0].ch, 'H');
        assert_eq!(state.buffer[0][1].ch, 'e');
        assert_eq!(state.buffer[0][2].ch, 'l');
        assert_eq!(state.buffer[0][3].ch, 'l');
        assert_eq!(state.buffer[0][4].ch, 'o');
    }

    #[test]
    fn test_newline() {
        let mut parser = AnsiParser::new(24, 80);
        parser.parse(b"Line1\nLine2");

        let state = parser.get_state();
        assert_eq!(state.cursor_y, 1);
        assert_eq!(state.cursor_x, 5);
        assert_eq!(state.buffer[0][0].ch, 'L');
        assert_eq!(state.buffer[1][0].ch, 'L');
    }

    #[test]
    fn test_carriage_return() {
        let mut parser = AnsiParser::new(24, 80);
        parser.parse(b"Hello\rWorld");

        let state = parser.get_state();
        // "World" should overwrite "Hello"
        assert_eq!(state.buffer[0][0].ch, 'W');
        assert_eq!(state.buffer[0][1].ch, 'o');
        assert_eq!(state.buffer[0][2].ch, 'r');
        assert_eq!(state.buffer[0][3].ch, 'l');
        assert_eq!(state.buffer[0][4].ch, 'd');
    }

    #[test]
    fn test_cursor_positioning() {
        let mut parser = AnsiParser::new(24, 80);
        parser.parse(b"\x1b[5;10HX");

        let state = parser.get_state();
        assert_eq!(state.cursor_y, 4); // 5-1 (1-indexed to 0-indexed)
        assert_eq!(state.cursor_x, 10); // After writing 'X'
        assert_eq!(state.buffer[4][9].ch, 'X');
    }

    #[test]
    fn test_cursor_movement() {
        let mut parser = AnsiParser::new(24, 80);
        parser.parse(b"Hello\x1b[3D!");

        let state = parser.get_state();
        // Cursor should move back 3 positions and write '!'
        assert_eq!(state.buffer[0][2].ch, '!');
    }

    #[test]
    fn test_clear_screen() {
        let mut parser = AnsiParser::new(24, 80);
        parser.parse(b"Hello\x1b[2J");

        let state = parser.get_state();
        assert_eq!(state.cursor_x, 0);
        assert_eq!(state.cursor_y, 0);
        // Buffer should be cleared
        assert_eq!(state.buffer[0][0].ch, ' ');
    }

    #[test]
    fn test_sgr_colors() {
        let mut parser = AnsiParser::new(24, 80);
        parser.parse(b"\x1b[31mRed\x1b[0m");

        let state = parser.get_state();
        assert_eq!(state.buffer[0][0].fg, Color::Red);
        assert_eq!(state.fg_color, Color::Reset); // After reset
    }

    #[test]
    fn test_sgr_bold() {
        let mut parser = AnsiParser::new(24, 80);
        parser.parse(b"\x1b[1mBold");

        let state = parser.get_state();
        assert!(state.bold);
        assert!(state.buffer[0][0].modifiers.contains(Modifier::BOLD));
    }

    #[test]
    fn test_sgr_underline() {
        let mut parser = AnsiParser::new(24, 80);
        parser.parse(b"\x1b[4mUnderline");

        let state = parser.get_state();
        assert!(state.underline);
        assert!(state.buffer[0][0].modifiers.contains(Modifier::UNDERLINED));
    }

    #[test]
    fn test_sgr_italic() {
        let mut parser = AnsiParser::new(24, 80);
        parser.parse(b"\x1b[3mItalic");

        let state = parser.get_state();
        assert!(state.italic);
        assert!(state.buffer[0][0].modifiers.contains(Modifier::ITALIC));
    }

    #[test]
    fn test_erase_in_line() {
        let mut parser = AnsiParser::new(24, 80);
        parser.parse(b"Hello World\x1b[6D\x1b[K");

        let state = parser.get_state();
        // Should clear from cursor to end of line
        assert_eq!(state.buffer[0][0].ch, 'H');
        assert_eq!(state.buffer[0][5].ch, ' '); // Cleared
    }

    #[test]
    fn test_256_color() {
        let mut parser = AnsiParser::new(24, 80);
        parser.parse(b"\x1b[38;5;196mRed256");

        let state = parser.get_state();
        assert_eq!(state.fg_color, Color::Indexed(196));
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    // Helper function to compare terminal states
    fn states_equal(s1: &TerminalState, s2: &TerminalState) -> bool {
        s1.cursor_x == s2.cursor_x
            && s1.cursor_y == s2.cursor_y
            && s1.fg_color == s2.fg_color
            && s1.bg_color == s2.bg_color
            && s1.bold == s2.bold
            && s1.underline == s2.underline
            && s1.italic == s2.italic
            && s1.buffer == s2.buffer
    }

    // Generate random ANSI escape sequences
    prop_compose! {
        fn ansi_sequence()(
            seq_type in prop::sample::select(&["color", "cursor", "clear", "text"]),
            param in 0u8..255u8,
            text in "[a-zA-Z0-9 ]{0,20}"
        ) -> Vec<u8> {
            match seq_type {
                "color" => {
                    // Generate SGR color codes (30-37, 40-47, 90-97, 100-107)
                    let color_code = match param % 4 {
                        0 => 30 + (param % 8),  // Foreground
                        1 => 40 + (param % 8),  // Background
                        2 => 90 + (param % 8),  // Bright foreground
                        _ => 100 + (param % 8), // Bright background
                    };
                    format!("\x1b[{}m{}", color_code, text).into_bytes()
                }
                "cursor" => {
                    // Generate cursor movement sequences
                    let row = (param % 50) + 1;
                    let col = (param % 80) + 1;
                    format!("\x1b[{};{}H{}", row, col, text).into_bytes()
                }
                "clear" => {
                    // Generate clear sequences
                    let clear_type = param % 3;
                    format!("\x1b[{}J{}", clear_type, text).into_bytes()
                }
                "text" => {
                    // Just plain text
                    text.into_bytes()
                }
                _ => vec![],
            }
        }
    }

    // **Feature: nexterm, Property 2: ANSI parsing is deterministic**
    // **Validates: Requirements 1.2, 2.3**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_ansi_parsing_determinism(data in ansi_sequence()) {
            // Parse the same data twice
            let mut parser1 = AnsiParser::new(24, 80);
            parser1.parse(&data);
            let state1 = parser1.get_state().clone();

            let mut parser2 = AnsiParser::new(24, 80);
            parser2.parse(&data);
            let state2 = parser2.get_state();

            // Both parsers should produce identical states
            prop_assert!(
                states_equal(&state1, state2),
                "Parsing the same ANSI sequence twice produced different states"
            );
        }

        #[test]
        fn test_ansi_parsing_multiple_times(data in ansi_sequence()) {
            // Parse the same data multiple times
            let mut states = Vec::new();

            for _ in 0..5 {
                let mut parser = AnsiParser::new(24, 80);
                parser.parse(&data);
                states.push(parser.get_state().clone());
            }

            // All states should be identical
            for i in 1..states.len() {
          prop_assert!(
                    states_equal(&states[0], &states[i]),
                    "Parsing iteration {} produced different state than iteration 0",
                    i
                );
            }
        }
    }
}
