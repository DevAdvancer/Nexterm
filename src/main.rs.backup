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
    custom_shell: Option<String>,
) -> Result<()> {
    let shell = custom_shell.unwrap_or_else(|| {
        std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string())
    });

    let mut output_buffer = vec![
        format!("Nexterm v{}", env!("CARGO_PKG_VERSION")),
        format!("Shell: {}", shell),
        String::new(),
        "Welcome to Nexterm - AI-Powered Terminal Emulator".to_string(),
        String::new(),
        "AI Features:".to_string(),
        "  • Type 'ai: <command>' for natural language translation".to_string(),
        "  • Press Ctrl+E to explain a command".to_string(),
        "  • Press Ctrl+B to toggle AI sidebar".to_string(),
        String::new(),
        "Note: Full PTY integration is in progress.".to_string(),
        "This demo shows the UI framework is working.".to_string(),
        String::new(),
        "Press 'q' or Ctrl+C to quit.".to_string(),
        String::new(),
    ];

    let mut input = String::new();
    let mut cursor_pos = 0;

    loop {
        terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Min(1),
                    Constraint::Length(3),
                ])
                .split(f.size());

            // Output area
            let output_text: Vec<Line> = output_buffer
                .iter()
                .map(|line| Line::from(line.clone()))
                .collect();

            let output = Paragraph::new(output_text)
                .block(Block::default().borders(Borders::ALL).title("Terminal Output"))
                .style(Style::default().fg(Color::White));

            f.render_widget(output, chunks[0]);

            // Input area
            let input_display = format!("$ {}", input);
            let input_widget = Paragraph::new(input_display.clone())
                .block(Block::default().borders(Borders::ALL).title("Input"))
                .style(Style::default().fg(Color::Green));

            f.render_widget(input_widget, chunks[1]);

            // Set cursor position
            let cursor_x = chunks[1].x + 3 + cursor_pos as u16; // 3 = "$ " + border
            let cursor_y = chunks[1].y + 1; // 1 = border
            f.set_cursor(cursor_x, cursor_y);
        })?;

        // Handle input with timeout
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        break;
                    }
                    KeyCode::Char('q') => {
                        break;
                    }
                    KeyCode::Char(c) => {
                        input.insert(cursor_pos, c);
                        cursor_pos += 1;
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
                        // Process command
                        let cmd = input.clone();
                        output_buffer.push(format!("$ {}", cmd));

                        // Check for AI prefix
                        if cmd.starts_with("ai:") {
                            let nl_text = cmd.strip_prefix("ai:").unwrap().trim();
                            output_buffer.push(format!("  [AI] Translating: {}", nl_text));
                            output_buffer.push("  [AI] (AI provider integration in progress)".to_string());
                        } else if cmd == "help" {
                            output_buffer.push("  Available commands:".to_string());
                            output_buffer.push("    help - Show this help".to_string());
                            output_buffer.push("    clear - Clear screen".to_string());
                            output_buffer.push("    ai: <text> - Natural language command".to_string());
                            output_buffer.push("    q or Ctrl+C - Quit".to_string());
                        } else if cmd == "clear" {
                            output_buffer.clear();
                        } else if !cmd.is_empty() {
                            output_buffer.push(format!("  Command received: {}", cmd));
                            output_buffer.push("  (PTY execution in progress)".to_string());
                        }

                        output_buffer.push(String::new());

                        // Keep buffer size reasonable
                        if output_buffer.len() > 100 {
                            output_buffer.drain(0..20);
                        }

                        input.clear();
                        cursor_pos = 0;
                    }
                    _ => {}
                }
            }
        }

        sleep(Duration::from_millis(10)).await;
    }

    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn test_cli_no_arguments() {
        // Test that CLI can be created with no arguments
        let cli = Cli::try_parse_from(&["nexterm"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert!(cli.config.is_none());
        assert!(cli.shell.is_none());
    }

    #[test]
    fn test_cli_config_flag() {
        // Test --config flag
        let cli = Cli::try_parse_from(&["nexterm", "--config", "/path/to/config.toml"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("/path/to/config.toml")));
        assert!(cli.shell.is_none());
    }

    #[test]
    fn test_cli_config_flag_short() {
        // Test -c flag (short form)
        let cli = Cli::try_parse_from(&["nexterm", "-c", "/path/to/config.toml"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("/path/to/config.toml")));
    }

    #[test]
    fn test_cli_shell_flag() {
        // Test --shell flag
        let cli = Cli::try_parse_from(&["nexterm", "--shell", "/bin/zsh"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert!(cli.config.is_none());
        assert_eq!(cli.shell, Some("/bin/zsh".to_string()));
    }

    #[test]
    fn test_cli_shell_flag_short() {
        // Test -s flag (short form)
        let cli = Cli::try_parse_from(&["nexterm", "-s", "/bin/bash"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert_eq!(cli.shell, Some("/bin/bash".to_string()));
    }

    #[test]
    fn test_cli_both_flags() {
        // Test both --config and --shell flags together
        let cli = Cli::try_parse_from(&[
            "nexterm",
            "--config", "/path/to/config.toml",
            "--shell", "/bin/fish"
        ]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("/path/to/config.toml")));
        assert_eq!(cli.shell, Some("/bin/fish".to_string()));
    }

    #[test]
    fn test_cli_version_flag() {
        // Test --version flag
        let result = Cli::try_parse_from(&["nexterm", "--version"]);
        // Version flag causes early exit, so this will be an error
        assert!(result.is_err());

        let err = result.unwrap_err();
        // Check that it's a display help/version error (not a parsing error)
        assert_eq!(err.kind(), clap::error::ErrorKind::DisplayVersion);
    }

    #[test]
    fn test_cli_help_flag() {
        // Test --help flag
        let result = Cli::try_parse_from(&["nexterm", "--help"]);
        assert!(result.is_err());

        let err = result.unwrap_err();
        // Check that it's a display help error
        assert_eq!(err.kind(), clap::error::ErrorKind::DisplayHelp);
    }

    #[test]
    fn test_cli_invalid_flag() {
        // Test invalid flag
        let result = Cli::try_parse_from(&["nexterm", "--invalid-flag"]);
        assert!(result.is_err());

        let err = result.unwrap_err();
        // Check that it's an unknown argument error
        assert_eq!(err.kind(), clap::error::ErrorKind::UnknownArgument);
    }

    #[test]
    fn test_cli_command_metadata() {
        // Test that command metadata is set correctly
        let cmd = Cli::command();

        assert_eq!(cmd.get_name(), "nexterm");
        assert!(cmd.get_version().is_some());
        assert!(cmd.get_about().is_some());
    }

    #[test]
    fn test_cli_config_flag_requires_value() {
        // Test that --config requires a value
        let result = Cli::try_parse_from(&["nexterm", "--config"]);
        assert!(result.is_err());

        let err = result.unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn test_cli_shell_flag_requires_value() {
        // Test that --shell requires a value
        let result = Cli::try_parse_from(&["nexterm", "--shell"]);
        assert!(result.is_err());

        let err = result.unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn test_cli_config_with_spaces_in_path() {
        // Test config path with spaces
        let cli = Cli::try_parse_from(&["nexterm", "--config", "/path/to/my config.toml"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("/path/to/my config.toml")));
    }

    #[test]
    fn test_cli_shell_with_arguments() {
        // Test shell with arguments (should be treated as a single string)
        let cli = Cli::try_parse_from(&["nexterm", "--shell", "/bin/bash -l"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert_eq!(cli.shell, Some("/bin/bash -l".to_string()));
    }
}
