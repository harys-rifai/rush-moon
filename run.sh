#!/bin/bash
# run.sh - Run Moonlight applications using Rust + Rush monorepo management

cd "$(dirname "$0")"

echo "=== Rush-Managed Moonlight Applications ==="
echo ""

# Ensure Rush is available
if ! command -v rush &> /dev/null; then
    echo "Error: Rush not found. Install: npm install -g @microsoft/rush"
    exit 1
fi

# Build applications using Rust workspace
echo "Building Rust workspace..."
cargo build --workspace 2>&1

echo ""

echo "Starting applications..."
case "${1:-all}" in
    1|agent)
        echo "Starting moonlight-agent..."
        # Run the compiled Rust binary
        ./target/debug/moonlight-agent
        ;;
    2|hub)
        echo "Starting moonlight-hub..."
        # Run the compiled Rust binary
        ./target/debug/moonlight-hub
        ;;
    all|*)
        echo "Starting both applications..."
        # Run agent in background
        (./target/debug/moonlight-agent) &
        AGENT_PID=$!
        # Run hub in background
        (./target/debug/moonlight-hub) &
        HUB_PID=$!
        echo "Agent PID: $AGENT_PID"
        echo "Hub PID: $HUB_PID"
        echo "Press Ctrl+C to stop..."
        wait
        ;;
esac
EOF
chmod +x /Users/harysrifai/web/x-moon/run.sh
echo 'run.sh updated for Rust workspace'
