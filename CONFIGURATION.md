# Nexterm Configuration Guide

This document provides detailed information about all configuration options available in Nexterm.

## Configuration File Location

Nexterm looks for its configuration file in the following locations:

- **Linux/macOS**: `~/.config/nexterm/config.toml`
- **Windows**: `%APPDATA%\nexterm\config.toml`

You can override this with the `--config` flag:

```bash
nexterm --config /path/to/custom/config.toml
```

## Configuration File Format

Nexterm uses TOML format for configuration. If no config file exists, Nexterm will create one with default values and helpful comments.

## Complete Configuration Reference

### AI Provider Configuration

```toml
[ai]
# AI provider to use: "ollama" or "gemini"
provider = "ollama"

# Ollama configuration (when provider = "ollama")
ollama_url = "http://localhost:11434"

# Gemini configuration (when provider = "gemini")
gemini_api_key = ""

# Model to use (provider-specific)
# Ollama examples: "gemma2:2b", "codellama", "mistral"
# Gemini examples: "gemini-pro", "gemini-pro-vision"
model = "gemma2:2b"

# Request timeout in seconds
timeout_seconds = 10

# Response cache TTL in seconds
cache_ttl_seconds = 60
```

### Feature Toggles

```toml
[features]
# Enable natural language command translation (ai: prefix)
natural_language = true

# Enable automatic error explanation when commands fail
error_explanation = true

# Enable context-aware autocomplete suggestions
autocomplete = true

# Enable command explanation (Ctrl+E)
command_explanation = true

# Enable dangerous command detection and warnings
security_warnings = true

# Debounce delay for autocomplete in milliseconds
autocomplete_debounce_ms = 300
```

### UI Configuration

```toml
[ui]
# Theme name: "dracula", "solarized", "monokai"
theme = "dracula"

# Show AI sidebar on startup
show_sidebar = true

# Sidebar width as percentage of terminal width (10-50)
sidebar_width_percent = 30

# Enable syntax highlighting for commands
syntax_highlighting = true

# Target frame rate for terminal rendering
target_fps = 30
```

### Keybindings

```toml
[keybindings]
# Toggle AI sidebar visibility
toggle_sidebar = "Ctrl+B"

# Trigger natural language mode
trigger_ai_assist = "Ctrl+Space"

# Explain current command
explain_command = "Ctrl+E"

# Accept autocomplete suggestion
accept_suggestion = "Tab"

# Reject suggestion or cancel AI mode
reject_suggestion = "Esc"
```

#### Keybinding Format

Keybindings use the format: `[Modifier+]Key`

**Supported Modifiers:**
- `Ctrl` - Control key
- `Alt` - Alt/Option key
- `Shift` - Shift key

**Examples:**
- `Ctrl+Space`
- `Alt+E`
- `Ctrl+Shift+T`
- `F1` (function keys)

**Special Keys:**
- `Space`, `Tab`, `Enter`, `Esc`
- `Up`, `Down`, `Left`, `Right`
- `Home`, `End`, `PageUp`, `PageDown`
- `F1` through `F12`

### Security Configuration

```toml
[security]
# Regex patterns to sanitize from commands before sending to AI
sensitive_patterns = [
    "--password=.*",
    "-p\\s+\\S+",
    "api_key=.*",
    "API_KEY=.*",
    "token=.*",
    "TOKEN=.*",
    "secret=.*",
    "SECRET=.*",
]

# Directories where AI features are completely disabled
# Supports ~ for home directory
sensitive_directories = [
    "~/.ssh",
    "~/.gnupg",
    "~/.aws",
    "/etc",
    "/root",
]

# Commands that are never sent to AI providers
command_blacklist = [
    "sudo",
    "su",
    "passwd",
]

# Environment variables to exclude from AI context
sensitive_env_vars = [
    "AWS_SECRET_ACCESS_KEY",
    "AWS_ACCESS_KEY_ID",
    "GITHUB_TOKEN",
    "API_KEY",
    "PASSWORD",
    "SECRET",
    "TOKEN",
]
```

### History Configuration

```toml
[history]
# Maximum number of commands to store
max_size = 10000

# History file location (supports ~ for home directory)
file_path = "~/.config/nexterm/history"

# Number of recent commands to include in AI context
context_size = 5
```

### Logging Configuration

```toml
[logging]
# Enable debug mode for detailed logging
debug_mode = false

# Log file location (only used when debug_mode = true)
log_file = "~/.config/nexterm/debug.log"

# Minimum log level: "error", "warn", "info", "debug", "trace"
min_level = "info"
```

## Theme Customization

### Built-in Themes

Nexterm includes three built-in themes:

#### Dracula
```toml
[ui]
theme = "dracula"
```
Dark theme with purple and pink accents.

