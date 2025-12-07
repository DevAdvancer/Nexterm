//! Syntax highlighting for shell commands

use ratatui::style::{Color, Style};

/// Type of syntax element
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanType {
    /// Command name (first word)
    Command,
    /// Flag (starts with - or --)
    Flag,
    /// Argument (regular word)
    Argument,
    /// String literal (quoted)
    String,
    /// Invalid syntax
    Invalid,
    /// Whitespace
    Whitespace,
}

/// A highlighted span of text
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightedSpan {
    pub text: String,
    pub span_type: SpanType,
}

impl HighlightedSpan {
    /// Create a new highlighted span
    pub fn new(text: String, span_type: SpanType) -> Self {
        Self { text, span_type }
    }

    /// Get the style for this span
    pub fn style(&self) -> Style {
        match self.span_type {
            SpanType::Command => Style::default().fg(Color::Green),
            SpanType::Flag => Style::default().fg(Color::Cyan),
            SpanType::Argument => Style::default().fg(Color::White),
            SpanType::String => Style::default().fg(Color::Yellow),
            SpanType::Invalid => Style::default().fg(Color::Red),
            SpanType::Whitespace => Style::default(),
        }
    }
}

/// Syntax highlighter for shell commands
pub struct SyntaxHighlighter {
    enabled: bool,
}

impl SyntaxHighlighter {
    /// Create a new syntax highlighter
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    /// Enable or disable syntax highlighting
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Check if syntax highlighting is enabled
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Highlight a command string
    pub fn highlight(&self, command: &str) -> Vec<HighlightedSpan> {
        if !self.enabled {
            return vec![HighlightedSpan::new(
                command.to_string(),
                SpanType::Argument,
            )];
        }

        let mut spans = Vec::new();
        let mut chars = command.chars().peekable();
        let mut current_token = String::new();
        let mut is_first_token = true;
        let mut in_string = false;
        let mut string_delimiter = '\0';

        while let Some(ch) = chars.next() {
            // Handle string literals
            if in_string {
                current_token.push(ch);
                if ch == string_delimiter && current_token.len() > 1 {
                    // Check if it's escaped
                    let prev_char = current_token.chars().rev().nth(1);
                    if prev_char != Some('\\') {
                        spans.push(HighlightedSpan::new(
                            current_token.clone(),
                            SpanType::String,
                        ));
                        current_token.clear();
                        in_string = false;
                    }
                }
                continue;
            }

            // Start of string literal
            if (ch == '"' || ch == '\'') && current_token.is_empty() {
                in_string = true;
                string_delimiter = ch;
                current_token.push(ch);
                continue;
            }

            // Whitespace
            if ch.is_whitespace() {
                if !current_token.is_empty() {
                    let span_type = self.classify_token(&current_token, is_first_token);
                    spans.push(HighlightedSpan::new(current_token.clone(), span_type));
                    current_token.clear();
                    is_first_token = false;
                }
                spans.push(HighlightedSpan::new(
                    ch.to_string(),
                    SpanType::Whitespace,
                ));
                continue;
            }

            // Build current token
            current_token.push(ch);
        }

        // Handle remaining token
        if !current_token.is_empty() {
            if in_string {
                // Unclosed string is invalid
                spans.push(HighlightedSpan::new(current_token, SpanType::Invalid));
            } else {
                let span_type = self.classify_token(&current_token, is_first_token);
                spans.push(HighlightedSpan::new(current_token, span_type));
            }
        }

        spans
    }

    /// Classify a token based on its content and position
    fn classify_token(&self, token: &str, is_first: bool) -> SpanType {
        if is_first {
            SpanType::Command
        } else if token.starts_with("--") || token.starts_with('-') {
            SpanType::Flag
        } else {
            SpanType::Argument
        }
    }

    /// Validate command syntax and return invalid spans
    pub fn validate(&self, command: &str) -> Vec<(usize, usize, String)> {
        let mut errors = Vec::new();
        let spans = self.highlight(command);

        // Check for unclosed strings
        for (i, span) in spans.iter().enumerate() {
            if span.span_type == SpanType::Invalid {
                let start = spans[..i].iter().map(|s| s.text.len()).sum();
                let end = start + span.text.len();
                errors.push((start, end, "Unclosed string".to_string()));
            }
        }

        errors
    }
}

