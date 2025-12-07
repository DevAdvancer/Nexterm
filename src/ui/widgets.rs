//! Custom widgets for the Nexterm UI
//!
//! This module provides the AI sidebar widget that displays AI responses,
//! loading indicators, and interactive prompts for the user.
//!
//! # Example
//!
//! ```no_run
//! use nexterm::ui::widgets::{AiSidebarWidget, AiSidebarState};
//! use ratatui::{backend::CrosstermBackend, Terminal};
//! use std::io;
//!
//! fn main() -> io::Result<()> {
//!     let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
//!     let mut widget = AiSidebarWidget::new();
//!
//!     // Set the widget state to show a loading indicator
//!     widget.set_state(AiSidebarState::Loading {
//!         message: "Translating command...".to_string(),
//!     });
//!
//!     // Render the widget
//!     terminal.draw(|f| {
//!         let area = f.size();
//!         f.render_widget(&widget, area);
//!     })?;
//!
//!     Ok(())
//! }
//! ```

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget, Wrap},
};

use crate::ai::{DangerAssessment, ErrorAnalysis, RiskLevel};

/// Represents the current state of the AI sidebar
#[derive(Debug, Clone, PartialEq)]
pub enum AiSidebarState {
    /// No AI activity
    Idle,
    /// AI is processing a request
    Loading { message: String },
    /// Natural language command translation result
    Translation { original: String, translated: String },
    /// Command explanation
    Explanation { command: String, explanation: String },
    /// Error analysis with suggested fix
    ErrorAnalysis { analysis: ErrorAnalysis },
    /// Autocomplete suggestions
    Suggestions { partial: String, suggestions: Vec<String> },
    /// Danger warning
    DangerWarning { assessment: DangerAssessment },
}

/// AI sidebar widget for displaying AI responses and status
pub struct AiSidebarWidget {
    state: AiSidebarState,
    scroll_offset: u16,
}

impl AiSidebarWidget {
    /// Create a new AI sidebar widget
    pub fn new() -> Self {
        Self {
            state: AiSidebarState::Idle,
            scroll_offset: 0,
        }
    }

    /// Update the sidebar state
    pub fn set_state(&mut self, state: AiSidebarState) {
        self.state = state;
        self.scroll_offset = 0; // Reset scroll when state changes
    }

    /// Get the current state
    pub fn state(&self) -> &AiSidebarState {
        &self.state
    }

    /// Scroll down by the specified number of lines
    pub fn scroll_down(&mut self, lines: u16) {
        self.scroll_offset = self.scroll_offset.saturating_add(lines);
    }

    /// Scroll up by the specified number of lines
    pub fn scroll_up(&mut self, lines: u16) {
        self.scroll_offset = self.scroll_offset.saturating_sub(lines);
    }

    /// Reset scroll to top
    pub fn reset_scroll(&mut self) {
        self.scroll_offset = 0;
    }

    /// Get the current scroll offset
    pub fn scroll_offset(&self) -> u16 {
        self.scroll_offset
    }

