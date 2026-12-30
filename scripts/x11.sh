#!/bin/bash
# Solo dentro de Xvfb en CI
set -eu
export XDG_SESSION_TYPE=x11
export XDG_DATA_HOME="$RUNNER_TEMP/data"
export CRABTV_IP=disabled
mkdir -p "$RUNNER_TEMP/stall"
printf '#!/bin/sh\nexec sleep 20\n' > "$RUNNER_TEMP/stall/wpctl"
chmod +x "$RUNNER_TEMP/stall/wpctl"
export PATH="$RUNNER_TEMP/stall:$PATH"
mkdir -p "$XDG_CONFIG_HOME/crabtv"
echo '[{"id":"test","name":"Local","url":"https://127.0.0.1:1/"}]' > "$XDG_CONFIG_HOME/crabtv/apps.json"
touch "$XDG_CONFIG_HOME/crabtv/muted"
/usr/lib/crabtv/session &
session=$!
trap 'kill "$session" 2>/dev/null || true' EXIT
for attempt in {1..60}; do
  if xdotool search --onlyvisible --name CrabTV windowactivate; then break; fi
  sleep 0.5
done
sleep 1
xdotool getactivewindow getwindowname | grep CrabTV
export SERVER_PID=$(pgrep -P "$session" -x crabtv)
timeout 70 node scripts/x11.mjs
for _ in {1..12}; do
  if ! kill -0 "$session" 2>/dev/null; then break; fi
  sleep 1
done
if kill -0 "$session" 2>/dev/null; then echo "No respetó el cierre voluntario"; exit 1; fi
wait "$session"
trap - EXIT
