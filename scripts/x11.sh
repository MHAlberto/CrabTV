#!/bin/bash
# Solo dentro de Xvfb en CI
set -eu
export XDG_SESSION_TYPE=x11
export XDG_DATA_HOME="$RUNNER_TEMP/data"
export CRABTV_IP=disabled
mkdir -p "$XDG_CONFIG_HOME/crabtv"
echo '[{"id":"test","name":"Local","url":"https://127.0.0.1:1/"}]' > "$XDG_CONFIG_HOME/crabtv/apps.json"
openbox &
wm=$!
crabtv start &
server=$!
trap 'kill -INT "$server" 2>/dev/null || true; kill "$wm" 2>/dev/null || true' EXIT
for attempt in {1..60}; do
  if xdotool search --onlyvisible --name CrabTV windowactivate; then break; fi
  sleep 0.5
done
sleep 1
xdotool getactivewindow getwindowname | grep CrabTV
timeout 35 node scripts/x11.mjs
curl -fsS http://127.0.0.1:8080/health
kill -INT "$server"
wait "$server"
trap - EXIT
kill "$wm"
