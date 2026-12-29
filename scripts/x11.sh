#!/bin/bash
# Solo dentro de Xvfb en CI
set -eu
export XDG_SESSION_TYPE=x11
export XDG_DATA_HOME="$RUNNER_TEMP/data"
export CRABTV_IP=disabled
openbox &
wm=$!
crabtv start &
server=$!
trap 'kill -INT "$server" 2>/dev/null || true; kill "$wm" 2>/dev/null || true' EXIT
timeout 25 xdotool search --sync --onlyvisible --name CrabTV windowactivate
xdotool getactivewindow getwindowpid
xdotool key Right Down
xdotool mousemove_relative -- 10 10
xdotool getmouselocation
curl -fsS http://127.0.0.1:8080/health
kill -INT "$server"
wait "$server"
trap - EXIT
kill "$wm"
