# Nexterm Testing Guide

## Quick Start

1. **Build the terminal:**
   ```bash
   cargo build --release
   ```

2. **Run Nexterm:**
   ```bash
   ./target/release/nexterm
   ```

3. **You should see:**
   - Your shell prompt (e.g., `user@hostname ~ %`)
   - A border around the terminal
   - Title bar showing "Nexterm v0.1.0"

## Basic Tests

### Test 1: Simple Commands
```bash
echo "Hello, World!"
ls -la
pwd
whoami
```

**Expected:** All commands should execute and display output correctly.

### Test 2: Colors
```bash
ls --color=auto
```

**Expected:** Files and directories should appear in different colors.

### Test 3: Multi-line Output
```bash
cat << EOF
Line 1
Line 2
Line 3
EOF
```

**Expected:** All three lines should display correctly.

### Test 4: Interactive Commands
```bash
python3
>>> print("Hello from Python")
>>> exit()
```

**Expected:** Python REPL should work normally.

### Test 5: Cursor Movement
- Type some text
- Press **Left Arrow** to move cursor back
- Press **Home** to go to start of line
- Press **End** to go to end of line
- Press **Up Arrow** to access command history

**Expected:** Cursor should move correctly, history should work.

### Test 6: Tab Completion
```bash
cd /usr/l[TAB]
```

**Expected:** Should complete to `/usr/local/` or show options.

## Keyboard Shortcuts

### Terminal Control
- **Ctrl+C**: Interrupt current command (SIGINT)
- **Ctrl+Z**: Suspend current command (SIGTSTP)
- **Ctrl+D**: Exit Nexterm

### AI Features
- **Ctrl+B**: Toggle AI sidebar on/off
- **Ctrl+E**: Show AI explanation (placeholder for now)

## AI Sidebar

Press **Ctrl+B** to toggle the AI sidebar. When visible, it shows:
- AI status
- Available features
- Current AI model
- Keyboard shortcuts

## Known Limitations (TUI Version)

1. **Runs inside another terminal**: This is a TUI (Text User Interface), not a native app
2. **No Cmd key support**: macOS Command key doesn't work in TUI mode (use Ctrl instead)
3. **No GPU acceleration**: Text-based rendering only
4. **AI features**: Framework is ready but not fully activated yet

## Troubleshooting

### Nothing appears when I type
- Make sure you built with `cargo build --release`
- Try pressing Enter a few times
- Check that your shell is working: `echo $SHELL`

### Colors don't work
- Your terminal emulator might not support colors
- Try: `export TERM=xterm-256color`

### Terminal is too small
- Resize your terminal window
- Nexterm will automatically adjust

### Can't exit
- Press **Ctrl+D** (sends EOF to shell)
- Or type `exit` and press Enter

## Performance

The terminal should feel responsive with:
- 30 FPS rendering
- Non-blocking I/O
- Efficient ANSI parsing

If you experience lag:
1. Check CPU usage: `top` or `htop`
2. Reduce sidebar width in config
3. Disable AI sidebar with Ctrl+B

## Configuration

Config file location:
```
~/Library/Application Support/nexterm/config.toml
```

You can customize:
- AI provider (Ollama/Gemini)
- UI settings
- Keyboard shortcuts
- Theme colors
- Security settings

See `CONFIGURATION.md` for full details.

## Reporting Issues

If something doesn't work:
1. Note what you were doing
2. Check for error messages
3. Try with a simple command like `echo test`
4. Check the config file for issues

## Success Criteria

✅ Shell prompt appears immediately
✅ Typed characters show up in real-time
✅ Commands execute and show output
✅ Colors and formatting work
✅ Cursor movement works (arrows, Home, End)
✅ Tab completion works
✅ Command history works (Up/Down arrows)
✅ Ctrl+C interrupts commands
✅ Ctrl+D exits cleanly
✅ Ctrl+B toggles sidebar

If all these work, your Nexterm TUI is functioning correctly!
