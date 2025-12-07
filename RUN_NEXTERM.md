# How to Run Nexterm

## Build
```bash
cargo build --release
```

## Run
```bash
./target/release/nexterm
```

## What You Should See

When Nexterm starts, you should see:

```
┌─ Nexterm v0.1.0 - Ctrl+B: AI | Ctrl+D: Exit ─────────────────┐
│                                                                │
│ user@hostname ~ %                                              │
│ █                                                              │
│                                                                │
│                                                                │
│                                                                │
└────────────────────────────────────────────────────────────────┘
```

The `█` represents the cursor where you can type.

## What to Do

1. **Just start typing!** There's no separate input field - you type directly into the terminal
2. The shell prompt (like `user@hostname ~ %`) should appear
3. Your cursor should be visible and blinking
4. Type any command like: `echo "Hello"`
5. Press **Enter** to execute

## If You Don't See the Prompt

The shell might take a moment to start. Try:
1. Wait 1-2 seconds
2. Press **Enter** once or twice
3. The prompt should appear

## Keyboard Shortcuts

- **Type normally**: All keys go directly to the shell
- **Enter**: Execute command
- **Backspace**: Delete character
- **Arrow keys**: Navigate/history
- **Tab**: Auto-complete
- **Ctrl+C**: Interrupt command
- **Ctrl+B**: Toggle AI sidebar
- **Ctrl+D**: Exit Nexterm

## The Key Point

**There is NO separate input field!**

This works exactly like a normal terminal:
- You see the shell prompt
- You type directly where the cursor is
- Everything you type goes to the shell
- The shell shows its output

It's a **passthrough terminal** - your keystrokes go directly to the shell (zsh, bash, etc.) running inside.

## Troubleshooting

### "I don't see anything"
- Wait 2 seconds for shell to start
- Press Enter a few times
- Try typing `ls` and pressing Enter

### "I see a blank screen"
- The shell is running but hasn't shown its prompt yet
- Type `echo test` and press Enter
- You should see "test" appear

### "Nothing happens when I type"
- Make sure you built with `cargo build --release`
- Check that the binary exists: `ls -la ./target/release/nexterm`
- Try running in a different terminal emulator

### "I want to exit"
- Press **Ctrl+D** (sends EOF to shell)
- Or type `exit` and press Enter

## How It Works

```
You type → Nexterm → PTY → Shell (zsh/bash) → Output → Nexterm → You see
```

1. You type characters
2. Nexterm sends them to the PTY
3. PTY forwards to your shell
4. Shell processes and sends output back
5. Nexterm displays the output

It's transparent - like you're typing directly into the shell!