impl Default for SyntaxHighlighter {
    fn default() -> Self {
        Self::new(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_highlighter() {
        let highlighter = SyntaxHighlighter::new(true);
        assert!(highlighter.is_enabled());

        let highlighter = SyntaxHighlighter::new(false);
        assert!(!highlighter.is_enabled());
    }

    #[test]
    fn test_set_enabled() {
        let mut highlighter = SyntaxHighlighter::new(true);
        assert!(highlighter.is_enabled());

        highlighter.set_enabled(false);
        assert!(!highlighter.is_enabled());

        highlighter.set_enabled(true);
        assert!(highlighter.is_enabled());
    }

    #[test]
    fn test_highlight_simple_command() {
        let highlighter = SyntaxHighlighter::new(true);
        let spans = highlighter.highlight("ls");

        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].text, "ls");
        assert_eq!(spans[0].span_type, SpanType::Command);
    }

    #[test]
    fn test_highlight_command_with_flags() {
        let highlighter = SyntaxHighlighter::new(true);
        let spans = highlighter.highlight("ls -la");

        assert_eq!(spans.len(), 3); // "ls", " ", "-la"
        assert_eq!(spans[0].span_type, SpanType::Command);
        assert_eq!(spans[1].span_type, SpanType::Whitespace);
        assert_eq!(spans[2].span_type, SpanType::Flag);
    }

    #[test]
    fn test_highlight_command_with_long_flags() {
        let highlighter = SyntaxHighlighter::new(true);
        let spans = highlighter.highlight("ls --all --human-readable");

        let non_whitespace: Vec<_> = spans
            .iter()
            .filter(|s| s.span_type != SpanType::Whitespace)
            .collect();

        assert_eq!(non_whitespace.len(), 3);
        assert_eq!(non_whitespace[0].span_type, SpanType::Command);
        assert_eq!(non_whitespace[1].span_type, SpanType::Flag);
        assert_eq!(non_whitespace[2].span_type, SpanType::Flag);
    }

    #[test]
    fn test_highlight_command_with_arguments() {
        let highlighter = SyntaxHighlighter::new(true);
        let spans = highlighter.highlight("cp file1.txt file2.txt");

        let non_whitespace: Vec<_> = spans
            .iter()
            .filter(|s| s.span_type != SpanType::Whitespace)
            .collect();

        assert_eq!(non_whitespace.len(), 3);
        assert_eq!(non_whitespace[0].span_type, SpanType::Command);
        assert_eq!(non_whitespace[1].span_type, SpanType::Argument);
        assert_eq!(non_whitespace[2].span_type, SpanType::Argument);
    }

