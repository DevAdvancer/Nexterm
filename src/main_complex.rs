mod terminal;
mod ai;
mod ui;
mod config;
mod utils;
mod error;
mod logging;
mod event_loop;

use anyhow::Result;
use clap::Parser;
use config::settings::ConfigManager;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::sleep;

/// Nexterm - AI-Powered Terminal Emulator
#[derive(Parser, Debug)]
#[command(name = "nexterm")]
#[command(author = "Nexterm Contributors")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(about = "A modern terminal emulator with AI-powered assistance", long_about = None)]
struct Cli {
    /// Path to custom configuration file
    #[arg(short, long, value_name = "FILE")]
    config: Option<PathBuf>,

    /// Shell to use (overrides default shell detection)
    #[arg(short, long, value_name = "SHELL")]
    shell: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Parse command line arguments
    let cli = Cli::parse();

    // Load configuration
    let config_manager = if let Some(config_path) = cli.config {
        ConfigManager::load_from_path(config_path)?
    } else {
        ConfigManager::load()?
    };

    let config = config_manager.get_config();

    // Initialize logging
    let log_config = logging::LoggerConfig {
        debug_mode: false,
        log_file: None,
        min_level: logging::LogLevel::Info,
    };
    let _ = logging::init_logger(log_config);

    logging::info("Nexterm", &format!("Starting Nexterm v{}", env!("CARGO_PKG_VERSION")));
    logging::info("Config", &format!("Loaded from: {}", config_manager.path().display()));
    logging::info("AI", &format!("Provider: {:?}, Model: {}", config.ai.provider, config.ai.model));

    // Initialize AI provider
    let ai_provider = match ai::create_ai_provider(&config.ai) {
        Ok(provider) => {
            logging::info("AI", "AI provider initialized successfully");
            provider
        }
        Err(e) => {
            logging::warn("AI", &format!("Failed to initialize AI provider: {}. AI features will be disabled.", e));
            logging::warn("AI", "To enable AI features, configure Ollama or Gemini in your config file");
            // Continue without AI - terminal will still work
            ai::create_ai_provider(&config::settings::AiConfig {
                provider: config::settings::AiProviderType::Ollama,
                api_url: Some("http://localhost:11434".to_string()),
                api_key: None,
                model: "gemma2:2b".to_string(),
                timeout_seconds: 10,
            })?
        }
    };

    // Run the terminal UI
    run_terminal_ui(cli.shell, config_manager, ai_provider).await?;

    Ok(())
}

