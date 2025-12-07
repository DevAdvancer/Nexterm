# Nexterm Keybindings Reference

Complete guide to keyboard shortcuts and keybindings in Nexterm.

## Default Keybindings

### AI Features

| Keybinding | Action | Description |
|------------|--------|-------------|
| `Ctrl+Space` | Trigger AI Assist | Enter natural language mode to translate commands |
| `Ctrl+E` | Explain Command | Get AI explanation of current command |
| `Ctrl+B` | Toggle Sidebar | Show/hide the AI assistance sidebar |
| `Tab` | Accept Suggestion | Accept autocomplete suggestion |
| `Esc` | Cancel/Reject | Cancel AI mode or reject suggestion |

### Terminal Control

| Keybinding | Action | Description |
|------------|--------|-------------|
| `Ctrl+C` | Send SIGINT | Interrupt running process |
| `Ctrl+Z` | Send SIGTSTP | Suspend running process |
| `Ctrl+D` | Send EOF | End of file / Exit shell |
| `Enter` | Execute | Execute current command |

### Navigation

| Keybinding | Action | Description |
|------------|--------|-------------|
| `Up` / `Down` | History Navigation | Navigate through command history |
| `Left` / `Right` | Cursor Movement | Move cursor in command line |
| `Home` | Line Start | Move cursor to beginning of line |
| `End` | Line End | Move cursor to end of line |
| `Ctrl+A` | Line Start | Alternative to Home |
| `Ctrl+E` | Line End | Alternative to End |

### Editing

| Keybinding | Action | Description |
|------------|--------|-------------|
| `Backspace` | Delete Backward | Delete character before cursor |
| `Delete` | Delete Forward | Delete character at cursor |
| `Ctrl+W` | Delete Word | Delete word before cursor |
| `Ctrl+U` | Clear Line | Clear entire line |
| `Ctrl+K` | Kill to End | Delete from cursor to end of line |

### Confirmation Mode

When confirming AI-translated commands or dangerous operations:

| Keybinding | Action | Description |
|------------|--------|-------------|
| `y` / `Y` | Accept | Confirm and execute |
| `n` / `N` | Reject | Cancel operation |
| `Enter` | Accept | Alternative to 'y' |
| `Esc` | Reject | Alternative to 'n' |

## Customizing Keybindings

### Configuration File

Edit your `config.toml` file to customize keybindings:

```toml
[keybindings]
toggle_sidebar = "Ctrl+B"
trigger_ai_assist = "Ctrl+Space"
explain_command = "Ctrl+E"
accept_suggestion = "Tab"
reject_suggestion = "Esc"
```

### Keybinding Format

Keybindings use the format: `[Modifier+]Key`

#### Modifiers

- `Ctrl` - Control key
- `Alt` - Alt/Option key (⌥ on macOS)
- `Shift` - Shift key

Multiple modifiers can be combined:
- `Ctrl+Shift+T`
- `Alt+Ctrl+Space`

#### Keys

**Letter Keys**: `A-Z` (case-insensitive in config)

**Number Keys**: `0-9`

**Function Keys**: `F1` through `F12`

**Special Keys**:
- `Space`
- `Tab`
- `Enter`
- `Esc`
- `Backspace`
- `Delete`

**Arrow Keys**:
- `Up`
- `Down`
- `Left`
- `Right`

**Navigation Keys**:
- `Home`
- `End`
- `PageUp`
- `PageDown`

**Punctuation**: Most punctuation keys are supported
- `Minus` (-)
- `Equal` (=)
- `LeftBracket` ([)
- `RightBracket` (])
- etc.

### Example Configurations

#### Vim-Style Keybindings

```toml
[keybindings]
toggle_sidebar = "Ctrl+B"
trigger_ai_assist = "Ctrl+Space"
explain_command = "Shift+K"  # Like Vim's help
accept_suggestion = "Ctrl+Y"
reject_suggestion = "Ctrl+N"
```

#### Emacs-Style Keybindings

```toml
[keybindings]
toggle_sidebar = "Ctrl+X+B"
trigger_ai_assist = "Alt+X"
explain_command = "Ctrl+H+F"
accept_suggestion = "Tab"
reject_suggestion = "Ctrl+G"
```

#### Custom Function Keys

```toml
[keybindings]
toggle_sidebar = "F2"
trigger_ai_assist = "F3"
explain_command = "F4"
accept_suggestion = "Tab"
reject_suggestion = "Esc"
```

## Keybinding Conflicts

### Detecting Conflicts

Nexterm automatically detects keybinding conflicts on startup. If conflicts are found, you'll see an error message:

```
Error: Keybinding conflicts detected:
  - Ctrl+E is bound to both 'explain_command' and 'custom_action'
```

### Resolving Conflicts

1. Edit your config file
2. Change one of the conflicting keybindings
3. Restart Nexterm or wait for hot-reload

### Common Conflicts to Avoid

