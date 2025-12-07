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
    let cli = Cli::parse();

    let config_manager = if let Some(config_path) = cli.config {
        ConfigManager::load_from_path(config_path)?
    } else {
        ConfigManager::load()?
    };

    let config = config_manager.get_config();

    let log_config = logging::LoggerConfig {
        debug_mode: false,
        log_file: None,
        min_level: logging::LogLevel::Info,
    };
    let _ = logging::init_logger(log_config);

    let ai_provider = match ai::create_ai_provider(&config.ai) {
Ok(provider) => provider,
        Err(_) => {
            ai::create_ai_provider(&config::settings::AiConfig {
                provider: config::settings::AiProviderType::Ollama,
                api_url: Some("http://localhost:11434".to_string()),
                api_key: None,
                model: "gemma2:2b".to_string(),
                timeout_seconds: 10,
            })?
        }
    };

    run_terminal_ui(cli.shell, config_manager, ai_provider).await?;

    Ok(())
}

async fn run_terminal_ui(
    custom_shell: Option<String>,
    config_manager: ConfigManager,
    ai_provider: Arc<dyn ai::AiProvider>,
) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.show_cursor()?;

    let pty_manager = terminal::pty::PtyManager::new(custom_shell)?;

    let res = run_app(&mut terminal, pty_manager, config_manager, ai_provider).await;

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
    let mut show_sidebar = config.ui.show_ai_sidebar;
    let mut ai_response = String::new();

    let size = terminal.size()?;
    pty_manager.resize(size.height, size.width)?;

    // Create terminal renderer for proper ANSI handling
    let mut renderer = terminal::renderer::TerminalRenderer::new(size.height, size.width);

    // Give the shell a moment to start and send its prompt
    sleep(Duration::from_millis(100)).await;

    loop {
        // Handle keyboard input FIRST (most important for responsiveness)
        while event::poll(Duration::from_millis(0))? {
            if let Event::Key(key) = event::read()? {
                // Handle special shortcuts
                match (key.code, key.modifiers) {
                    (KeyCode::Char('d'), KeyModifiers::CONTROL) => {
                        pty_manager.write(&[4]).await?; // EOF
                        sleep(Duration::from_millis(100)).await;
                        break;
                    }
                    (KeyCode::Char('b'), KeyModifiers::CONTROL) => {
                        show_sidebar = !show_sidebar;
                    }
                    (KeyCode::Char('e'), KeyModifiers::CONTROL) => {
                        ai_response = "Command explanation feature\n\n(AI integration in progress)".to_string();
                        show_sidebar = true;
                    }
                    (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                        pty_manager.send_signal(terminal::pty::Signal::Interrupt)?;
                    }
                    (KeyCode::Char('z'), KeyModifiers::CONTROL) => {
                        pty_manager.send_signal(terminal::pty::Signal::Suspend)?;
                    }
                    // Pass all other keys directly to PTY
                    (KeyCode::Char(c), KeyModifiers::NONE) | (KeyCode::Char(c), KeyModifiers::SHIFT) => {
                        pty_manager.write(&[c as u8]).await?;
                    }
                    (KeyCode::Enter, _) => {
                        pty_manager.write(b"\n").await?;
                    }
                    (KeyCode::Backspace, _) => {
                        pty_manager.write(&[127]).await?; // DEL
                    }
                    (KeyCode::Tab, _) => {
                        pty_manager.write(b"\t").await?;
                    }
                    (KeyCode::Up, _) => {
                        pty_manager.write(b"\x1b[A").await?;
                    }
                    (KeyCode::Down, _) => {
                        pty_manager.write(b"\x1b[B").await?;
                    }
                    (KeyCode::Left, _) => {
                        pty_manager.write(b"\x1b[D").await?;
                    }
                    (KeyCode::Right, _) => {
                        pty_manager.write(b"\x1b[C").await?;
                    }
                    (KeyCode::Home, _) => {
                        pty_manager.write(b"\x1b[H").await?;
                    }
                    (KeyCode::End, _) => {
                        pty_manager.write(b"\x1b[F").await?;
                    }
                    (KeyCode::PageUp, _) => {
                        pty_manager.write(b"\x1b[5~").await?;
                    }
                    (KeyCode::PageDown, _) => {
                        pty_manager.write(b"\x1b[6~").await?;
                    }
                    (KeyCode::Delete, _) => {
                        pty_manager.write(b"\x1b[3~").await?;
                    }
                    _ => {}
                }
            } else if let Event::Resize(width, height) = event::read()? {
                pty_manager.resize(height, width)?;
                renderer = terminal::renderer::TerminalRenderer::new(height, width);
            }
        }

        // Read from PTY with short timeout
        match tokio::time::timeout(Duration::from_millis(5), pty_manager.read()).await {
            Ok(Ok(bytes)) => {
                if !bytes.is_empty() {
                    // Process PTY output through the renderer
                    renderer.process_output(&bytes);
                }
            }
            Ok(Err(_)) => break,
            Err(_) => {
                // Timeout is normal - PTY has no data right now
            }
        }

        // Render
        terminal.draw(|f| {
            let size = f.size();

            let chunks = if show_sidebar {
                Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
                    .split(size)
            } else {
                Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(100)])
                    .split(size)
            };

            // Terminal output - use the renderer
            let terminal_area = Block::default()
                .borders(Borders::ALL)
                .title(format!(
                    "Nexterm v{} - Ctrl+B: AI | Ctrl+D: Exit",
                    env!("CARGO_PKG_VERSION")
                ));

            let inner_area = terminal_area.inner(chunks[0]);
            f.render_widget(terminal_area, chunks[0]);

            // Render the terminal content
            renderer.render(inner_area, f.buffer_mut());

            // Position cursor at the terminal's cursor position
            let parser_state = renderer.parser().get_state();
            if parser_state.cursor_x < inner_area.width && parser_state.cursor_y < inner_area.height {
                f.set_cursor(
                    inner_area.x + parser_state.cursor_x,
                    inner_area.y + parser_state.cursor_y,
                );
            }

            // AI Sidebar
            if show_sidebar && chunks.len() > 1 {
                let sidebar_lines = if ai_response.is_empty() {
                    vec![
                        Line::from("🤖 AI Assistant"),
                        Line::from(""),
                        Line::from("Status: Ready"),
                        Line::from(""),
                        Line::from("Features:"),
                        Line::from("• Natural language commands"),
                        Line::from("• Command explanations"),
                        Line::from("• Error analysis"),
                        Line::from(""),
                        Line::from("Model:"),
                        Line::from(format!("  {}", config.ai.model)),
          Line::from(""),
                        Line::from("Shortcuts:"),
                        Line::from("  Ctrl+B: Toggle"),
                        Line::from("  Ctrl+E: Explain"),
                    ]
                } else {
                    ai_response
                        .lines()
                        .map(|line| Line::from(line.to_string()))
                        .collect()
                };

                let sidebar = Paragraph::new(sidebar_lines)
                    .block(Block::default().borders(Borders::ALL).title("AI Assistant"))
                    .style(Style::default().fg(Color::Cyan))
                    .wrap(ratatui::widgets::Wrap { trim: true });

                f.render_widget(sidebar, chunks[1]);
            }
        })?;

        if !pty_manager.is_alive() {
            break;
        }

        sleep(Duration::from_millis(10)).await;
    }

    Ok(())
}
