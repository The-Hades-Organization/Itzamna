#!/usr/bin/env bash
# Runs the browser tests that need no account, each on a server with a new database.
source "$(dirname "$0")/lib.sh"
failed=()
for script in editor drag-and-drop persistence saving images addresses keyboard language; do
  say "$script"
  start "$BINARY" "$WORK/$script"
  URL=$BASE/ node "$HERE/../e2e/$script.mjs" || failed+=("$script")
  stop
done
is 'scripts that failed' '' "${failed[*]}"