**Shell Built-ins**:
- `Ctrl+C` - Reserved for SIGINT
- `Ctrl+Z` - Reserved for SIGTSTP
- `Ctrl+D` - Reserved for EOF
- `Ctrl+L` - Often used for clear screen

**Terminal Emulator**:
- `Ctrl+Shift+C` - Often used for copy
- `Ctrl+Shift+V` - Often used for paste
- `Ctrl+Shift+T` - Often used for new tab

**Recommendation**: Use `Ctrl+Space`, `Ctrl+B`, `Alt+` combinations, or function keys for custom bindings.

## Platform-Specific Considerations

### macOS

- `Ctrl` works as expected
- `Alt` is the Option key (⌥)
- `Cmd` key is not currently supported (use `Ctrl` instead)

### Linux

- All modifiers work as expected
- Some desktop environments may intercept certain keybindings
- Check your DE settings if keybindings don't work

### Windows

- All modifiers work as expected
- Some terminal emulators may intercept certain keybindings
- Windows Terminal has its own keybindings that may conflict

## Keybinding Best Practices

1. **Avoid shell conflicts**: Don't override `Ctrl+C`, `Ctrl+Z`, `Ctrl+D`
2. **Use function keys**: F1-F12 are usually safe choices
3. **Prefer Ctrl over Alt**: More consistent across platforms
4. **Document your changes**: Add comments in config file
5. **Test incrementally**: Change one binding at a time
6. **Keep backups**: Save your working config before changes

## Troubleshooting

### Keybinding Not Working

1. **Check for conflicts**: Look for error messages on startup
2. **Verify syntax**: Ensure proper capitalization and format
3. **Test in isolation**: Temporarily remove other custom bindings
4. **Check terminal emulator**: Some emulators intercept certain keys
5. **Enable debug mode**: Check logs for keybinding events

### Invalid Keybinding Syntax

If Nexterm reports invalid syntax:

```toml
# ❌ Wrong
toggle_sidebar = "ctrl+b"  # lowercase modifier
trigger_ai_assist = "Control+Space"  # wrong modifier name

# ✅ Correct
toggle_sidebar = "Ctrl+B"
trigger_ai_assist = "Ctrl+Space"
```

### Keybinding Ignored

If a keybinding is silently ignored:

1. Check if it conflicts with shell built-ins
2. Verify the key name is correct
3. Ensure the modifier is supported
4. Try a different key combination

## Advanced Keybinding Scenarios

### Multiple Modifiers

```toml
[keybindings]
# Ctrl+Shift+E for explain
explain_command = "Ctrl+Shift+E"

# Alt+Ctrl+Space for AI assist
trigger_ai_assist = "Alt+Ctrl+Space"
```

### Function Key Combinations

```toml
[keybindings]
# Shift+F1 for help
explain_command = "Shift+F1"

# Ctrl+F2 for sidebar
toggle_sidebar = "Ctrl+F2"
```

### Fallback Behavior

If a keybinding is invalid, Nexterm falls back to defaults:

```toml
[keybindings]
toggle_sidebar = "InvalidKey"  # Falls back to Ctrl+B
```

You'll see a warning in the logs:
```
WARN: Invalid keybinding 'InvalidKey' for toggle_sidebar, using default 'Ctrl+B'
```

## Quick Reference Card

Print this for easy reference:

```
┌─────────────────────────────────────────────────────────┐
│              NEXTERM KEYBINDINGS                        │
├─────────────────────────────────────────────────────────┤
│ AI FEATURES                                             │
│  Ctrl+Space    Natural language mode                    │
│  Ctrl+E        Explain command                          │
│  Ctrl+B        Toggle sidebar                           │
│  Tab           Accept suggestion                        │
│  Esc           Cancel/Reject                            │
├─────────────────────────────────────────────────────────┤
│ TERMINAL CONTROL                                        │
│  Ctrl+C        Interrupt (SIGINT)                       │
│  Ctrl+Z        Suspend (SIGTSTP)                        │
│  Ctrl+D        EOF / Exit                               │
│  Enter         Execute command                          │
├─────────────────────────────────────────────────────────┤
│ NAVIGATION                                              │
│  ↑/↓           History navigation                       │
│  ←/→           Cursor movement                          │
│  Home/End      Line start/end                           │
│  Ctrl+A/E      Line start/end (alt)                     │
├─────────────────────────────────────────────────────────┤
│ EDITING                                                 │
│  Backspace     Delete backward                          │
│  Delete        Delete forward                           │
│  Ctrl+W        Delete word                              │
│  Ctrl+U        Clear line                               │
│  Ctrl+K        Kill to end                              │
└─────────────────────────────────────────────────────────┘
```

## Future Enhancements

Planned keybinding features:

- [ ] Key sequences (e.g., `Ctrl+X Ctrl+S`)
- [ ] Context-sensitive bindings
- [ ] Mouse gesture support
- [ ] Keybinding profiles
- [ ] Import/export keybinding sets