#### Solarized Dark
```toml
[ui]
theme = "solarized"
```
Popular low-contrast dark theme.

#### Monokai
```toml
[ui]
theme = "monokai"
```
Vibrant dark theme with high contrast.

### Custom Themes

To create a custom theme, you'll need to modify the source code in `src/ui/theme.rs`. Future versions will support custom themes in the config file.

## Configuration Examples

### Privacy-Focused Setup (Ollama Only)

```toml
[ai]
provider = "ollama"
ollama_url = "http://localhost:11434"
model = "gemma2:2b"

[features]
natural_language = true
error_explanation = true
autocomplete = true
command_explanation = true
security_warnings = true

[security]
sensitive_patterns = [
    "--password=.*",
    "api_key=.*",
    "token=.*",
]
sensitive_directories = [
    "~/.ssh",
    "~/.gnupg",
    "~/.aws",
    "/etc",
]
command_blacklist = ["sudo", "su"]
```

### Cloud-Based Setup (Gemini)

```toml
[ai]
provider = "gemini"
gemini_api_key = "your-api-key-here"
model = "gemini-pro"
timeout_seconds = 15

[features]
natural_language = true
error_explanation = true
autocomplete = true
command_explanation = true
security_warnings = true
```

### Minimal Setup (AI Features Disabled)

```toml
[ai]
provider = "ollama"
ollama_url = "http://localhost:11434"

[features]
natural_language = false
error_explanation = false
autocomplete = false
command_explanation = false
security_warnings = false

[ui]
theme = "dracula"
show_sidebar = false
syntax_highlighting = true
```

### Performance-Optimized Setup

```toml
[ai]
provider = "ollama"
ollama_url = "http://localhost:11434"
model = "gemma2:2b"
timeout_seconds = 5
cache_ttl_seconds = 120

[features]
natural_language = true
error_explanation = false  # Disable to reduce AI calls
autocomplete = true
autocomplete_debounce_ms = 500  # Increase to reduce AI calls
command_explanation = true
security_warnings = true

[ui]
target_fps = 60
```

## Configuration Validation

Nexterm validates your configuration on startup. If errors are found:

1. **Invalid TOML Syntax**: Error message with line number
2. **Invalid Values**: Warning logged, falls back to defaults
3. **Missing Required Fields**: Uses default values
4. **Conflicting Keybindings**: Error message listing conflicts

### Checking Your Configuration

To validate your config without starting Nexterm:

```bash
# This will parse the config and report any errors
nexterm --config ~/.config/nexterm/config.toml --help
```

## Configuration Hot-Reload

Nexterm supports hot-reloading of configuration changes. Modify your config file and Nexterm will automatically reload it without requiring a restart.

**Note**: Some changes (like AI provider) may require restarting AI features to take effect.

## Environment Variables

Nexterm respects the following environment variables:

- `SHELL`: Default shell to use (can be overridden with `--shell`)
- `HOME`: User home directory for config file resolution
- `XDG_CONFIG_HOME`: Config directory on Linux (defaults to `~/.config`)

## Troubleshooting Configuration Issues

### Config File Not Found

If Nexterm can't find your config file:
1. Check the default location for your OS
2. Verify file permissions (should be readable)
3. Use `--config` flag to specify explicit path

### Invalid TOML Syntax

If you get TOML parsing errors:
1. Check the error message for line number
2. Validate at [toml-lint.com](https://www.toml-lint.com/)
3. Common issues:
   - Missing quotes around strings
   - Unclosed brackets
   - Invalid escape sequences

### Keybinding Conflicts

If keybindings don't work:
1. Check for conflict errors on startup
2. Ensure modifiers are capitalized: `Ctrl`, not `ctrl`
3. Verify key names match supported keys
4. Remove conflicting bindings

### AI Provider Connection Issues

If AI features don't work:
1. Verify provider URL/API key
2. Check network connectivity
3. Ensure provider service is running
4. Check timeout settings
5. Review logs in debug mode

## Best Practices

1. **Start with defaults**: Let Nexterm generate the default config, then modify
2. **Comment your changes**: Add comments to remember why you changed settings
3. **Backup your config**: Keep a copy of your customized config
4. **Test incrementally**: Change one setting at a time to identify issues
5. **Use version control**: Track config changes with git
6. **Enable debug mode**: When troubleshooting, enable debug logging

## Migration Guide

If you're upgrading from an older version of Nexterm:

1. Backup your current config: `cp ~/.config/nexterm/config.toml ~/.config/nexterm/config.toml.backup`
2. Check the changelog for new configuration options
3. Let Nexterm generate a new default config to see new options
4. Merge your customizations into the new format
5. Test thoroughly before deleting the backup
