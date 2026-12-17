#!/bin/bash
MOONLIGHT_MON="/Users/harysrifai/web/moonlight-mon"

echo "Go Applications:"
echo "1. moonlight-agent"
echo "2. moonlight-hub"
echo "3. both"

case "$1" in
  1) cd "$MOONLIGHT_MON/agent" && go run agent.go ;;
  2) cd "$MOONLIGHT_MON/hub" && go run hub.go ;;
  all|"")
    cd "$MOONLIGHT_MON/agent" && go run agent.go &
    AGENT=$!
    cd "$MOONLIGHT_MON/hub" && go run hub.go &
    HUB=$!
    echo "Agent PID: $AGENT, Hub PID: $HUB"
    echo "Press Ctrl+C to stop..."
    wait
    ;;
esac
