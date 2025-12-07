# Nexterm

An AI-powered terminal emulator written in Rust that brings intelligent assistance to your command-line workflow.

## Features

- **Full Terminal Emulation**: Complete PTY support with ANSI escape sequence rendering
- **AI-Powered Assistance**: Natural language command translation, error explanations, and context-aware suggestions
- **Dual AI Provider Support**: Choose between local Ollama or cloud-based Google Gemini
- **Smart Command History**: Fuzzy search with frequency and recency ranking
- **Syntax Highlighting**: Real-time command syntax highlighting with error detection
- **Danger Detection**: Warnings for potentially destructive commands
- **Customizable**: Themes, keybindings, and feature toggles
- **Privacy-Focused**: Configurable data sanitization and sensitive directory protection
- **Cross-Platform**: Works on Linux, macOS, and Windows

## Installation

### Prerequisites

- Rust 1.70 or later
- For AI features, either:
  - [Ollama](https://ollama.ai/) running locally (recommended for privacy)
  - Google Gemini API key

### Building from Source

```bash
git clone https://github.com/yourusername/nexterm.git
cd nexterm
cargo build --release
```

The binary will be available at `target/release/nexterm`.

### Installing

```bash
cargo install --path .
```

Or copy the binary to your PATH:

```bash
sudo cp target/release/nexterm /usr/local/bin/
```

## Quick Start

### First Launch

Run Nexterm for the first time:

```bash
nexterm
```

On first launch, Nexterm will create a default configuration file at:
- Linux/macOS: `~/.config/nexterm/config.toml`
- Windows: `%APPDATA%\nexterm\config.toml`

### Basic Usage

Nexterm works like any standard terminal. Type commands and press Enter to execute them.

#### Natural Language Commands

Prefix your command with `ai:` to translate natural language to shell commands:

```bash
ai: find all python files modified in the last week
```

Nexterm will translate this to the appropriate shell command and ask for confirmation before executing.

#### Command Explanation

Press `Ctrl+E` while typing a command to get an AI-powered explanation of what it does.

#### Error Help

When a command fails, Nexterm automatically analyzes the error and suggests fixes in the sidebar.

#### Autocomplete

Start typing a command and Nexterm will provide context-aware suggestions based on your current directory, git status, and command history.

## Configuration

### AI Provider Setup

#### Using Ollama (Local, Privacy-Focused)

1. Install Ollama from [ollama.ai](https://ollama.ai/)
2. Pull a model: `ollama pull gemma2:2b`
3. Edit your config file:

```toml
[ai]
provider = "ollama"
ollama_url = "http://localhost:11434"
model = "gemma2:2b"
```

#### Using Google Gemini (Cloud-Based)

1. Get an API key from [Google AI Studio](https://makersuite.google.com/app/apikey)
2. Edit your config file:

```toml
[ai]
provider = "gemini"
gemini_api_key = "your-api-key-here"
model = "gemini-pro"
```

### Feature Toggles

Enable or disable specific AI features:

```toml
[features]
natural_language = true
error_explanation = true
autocomplete = true
command_explanation = true
security_warnings = true
```

### Keybindings

Customize keybindings in the config file:

```toml
[keybindings]
toggle_sidebar = "Ctrl+B"
trigger_ai_assist = "Ctrl+Space"
explain_command = "Ctrl+E"
accept_suggestion = "Tab"
```

Supported modifiers: `Ctrl`, `Alt`, `Shift`

### Themes

Choose from built-in themes or create your own:

```toml
[ui]
theme = "dracula"  # Options: dracula, solarized, monokai
```

### Security Settings

Configure data sanitization and privacy protection:

```toml
[security]
# Patterns to remove from commands before sending to AI
sensitive_patterns = [
    "--password=.*",
    "api_key=.*",
    "token=.*"
]

# Directories where AI features are disabled
sensitive_directories = [
    "~/.ssh",
    "~/.gnupg",
    "/etc"
]

# Commands that are never sent to AI
command_blacklist = [
    "sudo",
    "su"
]

# Environment variables to exclude from AI context
sensitive_env_vars = [
    "AWS_SECRET_ACCESS_KEY",
    "GITHUB_TOKEN",
    "API_KEY"
]
```

## Command-Line Options

```bash
nexterm [OPTIONS]

OPTIONS:
    -c, --config <PATH>    Use custom config file path
    -s, --shell <SHELL>    Override default shell
    -h, --help             Print help information
    -V, --version          Print version information
```

### Examples

```bash
# Use custom config file
nexterm --config ~/my-nexterm-config.toml

# Use specific shell
nexterm --shell /bin/zsh

# Combine options
nexterm --config ~/config.toml --shell /bin/bash
```

## Keybindings Reference

### Default Keybindings

| Key | Action |
|-----|--------|
| `Ctrl+Space` | Trigger AI natural language mode |
| `Ctrl+E` | Explain current command |
| `Ctrl+B` | Toggle AI sidebar |
| `Tab` | Accept autocomplete suggestion |
| `Ctrl+C` | Send SIGINT to process |
| `Ctrl+Z` | Send SIGTSTP to process |
| `Ctrl+D` | Send EOF |
| `Enter` | Execute command |
| `Esc` | Cancel AI mode |
| `y` / `n` | Confirm/reject in confirmation mode |

### AI Sidebar Navigation

When the sidebar is visible:
- Scroll through long AI responses
- View command translations, explanations, and error analyses
- See danger warnings with risk levels

## AI Features in Detail

### Natural Language Translation

Transform plain English into shell commands:

```bash
ai: compress all log files older than 30 days
# Translates to: find . -name "*.log" -mtime +30 -exec gzip {} \;

ai: show me disk usage sorted by size
# Translates to: du -sh * | sort -h

ai: kill all processes using port 8080
# Translates to: lsof -ti:8080 | xargs kill -9
```

### Error Explanation

When a command fails, Nexterm:
1. Captures the error output and exit code
2. Sends it to the AI for analysis
3. Displays an explanation in the sidebar
4. Suggests a corrected command
5. Allows one-key execution of the fix

### Context-Aware Autocomplete

Nexterm includes in the AI context:
- Current working directory
- Git branch (if in a repository)
- Recent command history
- Environment variables (sanitized)
- Operating system and shell type

### Danger Detection

Nexterm warns you about potentially dangerous commands:

**High-Risk Patterns:**
- `rm -rf` - Recursive deletion
- `chmod 777` - Overly permissive permissions
- `dd` - Direct disk operations
- `mkfs` - Filesystem creation
- `:(){ :|:& };:` - Fork bombs

When detected, Nexterm:
1. Shows a warning indicator
2. Sends the command to AI for risk assessment
3. Displays potential consequences
4. Requires explicit confirmation
5. Suggests safer alternatives when available

## Command History

### Fuzzy Search

Press `Ctrl+R` (or your configured history search key) and type to search:

```bash
# Type: "git com"
# Matches: "git commit -m 'message'", "git commit --amend", etc.
```

### Smart Ranking

History is ranked by:
- **Frequency**: Commands you use often appear first
- **Recency**: Recent commands are prioritized
- **Directory Context**: Commands used in the current directory rank higher

### Persistence

Command history is automatically saved to:
- Linux/macOS: `~/.config/nexterm/history`
- Windows: `%APPDATA%\nexterm\history`

## Troubleshooting

### AI Features Not Working

**Ollama:**
```bash
# Check if Ollama is running
curl http://localhost:11434/api/tags

# Start Ollama if needed
ollama serve
```

**Gemini:**
- Verify your API key is correct
- Check your internet connection
- Ensure you haven't exceeded rate limits

### Configuration Errors

If Nexterm fails to start:
1. Check the error message for line numbers
2. Validate TOML syntax at [toml-lint.com](https://www.toml-lint.com/)
3. Delete config file to regenerate defaults: `rm ~/.config/nexterm/config.toml`

### Performance Issues

If Nexterm feels slow:
1. Increase debounce delay in config: `autocomplete_debounce_ms = 500`
2. Disable unused AI features
3. Reduce cache TTL: `cache_ttl_seconds = 30`
4. Check AI provider response times

### Terminal Display Issues

If ANSI colors or formatting look wrong:
1. Verify your terminal supports 256 colors: `echo $TERM`
2. Try a different theme in config
3. Check if your shell is properly detected: `echo $SHELL`

### Debug Mode

Enable detailed logging:

```toml
[logging]
debug_mode = true
log_file = "~/.config/nexterm/debug.log"
```

Then check the log file for detailed error information.

## Privacy and Security

### Data Sent to AI Providers

Nexterm sends the following to AI providers (when features are enabled):
- Command text (sanitized)
- Error messages
- Current directory path
- Git branch name
- Recent command history (sanitized)
- Non-sensitive environment variables

### Data NOT Sent

- Passwords or API keys (removed by sanitization)
- Commands in sensitive directories
- Blacklisted commands
- Sensitive environment variables
- Command output (unless it's an error message)

### Local-Only Option

For maximum privacy, use Ollama:
- All AI processing happens locally
- No data leaves your machine
- No API keys required
- No rate limits

## Development

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test suite
cargo test --lib
cargo test --test cli_tests

# Run with output
cargo test -- --nocaptured

# Run property-based tests with more iterations
PROPTEST_CASES=1000 cargo test
```

### Project Structure

```
nexterm/
├── src/
│   ├── ai/              # AI provider implementations
│   │   ├── features.rs  # AI feature manager
│   │   ├── gemini.rs    # Google Gemini client
│   │   ├── ollama.rs    # Ollama client
│   │   ├── prompt.rs    # Prompt templates
│   │   └── sanitizer.rs # Data sanitization
│   ├── config/          # Configuration management
│   ├── terminal/        # PTY and ANSI parsing
│   ├── ui/              # TUI components
│   │   ├── flow.rs      # AI workflow controllers
│   │   ├── input.rs     # Input handling
│   │   ├── layout.rs    # Layout management
│   │   ├── syntax.rs    # Syntax highlighting
│   │   ├── theme.rs     # Theme system
│   │   └── widgets.rs   # UI widgets
│   ├── utils/           # Utilities
│   ├── error.rs         # Error types
│   ├── event_loop.rs    # Main event loop
│   └── main.rs          # Entry point
└── tests/               # Integration tests
```

### Contributing

Contributions are welcome! Please:
1. Fork the repository
2. Create a feature branch
3. Add tests for new functionality
4. Ensure all tests pass: `cargo test`
5. Run clippy: `cargo clippy`
6. Format code: `cargo fmt`
7. Submit a pull request

## License

[Your chosen license]

## Acknowledgments

- Built with [ratatui](https://github.com/ratatui-org/ratatui) for the TUI
- Uses [portable-pty](https://github.com/wez/wezterm/tree/main/pty) for terminal emulation
- Powered by [tokio](https://tokio.rs/) for async runtime
- Property-based testing with [proptest](https://github.com/proptest-rs/proptest)

## Support

- Report bugs: [GitHub Issues](https://github.com/yourusername/nexterm/issues)
- Discussions: [GitHub Discussions](https://github.com/yourusername/nexterm/discussions)
- Documentation: [Wiki](https://github.com/yourusername/nexterm/wiki)
