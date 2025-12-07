# Nexterm Troubleshooting Guide

This guide helps you diagnose and fix common issues with Nexterm.

## Table of Contents

- [Installation Issues](#installation-issues)
- [AI Provider Issues](#ai-provider-issues)
- [Configuration Issues](#configuration-issues)
- [Performance Issues](#performance-issues)
- [Display Issues](#display-issues)
- [Keybinding Issues](#keybinding-issues)
- [Debug Mode](#debug-mode)
- [Getting Help](#getting-help)

## Installation Issues

### Build Fails with Rust Version Error

**Problem**: `cargo build` fails with version requirement error

**Solution**:
```bash
# Update Rust to latest stable
rustup update stable

# Verify version (should be 1.70+)
rustc --version
```

### Missing Dependencies on Linux

**Problem**: Build fails with missing system libraries

**Solution**:
```bash
# Ubuntu/Debian
sudo apt-get install build-essential pkg-config libssl-dev

# Fedora/RHEL
sudo dnf install gcc pkg-config openssl-devel

# Arch
sudo pacman -S base-devel openssl
```

### Permission Denied When Installing

**Problem**: `cargo install` fails with permission error

**Solution**:
```bash
# Don't use sudo with cargo
# Instead, ensure ~/.cargo/bin is in your PATH
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc

# Then install without sudo
cargo install --path .
```

## AI Provider Issues

### Ollama Connection Failed

**Problem**: "Failed to connect to Ollama" error

**Diagnosis**:
```bash
# Check if Ollama is running
curl http://localhost:11434/api/tags

# Check Ollama service status
ps aux | grep ollama
```

**Solutions**:

1. **Start Ollama**:
```bash
ollama serve
```

2. **Verify URL in config**:
```toml
[ai]
provider = "ollama"
ollama_url = "http://localhost:11434"  # Check this matches your setup
```

3. **Check firewall**:
```bash
# Allow Ollama port
sudo ufw allow 11434
```

### Ollama Model Not Found

**Problem**: "Model not found" error

**Solution**:
```bash
# List available models
ollama list

# Pull the model specified in your config
ollama pull gemma2:2b

# Or pull a different model
ollama pull codellama
```

### Gemini API Key Invalid

**Problem**: "Invalid API key" or "Unauthorized" error

**Solutions**:

1. **Verify API key**:
   - Go to [Google AI Studio](https://makersuite.google.com/app/apikey)
   - Generate a new key if needed
   - Copy the entire key (no spaces)

2. **Update config**:
```toml
[ai]
provider = "gemini"
gemini_api_key = "your-complete-api-key-here"
```

3. **Check for typos**:
   - API keys are case-sensitive
   - Ensure no extra spaces or newlines
   - Verify quotes are properly closed

### Gemini Rate Limit Exceeded

**Problem**: "Rate limit exceeded" or "429 Too Many Requests"

**Solutions**:

1. **Increase debounce delay**:
```toml
[features]
autocomplete_debounce_ms = 1000  # Increase from 300
```

2. **Disable some features temporarily**:
```toml
[features]
autocomplete = false  # Most frequent API calls
error_explanation = true
```

3. **Increase cache TTL**:
```toml
[ai]
cache_ttl_seconds = 300  # Cache responses longer
```

4. **Wait and retry**: Rate limits usually reset after a few minutes

### AI Requests Timeout

**Problem**: "Request timeout" errors

**Solutions**:

1. **Increase timeout**:
```toml
[ai]
timeout_seconds = 30  # Increase from 10
```

2. **Check network connection**:
```bash
# Test connectivity
ping google.com

# Test Gemini API
curl https://generativelanguage.googleapis.com/v1/models
```

3. **Try a different model**:
```toml
[ai]
model = "gemma2:2b"  # Try a smaller/faster model
```

### AI Features Not Working

**Problem**: AI features don't respond or show errors

**Diagnosis**:
```bash
# Enable debug mode
# Edit config.toml:
[logging]
debug_mode = true
log_file = "~/.config/nexterm/debug.log"

# Run Nexterm and check logs
tail -f ~/.config/nexterm/debug.log
```

**Common causes**:
- AI provider not configured
- Network connectivity issues
- Feature disabled in config
- Sensitive directory blocking AI

## Configuration Issues

### Config File Not Found

**Problem**: Nexterm can't find configuration file

**Solutions**:

1. **Check default location**:
```bash
# Linux/macOS
ls -la ~/.config/nexterm/config.toml

# Windows
dir %APPDATA%\nexterm\config.toml
```

2. **Create config directory**:
```bash
mkdir -p ~/.config/nexterm
```

3. **Let Nexterm create default**:
```bash
# Just run Nexterm, it will create the config
nexterm
```

4. **Use custom location**:
```bash
nexterm --config /path/to/config.toml
```

### Invalid TOML Syntax

**Problem**: "Failed to parse config" with line number

**Solutions**:

1. **Validate TOML**:
   - Copy config content to [toml-lint.com](https://www.toml-lint.com/)
   - Fix reported errors

2. **Common TOML mistakes**:
```toml
# ❌ Wrong - missing quotes
theme = dracula

# ✅ Correct
theme = "dracula"

# ❌ Wrong - unclosed string
api_key = "abc123

# ✅ Correct
api_key = "abc123"

# ❌ Wrong - invalid escape
path = "C:\Users\name"

# ✅ Correct
path = "C:\\Users\\name"
# Or use raw string
path = 'C:\Users\name'
```

3. **Regenerate default config**:
```bash
# Backup current config
mv ~/.config/nexterm/config.toml ~/.config/nexterm/config.toml.backup

# Let Nexterm create new default
nexterm

# Merge your changes back
```

### Config Changes Not Applied

**Problem**: Modified config doesn't take effect

**Solutions**:

1. **Check for syntax errors**: Invalid config falls back to defaults

2. **Restart Nexterm**: Some changes require restart

3. **Verify file location**: Ensure you're editing the right file
```bash
# Check which config Nexterm is using
nexterm --help  # Shows config path in output
```

4. **Check file permissions**:
```bash
chmod 644 ~/.config/nexterm/config.toml
```

## Performance Issues

### Nexterm Feels Slow/Laggy

**Diagnosis**:
```bash
# Check CPU usage
top -p $(pgrep nexterm)

# Check if AI provider is slow
time curl http://localhost:11434/api/generate -d '{"model":"gemma2:2b","prompt":"test"}'
```

**Solutions**:

1. **Reduce AI features**:
```toml
[features]
autocomplete = false  # Most performance-intensive
error_explanation = true
```

2. **Increase debounce**:
```toml
[features]
autocomplete_debounce_ms = 500  # Reduce API calls
```

3. **Reduce frame rate**:
```toml
[ui]
target_fps = 30  # Lower if needed
```

4. **Use faster AI model**:
```toml
[ai]
model = "gemma2:2b"  # Smaller models are faster
```

5. **Increase cache TTL**:
```toml
[ai]
cache_ttl_seconds = 120  # Cache responses longer
```

### High Memory Usage

**Problem**: Nexterm uses excessive memory

**Solutions**:

1. **Reduce history size**:
```toml
[history]
max_size = 1000  # Reduce from 10000
```

2. **Clear cache**: Restart Nexterm to clear in-memory cache

3. **Check for memory leaks**: Report issue with debug logs

### Autocomplete Too Slow

**Problem**: Autocomplete suggestions take too long

**Solutions**:

1. **Increase debounce**:
```toml
[features]
autocomplete_debounce_ms = 500
```

2. **Reduce context size**:
```toml
[history]
context_size = 3  # Send fewer commands to AI
```

3. **Use local AI**:
```toml
[ai]
provider = "ollama"  # Usually faster than cloud
```

## Display Issues

### Colors Look Wrong

**Problem**: ANSI colors not displaying correctly

**Solutions**:

1. **Check terminal support**:
```bash
echo $TERM
# Should be: xterm-256color, screen-256color, etc.
```

2. **Set TERM variable**:
```bash
export TERM=xterm-256color
```

3. **Try different theme**:
```toml
[ui]
theme = "solarized"  # Try different themes
```

4. **Disable syntax highlighting**:
```toml
[ui]
syntax_highlighting = false
```

### Text Rendering Issues

**Problem**: Garbled text, missing characters, or cursor position wrong

**Solutions**:

1.**Check terminal emulator**: Some emulators have better ANSI support
   - Recommended: Alacritty, Kitty, iTerm2, Windows Terminal

2. **Verify font**: Use a monospace font with good Unicode support
   - Recommended: Fira Code, JetBrains Mono, Cascadia Code

3. **Check locale**:
```bash
locale
# Should show UTF-8 encoding
export LC_ALL=en_US.UTF-8
```

### Sidebar Not Visible

**Problem**: AI sidebar doesn't appear

**Solutions**:

1. **Check if hidden**:
```bash
# Press Ctrl+B to toggle
```

2. **Verify config**:
```toml
[ui]
show_sidebar = true
```

3. **Check terminal size**: Sidebar requires minimum width
```bash
# Resize terminal to at least 80 columns
```

### Cursor Position Wrong

**Problem**: Cursor appears in wrong location

**Solutions**:

1. **Resize terminal**: Sometimes fixes cursor sync issues

2. **Check ANSI parsing**: Report issue with example command

3. **Restart Nexterm**: Clears terminal state

## Keybinding Issues

### Keybinding Not Working

**Problem**: Custom keybinding doesn't trigger action

**Solutions**:

1. **Check for conflicts**:
```bash
# Look for error on startup
nexterm 2>&1 | grep -i conflict
```

2. **Verify syntax**:
```toml
[keybindings]
# ❌ Wrong
toggle_sidebar = "ctrl+b"

# ✅ Correct
toggle_sidebar = "Ctrl+B"
```

3. **Check terminal emulator**: Some emulators intercept certain keys

4. **Try different key**:
```toml
[keybindings]
toggle_sidebar = "F2"  # Function keys usually work
```

### Ctrl+C Doesn't Work

**Problem**: Can't interrupt running processes

**Solution**: This is a reserved keybinding and cannot be changed. If it's not working:

1. **Check if process is ignoring SIGINT**
2. **Try Ctrl+Z to suspend instead**
3. **Use `kill` command from another terminal**

## Debug Mode

### Enabling Debug Mode

Edit your config:
```toml
[logging]
debug_mode = true
log_file = "~/.config/nexterm/debug.log"
min_level = "debug"
```

### Reading Debug Logs

```bash
# Watch logs in real-time
tail -f ~/.config/nexterm/debug.log

# Search for errors
grep -i error ~/.config/nexterm/debug.log

# Search for specific component
grep "ai::" ~/.config/nexterm/debug.log
```

### Common Log Patterns

**AI Request**:
```
DEBUG ai::features: Sending request to AI provider
DEBUG ai::ollama: POST http://localhost:11434/api/generate
```

**Configuration**:
```
INFO config: Loaded configuration from ~/.config/nexterm/config.toml
WARN config: Invalid setting 'theme', using default
```

**Errors**:
```
ERROR ai::ollama: Request timeout after 10s
ERROR terminal::pty: Child process terminated unexpectedly
```

## Common Error Messages

### "Failed to create PTY"

**Cause**: Permission or system resource issue

**Solution**:
```bash
# Check system limits
ulimit -a

# Increase if needed
ulimit -n 4096
```

### "Failed to detect shell"

**Cause**: Shell detection failed

**Solution**:
```bash
# Specify shell explicitly
nexterm --shell /bin/bash

# Or in config
[terminal]
default_shell = "/bin/bash"
```

### "Sensitive directory detected"

**Cause**: AI features disabled in current directory

**Solution**: This is intentional for security. Either:
1. Change to a different directory
2. Remove directory from sensitive list in config

### "Command blacklisted"

**Cause**: Command is in security blacklist

**Solution**: This is intentional for security. Either:
1. Use a different command
2. Remove from blacklist if you trust it

## Getting Help

### Before Asking for Help

1. **Check this guide**: Most issues are covered here
2. **Enable debug mode**: Collect logs
3. **Try minimal config**: Test with default settings
4. **Update Nexterm**: Ensure you're on latest version

### Information to Include

When reporting issues, include:

1. **Nexterm version**: `nexterm --version`
2. **Operating system**: `uname -a` (Linux/macOS) or `ver` (Windows)
3. **Rust version**: `rustc --version`
4. **Config file**: Sanitize sensitive data
5. **Debug logs**: Last 50 lines from debug.log
6. **Steps to reproduce**: Exact commands that trigger issue
7. **Expected vs actual behavior**

### Where to Get Help

- **GitHub Issues**: [github.com/yourusername/nexterm/issues](https://github.com/yourusername/nexterm/issues)
- **Discussions**: [github.com/yourusername/nexterm/discussions](https://github.com/yourusername/nexterm/discussions)
- **Documentation**: [github.com/yourusername/nexterm/wiki](https://github.com/yourusername/nexterm/wiki)

### Reporting Bugs

Use this template:

```markdown
**Nexterm Version**: 0.1.0
**OS**: Ubuntu 22.04
**Rust Version**: 1.75.0

**Description**:
Brief description of the issue

**Steps to Reproduce**:
1. Start nexterm
2. Type command: ...
3. Press Ctrl+E
4. Error appears

**Expected Behavior**:
What should happen

**Actual Behavior**:
What actually happens

**Debug Logs**:
```
[paste relevant logs here]
```

**Config** (sanitized):
```toml
[paste config here]
```
```

## Emergency Recovery

### Nexterm Won't Start

1. **Backup config**:
```bash
cp ~/.config/nexterm/config.toml ~/.config/nexterm/config.toml.backup
```

2. **Delete config**:
```bash
rm ~/.config/nexterm/config.toml
```

3. **Start with defaults**:
```bash
nexterm
```

4. **Gradually restore settings**: Add back one section at a time

### Complete Reset

```bash
# Backup everything
cp -r ~/.config/nexterm ~/.config/nexterm.backup

# Remove all Nexterm data
rm -rf ~/.config/nexterm

# Start fresh
nexterm
```

### Rollback to Previous Version

```bash
# If you have the old binary
cp /path/to/old/nexterm ~/.cargo/bin/nexterm

# Or rebuild from git
git checkout v0.1.0
cargo install --path .
```
