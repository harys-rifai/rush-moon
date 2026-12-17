#!/bin/bash
# run.sh - Script to run Go applications in the Rush monorepo

# Change to the directory containing the Go apps
cd "$(dirname "$0")"

echo "=== Running Rush-managed Go Applications ==="
echo ""

echo "Available Go applications:"
echo "1. moonlight-agent - Agent monitoring and management"
echo "2. moonlight-hub - Hub coordination service"
echo ""

# Check if we should build first
if [ ! -f "agent/agent.go" ] || [ ! -f "hub/hub.go" ]; then
    echo "Building Go applications with Rush..."
    rush build 2>&1
fi

# Run the applications
case "${1:-all}" in
    1|agent)
        echo "Running moonlight-agent..."
        cd agent
        go run agent.go
        cd ..
        ;;
    2|hub)
        echo "Running moonlight-hub..."
        cd hub
        go run hub.go
        cd ..
        ;;
    all|*)
        echo "Starting both applications..."
        # Start agent in background
        cd agent &
        AGENT_PID=$!
        cd ..
        # Start hub in background
        cd hub &
        HUB_PID=$!
        cd ..
        echo "Agent running with PID: $AGENT_PID"
        echo "Hub running with PID: $HUB_PID"
        echo "Press Ctrl+C to stop..."
        wait
        ;;
esac