async fn run_terminal_ui(
    custom_shell: Option<String>,
    config_manager: ConfigManager,
    ai_provider: Arc<dyn ai::AiProvider>,
) -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Initialize PTY
    let pty_manager = terminal::pty::PtyManager::new(custom_shell)?;

    // Run the app
    let res = run_app(&mut terminal, pty_manager, config_manager, ai_provider).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Error: {:?}", err);
    }

    Ok(())
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    mut pty_manager: terminal::pty::PtyManager,
    config_manager: ConfigManager,
    _ai_provider: Arc<dyn ai::AiProvider>,
) -> Result<()> {
    let config = config_manager.get_config();
    let mut output_buffer = String::new();
    let mut input = String::new();
    let mut cursor_pos = 0;
    let mut ai_mode = false;
    let mut show_sidebar = config.ui.show_ai_sidebar;
    let mut ai_response = String::new();

    // Get terminal size for PTY
    let size = terminal.size()?;
    pty_manager.resize(size.height, size.width)?;

    loop {
        // Read from PTY (non-blocking)
        match tokio::time::timeout(
            Duration::from_millis(10),
            pty_manager.read()
        ).await {
            Ok(Ok(bytes)) => {
                if !bytes.is_empty() {
                    let text = String::from_utf8_lossy(&bytes);
                    output_buffer.push_str(&text);

                    // Keep buffer size reasonable (last 50000 chars)
                    if output_buffer.len() > 50000 {
                        output_buffer = output_buffer.chars().skip(output_buffer.len() - 50000).collect();
                    }
                }
            }
            Ok(Err(_)) => {
                // PTY closed
                break;
            }
            Err(_) => {
                // Timeout - no data available
            }
        }

        // Render UI
        terminal.draw(|f| {
            let size = f.size();

            let chunks = if show_sidebar {
                Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([
                        Constraint::Percentage(70),
                        Constraint::Percentage(30),
                    ])
                    .split(size)
            } else {
                Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(100)])
                    .split(size)
            };

            // Main terminal area
            let main_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Min(1),
                    Constraint::Length(3),
                ])
                .split(chunks[0]);

            // Output area - show last lines that fit
            let output_height = main_chunks[0].height.saturating_sub(2) as usize;
            let output_lines: Vec<&str> = output_buffer.lines().collect();
            let start_line = output_lines.len().saturating_sub(output_height);
            let visible_lines: Vec<Line> = output_lines[start_line..]
                .iter()
                .map(|line| Line::from(line.to_string()))
                .collect();

            let output = Paragraph::new(visible_lines)
                .block(Block::default()
                    .borders(Borders::ALL)
                    .title(format!("Nexterm v{} - Ctrl+B: toggle AI | Ctrl+D: exit", env!("CARGO_PKG_VERSION"))))
                .style(Style::default().fg(Color::White));

            f.render_widget(output, main_chunks[0]);

            // Input area
            let input_prefix = if ai_mode { "ai: " } else { "$ " };
            let input_display = format!("{}{}", input_prefix, input);
            let input_widget = Paragraph::new(input_display.clone())
                .block(Block::default()
                    .borders(Borders::ALL)
                    .title(if ai_mode { "AI Mode (Esc to cancel)" } else { "Input" }))
                .style(if ai_mode {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default().fg(Color::Green)
                });

            f.render_widget(input_widget, main_chunks[1]);

            // Set cursor position
            let cursor_x = main_chunks[1].x + input_prefix.len() as u16 + 1 + cursor_pos as u16;
            let cursor_y = main_chunks[1].y + 1;
            f.set_cursor(cursor_x, cursor_y);

            // AI Sidebar
            if show_sidebar && chunks.len() > 1 {
                let sidebar_text = if ai_response.is_empty() {
                    vec![
                        Line::from("AI Assistant"),
                        Line::from(""),
                        Line::from("Features:"),
                        Line::from("• Type 'ai:' + natural language"),
                        Line::from("• Ctrl+E: Explain command"),
                        Line::from("• Ctrl+B: Toggle sidebar"),
                        Line::from(""),
                        Line::from("Powered by:"),
                        Line::from(format!("  {}", config.ai.model)),
                    ]
                } else {
                    ai_response.lines()
                        .map(|line| Line::from(line.to_string()))
                        .collect()
                };

                let sidebar = Paragraph::new(sidebar_text)
                    .block(Block::default()
                        .borders(Borders::ALL)
                        .title("AI Assistant"))
                    .style(Style::default().fg(Color::Cyan))
                    .wrap(ratatui::widgets::Wrap { trim: true });

                f.render_widget(sidebar, chunks[1]);
            }
        })?;

        // Handle input
        if event::poll(Duration::from_millis(10))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        // Send EOF to shell
                        pty_manager.write(&[4]).await?; // Ctrl+D
                        sleep(Duration::from_millis(100)).await;
                        break;
                    }
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        // Send SIGINT
                        pty_manager.send_signal(terminal::pty::Signal::Interrupt)?;
                        input.clear();
                        cursor_pos = 0;
                    }
                    KeyCode::Char('z') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        // Send SIGTSTP
                        pty_manager.send_signal(terminal::pty::Signal::Suspend)?;
                    }
                    KeyCode::Char('b') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        // Toggle sidebar
                        show_sidebar = !show_sidebar;
                    }
                    KeyCode::Char('e') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        // Explain command (AI feature)
                        if !input.is_empty() && config.features.command_explanation {
                            ai_response = format!("Explaining: {}\n\n(AI explanation would appear here)", input);
                            show_sidebar = true;
                        }
                    }
                    KeyCode::Esc => {
                        if ai_mode {
                            ai_mode = false;
                            input.clear();
                            cursor_pos = 0;
                        }
                    }
                    KeyCode::Char(c) => {
                        input.insert(cursor_pos, c);
                        cursor_pos += 1;

                        // Check for "ai:" prefix
                        if input.starts_with("ai:") && !ai_mode {
                            ai_mode = true;
                            input = input.strip_prefix("ai:").unwrap().trim_start().to_string();
                            cursor_pos = input.len();
                        }
                    }
                    KeyCode::Backspace => {
                        if cursor_pos > 0 {
                            cursor_pos -= 1;
                            input.remove(cursor_pos);
                        }
                    }
                    KeyCode::Delete => {
                        if cursor_pos < input.len() {
                            input.remove(cursor_pos);
                        }
                    }
                    KeyCode::Left => {
                        if cursor_pos > 0 {
                            cursor_pos -= 1;
                        }
                    }
                    KeyCode::Right => {
                        if cursor_pos < input.len() {
                            cursor_pos += 1;
                        }
                    }
                    KeyCode::Home => {
                        cursor_pos = 0;
                    }
                    KeyCode::End => {
                        cursor_pos = input.len();
                    }
                    KeyCode::Enter => {
                        if ai_mode && config.features.natural_language_commands {
                            // AI mode - translate natural language
                            ai_response = format!("Translating: {}\n\n(AI translation would appear here)\n\nPress Enter to execute or Esc to cancel", input);
                            show_sidebar = true;
                            // In full implementation, would call AI provider here
                            ai_mode = false;
                            input.clear();
                            cursor_pos = 0;
                        } else {
                            // Normal mode - send to shell
                            let cmd = format!("{}\n", input);
                            pty_manager.write(cmd.as_bytes()).await?;
                            input.clear();
                            cursor_pos = 0;
                        }
                    }
                    KeyCode::Up => {
                        // Arrow up - send to shell for history
                        pty_manager.write(b"\x1b[A").await?;
                    }
                    KeyCode::Down => {
                        // Arrow down - send to shell for history
                        pty_manager.write(b"\x1b[B").await?;
                    }
                    KeyCode::Tab => {
                        // Send tab for completion
                        pty_manager.write(b"\t").await?;
                    }
                    _ => {}
                }
            } else if let Event::Resize(width, height) = event::read()? {
                pty_manager.resize(height, width)?;
            }
        }

        // Check if PTY is still alive
        if !pty_manager.is_alive() {
            break;
        }

        sleep(Duration::from_millis(10)).await;
    }

    Ok(())
}
