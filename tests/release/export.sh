#!/usr/bin/env bash
# Exports a page with every block, builds the project as its README says, and sends its
# forms with a browser. Needs cargo-leptos, Node.js and Chrome.
source "$(dirname "$0")/lib.sh"
start "$BINARY" "$WORK/editor"
URL=$BASE/ OUT=$WORK/project.zip node "$HERE/../e2e/export.mjs"
stop
unzip -q "$WORK/project.zip" -d "$WORK/project"
cd "$WORK"/project/*/
npm install --no-audit --no-fund
cargo leptos build --release
LEPTOS_OUTPUT_NAME=landing LEPTOS_SITE_ROOT=target/site LEPTOS_SITE_ADDR=127.0.0.1:$PORT \
  ./target/release/landing >"$WORK/landing.log" 2>&1 &
SERVER=$!
curl -fsS --retry 20 --retry-delay 1 --retry-connrefused -o /dev/null "$BASE/"
URL=$BASE/ FORMS=$PWD/data/forms.jsonl node "$HERE/../e2e/exported-forms.mjs"
is 'only the user of the server can read the forms' 600 "$(stat -c %a data/forms.jsonl)"
