#!/usr/bin/env bash
#
# Prints the section of a version in CHANGELOG.md, and fails if it is missing or empty.
#
#   scripts/release-notes.sh <version>

set -euo pipefail

version=${1:?usage: scripts/release-notes.sh <version>}
changelog=$(dirname "${BASH_SOURCE[0]}")/../CHANGELOG.md

notes=$(awk -v heading="## [$version]" '
  index($0, heading) == 1 { found = 1; next }
  found && /^## / { exit }
  found { print }
' "$changelog")

if [[ $notes != *[![:space:]]* ]]; then
  echo "release-notes: CHANGELOG.md has no text for $version" >&2
  exit 1
fi
printf '%s\n' "$notes"