    /// Render the widget content based on current state
    fn render_content(&self) -> Vec<Line<'static>> {
        match &self.state {
            AiSidebarState::Idle => {
                vec![
                    Line::from(Span::styled(
                        "AI Assistant",
                        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                    )),
                    Line::from(""),
                    Line::from(Span::styled(
                        "Ready to assist",
                        Style::default().fg(Color::Gray),
                    )),
                ]
            }
            AiSidebarState::Loading { message } => {
                vec![
                    Line::from(Span::styled(
                        "⏳ Processing...",
                        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
                    )),
                    Line::from(""),
                    Line::from(Span::styled(
                        message.clone(),
                        Style::default().fg(Color::Gray),
                    )),
                ]
            }
            AiSidebarState::Translation {
                original,
                translated,
            } => {
                let lines = vec![
                    Line::from(Span::styled(
                        "💬 Translation",
                        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
                    )),
                    Line::from(""),
                    Line::from(Span::styled(
                        "Original:",
                        Style::default().fg(Color::Cyan),
                    )),
                    Line::from(Span::styled(
                        original.clone(),
                        Style::default().fg(Color::White),
                    )),
                    Line::from(""),
                    Line::from(Span::styled(
                        "Command:",
                        Style::default().fg(Color::Cyan),
                    )),
                    Line::from(Span::styled(
                        translated.clone(),
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    )),
                    Line::from(""),
                    Line::from(Span::styled(
                        "Press Enter to execute, Esc to cancel",
                        Style::default().fg(Color::Gray).add_modifier(Modifier::ITALIC),
                    )),
                ];
                lines
            }
            AiSidebarState::Explanation {
                command,
                explanation,
            } => {
                let mut lines = vec![
                    Line::from(Span::styled(
                        "📖 Explanation",
                        Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD),
                    )),
                    Line::from(""),
                    Line::from(Span::styled(
                        "Command:",
                        Style::default().fg(Color::Cyan),
                    )),
                    Line::from(Span::styled(
                        command.clone(),
                        Style::default().fg(Color::White),
                    )),
                    Line::from(""),
                ];

                // Split explanation into lines for better readability
                for line in explanation.lines() {
                    lines.push(Line::from(Span::styled(
                        line.to_string(),
                        Style::default().fg(Color::White),
                    )));
                }

                lines
            }
            AiSidebarState::ErrorAnalysis { analysis } => {
                let mut lines = vec![
                    Line::from(Span::styled(
                        "❌ Error Analysis",
                        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                    )),
                    Line::from(""),
                    Line::from(Span::styled(
                        "Explanation:",
                        Style::default().fg(Color::Cyan),
                    )),
                ];

                // Add explanation lines
                for line in analysis.explanation.lines() {
                    lines.push(Line::from(Span::styled(
                        line.to_string(),
                        Style::default().fg(Color::White),
                    )));
                }

                // Add suggested fix if available
                if let Some(fix) = &analysis.suggested_fix {
                    lines.push(Line::from(""));
                    lines.push(Line::from(Span::styled(
                        "Suggested Fix:",
                        Style::default().fg(Color::Green),
                    )));
                    lines.push(Line::from(Span::styled(
                        fix.clone(),
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    )));
                    lines.push(Line::from(""));
                    lines.push(Line::from(Span::styled(
                        "Press Enter to execute fix",
                        Style::default().fg(Color::Gray).add_modifier(Modifier::ITALIC),
                    )));
                }

                // Add related docs if available
                if !analysis.related_docs.is_empty() {
                    lines.push(Line::from(""));
                    lines.push(Line::from(Span::styled(
                        "Related Documentation:",
                        Style::default().fg(Color::Cyan),
                    )));
                    for doc in &analysis.related_docs {
                        lines.push(Line::from(Span::styled(
                            format!("• {}", doc),
                            Style::default().fg(Color::Blue),
                        )));
                    }
                }

                lines
            }
            AiSidebarState::Suggestions {
                partial,
                suggestions,
            } => {
                let mut lines = vec![
                    Line::from(Span::styled(
                        "💡 Suggestions",
                        Style::default()
                            .fg(Color::Magenta)
                            .add_modifier(Modifier::BOLD),
                    )),
                    Line::from(""),
                    Line::from(Span::styled(
                        format!("For: {}", partial),
                        Style::default().fg(Color::Gray),
                    )),
                    Line::from(""),
                ];

                if suggestions.is_empty() {
                    lines.push(Line::from(Span::styled(
                        "No suggestions available",
                        Style::default().fg(Color::Gray).add_modifier(Modifier::ITALIC),
                    )));
                } else {
                    for (i, suggestion) in suggestions.iter().enumerate() {
                        lines.push(Line::from(Span::styled(
                            format!("{}. {}", i + 1, suggestion),
                            Style::default().fg(Color::White),
                        )));
                    }
                    lines.push(Line::from(""));
                    lines.push(Line::from(Span::styled(
                        "Press Tab to accept first suggestion",
                        Style::default().fg(Color::Gray).add_modifier(Modifier::ITALIC),
                    )));
                }

                lines
            }
            AiSidebarState::DangerWarning { assessment } => {
                let risk_color = match assessment.risk_level {
                    RiskLevel::Safe => Color::Green,
                    RiskLevel::Low => Color::Yellow,
                    RiskLevel::Medium => Color::LightYellow,
                    RiskLevel::High => Color::LightRed,
                    RiskLevel::Critical => Color::Red,
                };

                let mut lines = vec![
                    Line::from(Span::styled(
                        "⚠️  Danger Warning",
                        Style::default().fg(risk_color).add_modifier(Modifier::BOLD),
                    )),
                    Line::from(""),
                    Line::from(Span::styled(
                        format!("Risk Level: {:?}", assessment.risk_level),
                        Style::default().fg(risk_color).add_modifier(Modifier::BOLD),
                    )),
                    Line::from(""),
                ];

                if !assessment.consequences.is_empty() {
                    lines.push(Line::from(Span::styled(
                        "Potential Consequences:",
                        Style::default().fg(Color::Cyan),
                    )));
                    for consequence in &assessment.consequences {
                        lines.push(Line::from(Span::styled(
                            format!("• {}", consequence),
                            Style::default().fg(Color::White),
                        )));
                    }
                    lines.push(Line::from(""));
                }

                if let Some(alternative) = &assessment.safer_alternative {
                    lines.push(Line::from(Span::styled(
                        "Safer Alternative:",
                        Style::default().fg(Color::Green),
                    )));
                    lines.push(Line::from(Span::styled(
                        alternative.clone(),
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    )));
                    lines.push(Line::from(""));
                }

                if assessment.is_dangerous {
                    lines.push(Line::from(Span::styled(
                        "Press Y to confirm execution, N to cancel",
                        Style::default().fg(Color::Gray).add_modifier(Modifier::ITALIC),
                    )));
                }

                lines
            }
        }
    }
}

