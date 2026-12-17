#!/bin/bash
# run.sh - Run Moonlight applications using Rush monorepo management
# Managed by Rush, Go runtime coordinated by Rush

cd "$(dirname "$0")"

echo "=== Rush-Managed Moonlight Applications ==="
echo ""

# Ensure Rush is available
if ! command -v rush &> /dev/null; then
    echo "Error: Rush not found. Install: npm install -g @microsoft/rush"
    exit 1
fi

# Build applications using Rush
echo "Building with Rush..."
rush build 2>&1

echo ""

echo "Starting applications..."
case "${1:-all}" in
    1|agent)
        echo "Starting moonlight-agent..."
        go run /Users/harysrifai/web/moonlight-mon/agent/agent.go
        ;;
    2|hub)
        echo "Starting moonlight-hub..."
        go run /Users/harysrifai/web/moonlight-mon/hub/hub.go
        ;;
    all|*)
        echo "Starting both applications..."
        (go run /Users/harysrifai/web/moonlight-mon/agent/agent.go) &
        AGENT_PID=$!
        (go run /Users/harysrifai/web/moonlight-mon/hub/hub.go) &
        HUB_PID=$!
        echo "Agent PID: $AGENT_PID"
        echo "Hub PID: $HUB_PID"
        echo "Press Ctrl+C to stop..."
        wait
        ;;
esac