    #[test]
    fn test_highlight_command_with_strings() {
        let highlighter = SyntaxHighlighter::new(true);
        let spans = highlighter.highlight(r#"echo "hello world""#);

        let non_whitespace: Vec<_> = spans
            .iter()
            .filter(|s| s.span_type != SpanType::Whitespace)
            .collect();

        assert_eq!(non_whitespace.len(), 2);
        assert_eq!(non_whitespace[0].span_type, SpanType::Command);
        assert_eq!(non_whitespace[1].span_type, SpanType::String);
        assert_eq!(non_whitespace[1].text, r#""hello world""#);
    }

    #[test]
    fn test_highlight_command_with_single_quotes() {
        let highlighter = SyntaxHighlighter::new(true);
        let spans = highlighter.highlight("echo 'hello world'");

        let non_whitespace: Vec<_> = spans
            .iter()
            .filter(|s| s.span_type != SpanType::Whitespace)
            .collect();

        assert_eq!(non_whitespace.len(), 2);
        assert_eq!(non_whitespace[0].span_type, SpanType::Command);
        assert_eq!(non_whitespace[1].span_type, SpanType::String);
    }

    #[test]
    fn test_highlight_unclosed_string() {
        let highlighter = SyntaxHighlighter::new(true);
        let spans = highlighter.highlight(r#"echo "hello"#);

        let non_whitespace: Vec<_> = spans
            .iter()
            .filter(|s| s.span_type != SpanType::Whitespace)
            .collect();

        assert_eq!(non_whitespace.len(), 2);
        assert_eq!(non_whitespace[0].span_type, SpanType::Command);
        assert_eq!(non_whitespace[1].span_type, SpanType::Invalid);
    }

    #[test]
    fn test_highlight_disabled() {
        let highlighter = SyntaxHighlighter::new(false);
        let spans = highlighter.highlight("ls -la");

        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].text, "ls -la");
        assert_eq!(spans[0].span_type, SpanType::Argument);
    }

    #[test]
    fn test_highlight_complex_command() {
        let highlighter = SyntaxHighlighter::new(true);
        let spans = highlighter.highlight(r#"git commit -m "Initial commit" --amend"#);

        let non_whitespace: Vec<_> = spans
            .iter()
            .filter(|s| s.span_type != SpanType::Whitespace)
            .collect();

        assert_eq!(non_whitespace[0].span_type, SpanType::Command);
        assert_eq!(non_whitespace[1].span_type, SpanType::Argument);
        assert_eq!(non_whitespace[2].span_type, SpanType::Flag);
        assert_eq!(non_whitespace[3].span_type, SpanType::String);
        assert_eq!(non_whitespace[4].span_type, SpanType::Flag);
    }

    #[test]
    fn test_validate_valid_command() {
        let highlighter = SyntaxHighlighter::new(true);
        let errors = highlighter.validate("ls -la");
        assert!(errors.is_empty());
    }

    #[test]
    fn test_validate_unclosed_string() {
        let highlighter = SyntaxHighlighter::new(true);
        let errors = highlighter.validate(r#"echo "hello"#);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].2.contains("Unclosed string"));
    }

    #[test]
    fn test_span_styles() {
        assert_eq!(
            HighlightedSpan::new("ls".to_string(), SpanType::Command).style(),
            Style::default().fg(Color::Green)
        );
        assert_eq!(
            HighlightedSpan::new("-la".to_string(), SpanType::Flag).style(),
            Style::default().fg(Color::Cyan)
        );
        assert_eq!(
            HighlightedSpan::new("file".to_string(), SpanType::Argument).style(),
            Style::default().fg(Color::White)
        );
        assert_eq!(
            HighlightedSpan::new("\"text\"".to_string(), SpanType::String).style(),
            Style::default().fg(Color::Yellow)
        );
        assert_eq!(
            HighlightedSpan::new("bad".to_string(), SpanType::Invalid).style(),
            Style::default().fg(Color::Red)
        );
    }

    #[test]
    fn test_empty_command() {
        let highlighter = SyntaxHighlighter::new(true);
        let spans = highlighter.highlight("");
        assert!(spans.is_empty());
    }

    #[test]
    fn test_whitespace_only() {
        let highlighter = SyntaxHighlighter::new(true);
        let spans = highlighter.highlight("   ");
        assert_eq!(spans.len(), 3);
        assert!(spans.iter().all(|s| s.span_type == SpanType::Whitespace));
    }

    #[test]
    fn test_multiple_spaces() {
        let highlighter = SyntaxHighlighter::new(true);
        let spans = highlighter.highlight("ls  -la");

        assert_eq!(spans.len(), 4); // "ls", " ", " ", "-la"
        assert_eq!(spans[0].span_type, SpanType::Command);
        assert_eq!(spans[1].span_type, SpanType::Whitespace);
        assert_eq!(spans[2].span_type, SpanType::Whitespace);
        assert_eq!(spans[3].span_type, SpanType::Flag);
    }
}


#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    // Generator for valid command strings
    fn command_string() -> impl Strategy<Value = String> {
        prop::collection::vec(
            prop_oneof![
                "[a-z]{2,10}",           // command names
                "-[a-z]",                // short flags
                "--[a-z]{2,10}",         // long flags
                "[a-zA-Z0-9_./]+",       // arguments
                "\"[a-zA-Z0-9 ]+\"",     // double quoted strings
                "'[a-zA-Z0-9 ]+'",       // single quoted strings
            ],
            1..10,
        )
        .prop_map(|parts| parts.join(" "))
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        /// **Feature: nexterm, Property 38: Commands are syntax highlighted**
        /// **Validates: Requirements 14.1, 14.2**
        ///
        /// *For any* command typed or displayed, command names, flags, arguments,
        /// and strings SHALL be rendered in distinct colors
        #[test]
        fn test_commands_are_syntax_highlighted(cmd in command_string()) {
            let highlighter = SyntaxHighlighter::new(true);
            let spans = highlighter.highlight(&cmd);

            // All non-empty commands should have at least one span
            if !cmd.trim().is_empty() {
                assert!(!spans.is_empty(), "Command '{}' should produce spans", cmd);

                // Check that different span types have different colors
                let command_style = HighlightedSpan::new("".to_string(), SpanType::Command).style();
                let flag_style = HighlightedSpan::new("".to_string(), SpanType::Flag).style();
                let string_style = HighlightedSpan::new("".to_string(), SpanType::String).style();

                // Verify distinct colors
                assert_ne!(command_style, flag_style);
                assert_ne!(command_style, string_style);
                assert_ne!(flag_style, string_style);
            }
        }

        /// **Feature: nexterm, Property 39: Syntax highlighting updates in real-time**
        /// **Validates: Requirements 14.3**
        ///
        /// *For any* command being edited, syntax highlighting SHALL update within 50ms
        /// of each keystroke (tested by ensuring highlighting is deterministic and fast)
        #[test]
        fn test_syntax_highlighting_updates_realtime(cmd in command_string()) {
            let highlighter = SyntaxHighlighter::new(true);

            // Simulate real-time editing by highlighting progressively longer prefixes
            for i in 1..=cmd.len() {
                let prefix = &cmd[..i];
                let start = std::time::Instant::now();
                let _spans = highlighter.highlight(prefix);
                let elapsed = start.elapsed();

                // Should complete in well under 50ms (we check for 10ms to be safe)
                assert!(elapsed.as_millis() < 10,
                    "Highlighting took {}ms, should be < 10ms", elapsed.as_millis());
            }
        }

        /// **Feature: nexterm, Property 40: Invalid syntax is highlighted as warning**
        /// **Validates: Requirements 14.4**
        ///
        /// *For any* command with invalid syntax, the problematic portion SHALL be
        /// highlighted in a warning color
        #[test]
        fn test_invalid_syntax_highlighted_as_warning(text in "[a-z]{2,10}") {
            let highlighter = SyntaxHighlighter::new(true);

            // Create invalid command with unclosed string
            let invalid_cmd = format!(r#"{} "unclosed"#, text);
            let spans = highlighter.highlight(&invalid_cmd);

            // Should have at least one invalid span
            let has_invalid = spans.iter().any(|s| s.span_type == SpanType::Invalid);
            assert!(has_invalid, "Unclosed string should be marked as invalid");

            // Invalid spans should have red color
            let invalid_spans: Vec<_> = spans.iter()
                .filter(|s| s.span_type == SpanType::Invalid)
                .collect();

            for span in invalid_spans {
                assert_eq!(span.style().fg, Some(Color::Red),
                    "Invalid syntax should be highlighted in red");
            }
        }

        /// **Feature: nexterm, Property 41: Disabled highlighting shows plain text**
        /// **Validates: Requirements 14.5**
        ///
        /// *For any* command when syntax highlighting is disabled in config,
        /// the command SHALL be displayed without color formatting
        #[test]
        fn test_disabled_highlighting_shows_plain_text(cmd in command_string()) {
            let highlighter = SyntaxHighlighter::new(false);
            let spans = highlighter.highlight(&cmd);

            // When disabled, should return single span with entire command
            if !cmd.is_empty() {
                assert_eq!(spans.len(), 1, "Disabled highlighting should return single span");
                assert_eq!(spans[0].text, cmd, "Span should contain entire command");
                assert_eq!(spans[0].span_type, SpanType::Argument,
                    "Disabled highlighting should use Argument type");
            }
        }
    }
}