impl Widget for &AiSidebarWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" AI Assistant ")
            .border_style(Style::default().fg(Color::Cyan));

        let inner = block.inner(area);
        block.render(area, buf);

        let content = self.render_content();
        let paragraph = Paragraph::new(content)
            .wrap(Wrap { trim: true })
            .scroll((self.scroll_offset, 0));

        paragraph.render(inner, buf);
    }
}

impl Default for AiSidebarWidget {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_widget_starts_idle() {
        let widget = AiSidebarWidget::new();
        assert_eq!(widget.state(), &AiSidebarState::Idle);
        assert_eq!(widget.scroll_offset(), 0);
    }

    #[test]
    fn test_set_state_resets_scroll() {
        let mut widget = AiSidebarWidget::new();
        widget.scroll_down(5);
        assert_eq!(widget.scroll_offset(), 5);

        widget.set_state(AiSidebarState::Loading {
            message: "Test".to_string(),
        });
        assert_eq!(widget.scroll_offset(), 0);
    }

    #[test]
    fn test_scroll_down() {
        let mut widget = AiSidebarWidget::new();
        widget.scroll_down(3);
        assert_eq!(widget.scroll_offset(), 3);
        widget.scroll_down(2);
        assert_eq!(widget.scroll_offset(), 5);
    }

    #[test]
    fn test_scroll_up() {
        let mut widget = AiSidebarWidget::new();
        widget.scroll_down(5);
        widget.scroll_up(2);
        assert_eq!(widget.scroll_offset(), 3);
    }

    #[test]
    fn test_scroll_up_saturates_at_zero() {
        let mut widget = AiSidebarWidget::new();
        widget.scroll_up(5);
        assert_eq!(widget.scroll_offset(), 0);
    }

    #[test]
    fn test_reset_scroll() {
        let mut widget = AiSidebarWidget::new();
        widget.scroll_down(10);
        widget.reset_scroll();
        assert_eq!(widget.scroll_offset(), 0);
    }

    #[test]
    fn test_idle_state_content() {
        let widget = AiSidebarWidget::new();
        let content = widget.render_content();
        assert!(!content.is_empty());
        // Should contain "AI Assistant" and "Ready to assist"
    }

    #[test]
    fn test_loading_state_content() {
        let mut widget = AiSidebarWidget::new();
        widget.set_state(AiSidebarState::Loading {
            message: "Translating command...".to_string(),
        });
        let content = widget.render_content();
        assert!(!content.is_empty());
        // Should contain loading indicator
    }

    #[test]
    fn test_translation_state_content() {
        let mut widget = AiSidebarWidget::new();
        widget.set_state(AiSidebarState::Translation {
            original: "list files".to_string(),
            translated: "ls -la".to_string(),
        });
        let content = widget.render_content();
        assert!(!content.is_empty());
        // Should contain both original and translated text
    }

    #[test]
    fn test_explanation_state_content() {
        let mut widget = AiSidebarWidget::new();
        widget.set_state(AiSidebarState::Explanation {
            command: "ls -la".to_string(),
            explanation: "Lists all files with details".to_string(),
        });
        let content = widget.render_content();
        assert!(!content.is_empty());
    }

    #[test]
    fn test_error_analysis_state_content() {
        let mut widget = AiSidebarWidget::new();
        widget.set_state(AiSidebarState::ErrorAnalysis {
            analysis: ErrorAnalysis {
                explanation: "File not found".to_string(),
                suggested_fix: Some("touch file.txt".to_string()),
                related_docs: vec!["man touch".to_string()],
            },
        });
        let content = widget.render_content();
        assert!(!content.is_empty());
    }

    #[test]
    fn test_suggestions_state_content() {
        let mut widget = AiSidebarWidget::new();
        widget.set_state(AiSidebarState::Suggestions {
            partial: "git co".to_string(),
            suggestions: vec!["git commit".to_string(), "git checkout".to_string()],
        });
        let content = widget.render_content();
        assert!(!content.is_empty());
    }

    #[test]
    fn test_suggestions_empty() {
        let mut widget = AiSidebarWidget::new();
        widget.set_state(AiSidebarState::Suggestions {
            partial: "xyz".to_string(),
            suggestions: vec![],
        });
        let content = widget.render_content();
        assert!(!content.is_empty());
        // Should show "No suggestions available"
    }

