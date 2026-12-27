#!/usr/bin/env bash
# Updates from the versions in PREVIOUS, with a database that each of them wrote, and goes
# back: the commands of the update guide for the binary on its own.
source "$(dirname "$0")/lib.sh"
releases=https://github.com/The-Hades-Organization/Itzamna/releases/download

for version in ${PREVIOUS:-0.1.0 0.2.0 0.2.1 0.2.2}; do
  say "from $version"
  mkdir -p "$WORK/$version"
  cd "$WORK/$version"
  curl -fsSL --remote-name-all "$releases/v$version/itzamna-$version-x86_64" "$releases/v$version/SHA256SUMS"
  sha256sum --check --quiet SHA256SUMS
  old=$PWD/itzamna-$version-x86_64
  chmod +x "$old"
  database=$PWD/data/page-builder.db

  start "$old" "$PWD"
  id=$(call "$old" create_document 'name=First&locale=en' | jq -r .id)
  page=$(call "$old" load_document "id=$id" | jq -c '.doc | .name = "Written before"')
  image=
  if [[ $version != 0.1.0 ]]; then
    png dot.png
    image=$(curl -fsS --data-binary @dot.png "$BASE/images" | jq -r .)
    page=$(jq -c --arg url "$image" '(.blocks[] | select(.props.kind == "hero") | .props.image_url) = $url' <<<"$page")
    [[ $page == *"$image"* ]] || fail "the page did not take the image"
  fi
  save "$old" "$id" "$page" >/dev/null
  call "$old" create_document 'name=Second&locale=pt-BR' >/dev/null
  before=$(call "$old" load_document "id=$id" | jq -cS '.doc | del(.format)')
  pages=$(call "$old" list_documents '' | jq length)
  stop

  # The guide: stop, copy the database and what is left of the last saves, start.
  cp "$database" "$database.before-update"
  if [[ -e $database-wal ]]; then cp "$database-wal" "$database.before-update-wal"; fi
  start "$BINARY" "$PWD"
  is 'every page is listed' "$pages" "$(call "$BINARY" list_documents '' | jq length)"
  after=$(call "$BINARY" load_document "id=$id" | jq -cS '.doc | del(.format)')
  is 'the page is the same' "$before" "$after"
  if [[ -n $image ]]; then
    curl -fsS -o same.png "$BASE$image"
    ok 'the image is the same' cmp dot.png same.png
  fi
  changed=$(call "$BINARY" load_document "id=$id" | jq -c '.doc | .name = "Written after"')
  save "$BINARY" "$id" "$changed" >/dev/null
  is 'the page can be exported' 200 "$(code "$BASE/export/$id.zip")"
  stop
  is 'the database is whole' ok "$(sqlite3 "$database" 'PRAGMA integrity_check')"

  start "$old" "$PWD"
  is "$version opens the database again" 'Written after' \
    "$(call "$old" load_document "id=$id" | jq -r .doc.name)"
  is 'and saves in it' "$id" "$(save "$old" "$id" "$changed" | jq -r .id)"
  stop

  # The guide: put the copy back in the place of the database.
  rm -f "$database" "$database-wal" "$database-shm"
  cp "$database.before-update" "$database"
  if [[ -e $database.before-update-wal ]]; then cp "$database.before-update-wal" "$database-wal"; fi
  start "$old" "$PWD"
  is 'the copy has the page as it was' "$before" \
    "$(call "$old" load_document "id=$id" | jq -cS '.doc | del(.format)')"
  stop
done
