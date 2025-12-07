#!/bin/bash
# Quick test script for Nexterm

echo "Building Nexterm..."
cargo build --release

if [ $? -eq 0 ]; then
    echo ""
    echo "✅ Build successful!"
    echo ""
    echo "To run Nexterm:"
    echo "  ./target/release/nexterm"
    echo ""
    echo "Keyboard shortcuts:"
    echo "  Ctrl+B: Toggle AI sidebar"
    echo "  Ctrl+E: Explain command"
    echo "  Ctrl+C: Interrupt"
    echo "  Ctrl+D: Exit"
    echo ""
else
    echo "❌ Build failed"
    exit 1
fi