    #[test]
    fn test_danger_warning_state_content() {
        let mut widget = AiSidebarWidget::new();
        widget.set_state(AiSidebarState::DangerWarning {
            assessment: DangerAssessment {
                is_dangerous: true,
                risk_level: RiskLevel::High,
                consequences: vec!["Data loss".to_string()],
                safer_alternative: Some("Use rm -i".to_string()),
            },
        });
        let content = widget.render_content();
        assert!(!content.is_empty());
    }

    #[test]
    fn test_danger_warning_all_risk_levels() {
        for risk_level in [
            RiskLevel::Safe,
            RiskLevel::Low,
            RiskLevel::Medium,
            RiskLevel::High,
            RiskLevel::Critical,
        ] {
            let mut widget = AiSidebarWidget::new();
            widget.set_state(AiSidebarState::DangerWarning {
                assessment: DangerAssessment {
                    is_dangerous: true,
                    risk_level,
                    consequences: vec![],
                    safer_alternative: None,
                },
            });
            let content = widget.render_content();
            assert!(!content.is_empty());
        }
    }

    #[test]
    fn test_widget_rendering_with_buffer() {
        use ratatui::backend::TestBackend;
        use ratatui::Terminal;

        let backend = TestBackend::new(40, 20);
        let mut terminal = Terminal::new(backend).unwrap();

        let widget = AiSidebarWidget::new();

        terminal
            .draw(|f| {
                let area = f.size();
                f.render_widget(&widget, area);
            })
            .unwrap();

        // Verify the widget renders without panicking
    }

    #[test]
    fn test_multiline_explanation_wrapping() {
        let mut widget = AiSidebarWidget::new();
        let long_explanation = "This is a very long explanation that spans multiple lines.\n\
                                It should be properly wrapped and displayed in the sidebar.\n\
                                Each line should be rendered correctly.";

        widget.set_state(AiSidebarState::Explanation {
            command: "test".to_string(),
            explanation: long_explanation.to_string(),
        });

        let content = widget.render_content();
        // Should have title + empty line + "Command:" + command + empty line + 3 explanation lines
        assert!(content.len() >= 7);
    }

    #[test]
    fn test_error_analysis_with_all_fields() {
        let mut widget = AiSidebarWidget::new();
        widget.set_state(AiSidebarState::ErrorAnalysis {
            analysis: ErrorAnalysis {
                explanation: "The command failed because the file does not exist.\nYou need to create it first.".to_string(),
                suggested_fix: Some("touch myfile.txt && chmod +x myfile.txt".to_string()),
                related_docs: vec![
                    "man touch".to_string(),
                    "man chmod".to_string(),
                    "https://example.com/docs".to_string(),
                ],
            },
        });

        let content = widget.render_content();
        assert!(!content.is_empty());
        // Should contain explanation, suggested fix, and related docs sections
    }

    #[test]
    fn test_danger_warning_with_all_fields() {
        let mut widget = AiSidebarWidget::new();
        widget.set_state(AiSidebarState::DangerWarning {
            assessment: DangerAssessment {
                is_dangerous: true,
                risk_level: RiskLevel::Critical,
                consequences: vec![
                    "Complete data loss".to_string(),
                    "System may become unbootable".to_string(),
                    "Recovery may be impossible".to_string(),
                ],
                safer_alternative: Some("Use rm -i to confirm each deletion".to_string()),
            },
        });

        let content = widget.render_content();
        assert!(!content.is_empty());
        // Should contain risk level, consequences, and safer alternative
    }

    #[test]
    fn test_scroll_offset_bounds() {
        let mut widget = AiSidebarWidget::new();

        // Scroll down a lot
        for _ in 0..1000 {
            widget.scroll_down(1);
        }
        assert_eq!(widget.scroll_offset(), 1000);

        // Scroll up beyond zero
        for _ in 0..2000 {
            widget.scroll_up(1);
        }
        assert_eq!(widget.scroll_offset(), 0);
    }

    #[test]
    fn test_state_transitions() {
        let mut widget = AiSidebarWidget::new();

        // Idle -> Loading
        widget.set_state(AiSidebarState::Loading {
            message: "Processing...".to_string(),
        });
        assert!(matches!(widget.state(), AiSidebarState::Loading { .. }));

        // Loading -> Translation
        widget.set_state(AiSidebarState::Translation {
            original: "list files".to_string(),
            translated: "ls -la".to_string(),
        });
        assert!(matches!(widget.state(), AiSidebarState::Translation { .. }));

        // Translation -> Idle
        widget.set_state(AiSidebarState::Idle);
        assert_eq!(widget.state(), &AiSidebarState::Idle);
    }
}
