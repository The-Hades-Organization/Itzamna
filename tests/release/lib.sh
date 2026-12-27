# shellcheck shell=bash
# What the scripts of this directory share. They try a release binary the way people run
# it: `BINARY` is its path. Needs curl, jq and sqlite3.

set -euo pipefail

BINARY=$(realpath "${BINARY:?set it to the path of a release binary}")
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
WORK=$(mktemp -d)
PORT=${PORT:-3000}
BASE=http://127.0.0.1:$PORT
SERVER=

say() { printf '\n== %s\n' "$*"; }
pass() { printf 'PASS  %s\n' "$*"; }
fail() {
  printf 'FAIL  %s\n' "$*" >&2
  tail -n 20 "$WORK"/*.log >&2 || true
  exit 1
}
# ok <what> <command>...: the command has to work
ok() { if "${@:2}"; then pass "$1"; else fail "$1"; fi; }
# is <what> <expected> <found>
is() { if [[ $2 == "$3" ]]; then pass "$1"; else fail "$1: expected $2, found $3"; fi; }

stop() {
  [[ -z $SERVER ]] || { kill "$SERVER" && wait "$SERVER" || true; }
  SERVER=
}
trap 'stop; rm -rf "$WORK"' EXIT

# start <binary> <directory> [VAR=value]...: runs it there and waits until it answers
start() {
  local binary=$1 dir=$2
  shift 2
  mkdir -p "$dir"
  (cd "$dir" && exec env HOST=127.0.0.1 PORT="$PORT" LEPTOS_ENV=PROD "$@" "$binary") \
    >>"$WORK/server.log" 2>&1 &
  SERVER=$!
  curl -fsS --retry 40 --retry-delay 1 --retry-connrefused --max-time 60 -o /dev/null "$BASE/" \
    || fail "$binary does not answer"
}

# The paths of the server functions end in a number that depends on the build.
api() { grep -aoE "/api/$2[0-9]+" "$1" | head -n 1; }

# call <binary> <function> <form>: calls a server function of the shared mode
call() {
  curl -fsS --max-time 30 -H 'accept: application/json' --data "$3" "$BASE$(api "$1" "$2")"
}

# save <binary> <id> <page>
save() {
  jq -n --arg id "$2" --argjson doc "$3" '{id: $id, doc: $doc, account: null}' \
    | curl -fsS --max-time 30 -H 'accept: application/json' -H 'content-type: application/json' \
      --data-binary @- "$BASE$(api "$1" save_document)"
}

code() { curl -s -o /dev/null -w '%{http_code}' --max-time 30 "$@"; }

# png <file>: the smallest image, of one pixel
png() {
  base64 -d >"$1" <<<'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=='
}
