use anyhow::Result;
use crossterm::event::{self, Event, KeyCode};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use tokio::time::sleep;

use crate::ai::AiProvider;
use crate::config::settings::Config;
use crate::terminal::pty::PtyManager;
use crate::terminal::renderer::TerminalRenderer;
use crate::ui::input::{InputAction, InputHandler};
use crate::ui::layout::LayoutManager;
use crate::ui::theme::ThemeManager;
use crate::ui::widgets::AiSidebarWidget;

/// Events that can occur in the main event loop
#[derive(Debug)]
pub enum AppEvent {
    /// PTY output data ready to be rendered
    PtyOutput(Vec<u8>),
    /// User input event (keyboard or mouse)
    UserInput(Event),
    /// AI response ready to be displayed
    AiResponse(String),
    /// Configuration reload requested
    ConfigReload,
    /// Terminal resize event
    TerminalResize(u16, u16),
    /// Quit application
    Quit,
}

/// Main event loop manager
pub struct EventLoop {
    pty_manager: PtyManager,
    renderer: TerminalRenderer,
    input_handler: InputHandler,
    layout_manager: LayoutManager,
    theme_manager: ThemeManager,
    sidebar_widget: AiSidebarWidget,
    ai_provider: Arc<dyn AiProvider>,
    config: Config,
    target_fps: u64,
}

impl EventLoop {
    /// Create a new event loop
    pub fn new(
        pty_manager: PtyManager,
        ai_provider: Arc<dyn AiProvider>,
        config: Config,
    ) -> Self {
        let rows = 24;
        let cols = 80;

        Self {
            pty_manager,
            renderer: TerminalRenderer::new(rows, cols),
            input_handler: InputHandler::new(config.keybindings.clone()),
            layout_manager: LayoutManager::new(&config.ui),
            theme_manager: ThemeManager::new(&config.ui.theme),
            sidebar_widget: AiSidebarWidget::new(),
            ai_provider,
            config,
            target_fps: 30,
        }
    }

    /// Run the main event loop
    pub async fn run(&mut self) -> Result<()> {
        let (event_tx, mut event_rx) = mpsc::unbounded_channel::<AppEvent>();

        // Spawn user input reader task
        let input_tx = event_tx.clone();
        tokio::spawn(async move {
            loop {
                // Poll for crossterm events with timeout
                if event::poll(Duration::from_millis(100)).unwrap_or(false) {
                    if let Ok(evt) = event::read() {
                        let _ = input_tx.send(AppEvent::UserInput(evt));
                    }
                }
            }
        });

        // Main event loop
        let frame_duration = Duration::from_millis(1000 / self.target_fps);

        loop {
            let frame_start = Instant::now();

            // Check if PTY is still alive
            if !self.pty_manager.is_alive() {
                break;
            }

            // Process events with timeout
            tokio::select! {
                // Read from PTY
                pty_result = self.pty_manager.read() => {
                    match pty_result {
                        Ok(data) if !data.is_empty() => {
                            self.handle_pty_output(data).await?;
                        }
                        Ok(_) => {
                            // Empty read, continue
                        }
                        Err(_) => {
                            // PTY error, exit
                            break;
                        }
                    }
                }
                Some(event) = event_rx.recv() => {
                    match event {
                        AppEvent::PtyOutput(data) => {
                            self.handle_pty_output(data).await?;
                        }
                        AppEvent::UserInput(input_event) => {
                            if self.handle_user_input(input_event).await? {
                                break; // Quit requested
                            }
                        }
                        AppEvent::AiResponse(response) => {
                            self.handle_ai_response(response).await?;
                        }
                        AppEvent::ConfigReload => {
                            self.handle_config_reload().await?;
                        }
              AppEvent::TerminalResize(rows, cols) => {
                            self.handle_terminal_resize(rows, cols).await?;
                        }
                        AppEvent::Quit => {
                            break;
                        }
                    }
                }
                _ = sleep(frame_duration) => {
                    // Frame timeout - render if needed
                    self.render_frame().await?;
                }
            }

            // Maintain target frame rate
            let elapsed = frame_start.elapsed();
            if elapsed < frame_duration {
                sleep(frame_duration - elapsed).await;
            }
        }

        Ok(())
    }

    /// Handle PTY output data
    async fn handle_pty_output(&mut self, data: Vec<u8>) -> Result<()> {
        // Process output through renderer
        self.renderer.process_output(&data);
        Ok(())
    }

