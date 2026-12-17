#!/bin/bash
# run.sh - Run Moonlight applications using Rust + Rush monorepo management

export PATH=/opt/homebrew/opt/rustup/bin:$PATH
cd "$(dirname "$0")"

echo "=== Rush-Managed Moonlight Applications ==="
echo ""

# Ensure Rush is available
if ! command -v rush &> /dev/null; then
    echo "Error: Rush not found. Install: npm install -g @microsoft/rush"
    exit 1
fi

# Ensure Cargo is available
if ! command -v cargo &> /dev/null; then
    echo "Error: Cargo not found. Install Rust via rustup"
    exit 1
fi

# Build Rust workspace
echo "Building Rust workspace..."
cargo build --workspace 2>&1

echo ""

echo "Starting applications..."
case "${1:-all}" in
    1|agent)
        echo "Starting moonlight-agent..."
        ./target/debug/moonlight-agent
        ;;
    2|hub)
        echo "Starting moonlight-hub..."
        ./target/debug/moonlight-hub
        ;;
    all|*)
        echo "Starting both applications..."
        (./target/debug/moonlight-agent) &
        AGENT_PID=$!
        (./target/debug/moonlight-hub) &
        HUB_PID=$!
        echo "Agent PID: $AGENT_PID"
        echo "Hub PID: $HUB_PID"
        echo "Press Ctrl+C to stop..."
        wait
        ;;
esac
