#!/bin/bash
# run.sh - Run Go applications directly from x-moon directory
# Go applications transferred from /moonlight-mon/ to /x-moon/

echo "Go Applications:"
echo "1. moonlight-agent"
echo "2. moonlight-hub"
echo "3. both"

case "$1" in
  1)
    echo "Running moonlight-agent..."
    cd /Users/harysrifai/web/x-moon/agent && go run agent.go
    ;;
  2)
    echo "Running moonlight-hub..."
    cd /Users/harysrifai/web/x-moon/hub && go run hub.go
    ;;
  all|"")
    echo "Starting both applications..."
    # Run agent in background
    (cd /Users/harysrifai/web/x-moon/agent && go run agent.go) &
    AGENT_PID=$!
    # Run hub in background
    (cd /Users/harysrifai/web/x-moon/hub && go run hub.go) &
    HUB_PID=$!
    echo "Agent PID: $AGENT_PID"
    echo "Hub PID: $HUB_PID"
    echo "Press Ctrl+C to stop..."
    wait
    ;;
esac
EOF
chmod +x /Users/harysrifai/web/x-moon/run.sh
echo 'run.sh updated to use /x-moon/ paths directly'