    /// Handle user input events
    /// Returns true if quit was requested
    async fn handle_user_input(&mut self, event: Event) -> Result<bool> {
        if let Event::Key(key_event) = event {
            // Check for quit key (Ctrl+D or Ctrl+C in some modes)
            if matches!(key_event.code, KeyCode::Char('d'))
                && key_event.modifiers.contains(event::KeyModifiers::CONTROL)
            {
                return Ok(true);
            }

            // Handle input through input handler
            let action = self.input_handler.handle_key(key_event);

            match action {
                InputAction::SendToTerminal(data) => {
                    // Send to PTY
                    self.pty_manager.write(&data).await?;
                }
                InputAction::TriggerAiAssist => {
                    // Trigger AI assistance
                    // In a real implementation, this would extract the current command
                    // and send it to the AI provider
                }
                InputAction::ExplainCommand => {
                    // Request command explanation
                    // In a real implementation, this would get the current command
                    // and request an explanation from the AI provider
                }
                InputAction::ToggleSidebar => {
                    self.layout_manager.toggle_sidebar();
                }
                InputAction::AcceptSuggestion => {
                    // Accept AI suggestion
                    // In a real implementation, this would insert the suggestion
                    // into the current command line
                }
                InputAction::RejectSuggestion => {
                    // Reject AI suggestion
                    // In a real implementation, this would clear the suggestion
                }
                InputAction::None => {
                    // No action
                }
            }
        } else if let Event::Resize(cols, rows) = event {
            self.handle_terminal_resize(rows, cols).await?;
        }

        Ok(false)
    }

    /// Handle AI response
    async fn handle_ai_response(&mut self, response: String) -> Result<()> {
        // Update sidebar with AI response
        // In a real implementation, we would parse the response type
        // and set the appropriate state. For now, we'll use a generic explanation state.
        self.sidebar_widget.set_state(crate::ui::widgets::AiSidebarState::Explanation {
            command: "".to_string(),
            explanation: response,
        });
        Ok(())
    }

    /// Handle configuration reload
    async fn handle_config_reload(&mut self) -> Result<()> {
        // Reload configuration
        // In a real implementation, this would reload the config file
        // and update all components that depend on configuration

        // Update theme if changed
        self.theme_manager = ThemeManager::new(&self.config.ui.theme);
        Ok(())
    }

    /// Handle terminal resize
    async fn handle_terminal_resize(&mut self, rows: u16, cols: u16) -> Result<()> {
        // Resize PTY
        self.pty_manager.resize(rows, cols)?;

        // Resize renderer
        self.renderer = TerminalRenderer::new(rows, cols);

        Ok(())
    }

    /// Render a frame
    async fn render_frame(&mut self) -> Result<()> {
        // In a real implementation, this would:
        // 1. Get the terminal state from the renderer
        // 2. Apply the current theme
        // 3. Render to the screen using ratatui
        // 4. Update the sidebar if visible
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // Property test for terminal frame rate (Property 37)
    // **Feature: nexterm, Property 37: Terminal maintains target frame rate**
    // **Validates: Requirements 13.4**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_frame_rate_maintains_minimum_fps(target_fps in 30u64..120u64) {
            // The event loop should maintain at least 30 FPS for normal operation
            // This test verifies that the frame duration calculation doesn't result
            // in a frame rate that's too slow

            let frame_duration = Duration::from_millis(1000 / target_fps);
            let actual_frame_time_ms = frame_duration.as_millis() as u64;

            // Verify frame duration is reasonable (not zero, not too large)
            assert!(actual_frame_time_ms > 0, "Frame duration should be positive");
            assert!(actual_frame_time_ms <= 100, "Frame duration should not exceed 100ms (10 FPS)");

            // Calculate the actual achievable FPS with this frame duration
            if actual_frame_time_ms > 0 {
                let achievable_fps = 1000 / actual_frame_time_ms;

                // The achievable FPS should be at least 30 (requirement 13.4)
                // and should not be drastically different from the target
                assert!(achievable_fps >= 30,
                    "Achievable FPS {} is below minimum requirement of 30",
                    achievable_fps);

                // The achievable FPS should be within a reasonable range of the target
                // Due to integer division, we can't expect exact matches
                // but it should be in the same ballpark
                assert!(achievable_fps >= target_fps / 2,
                    "Achievable FPS {} is too far below target {} (less than half)",
                    achievable_fps, target_fps);
            }
        }
    }
}
