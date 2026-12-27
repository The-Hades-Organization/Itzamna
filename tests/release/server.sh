#!/usr/bin/env bash
# Settings and maintenance: image uploads turned off, unused images deleted, and the
# backup and its restore.
source "$(dirname "$0")/lib.sh"
dir=$WORK/server
database=$dir/data/page-builder.db
png "$WORK/dot.png"
upload() { curl -s -w ' %{http_code}' --data-binary @"$WORK/dot.png" "$BASE/images"; }

say 'uploads'
start "$BINARY" "$dir"
image=$(upload | jq -r . 2>/dev/null | head -n 1)
is 'an image is stored' 200 "$(code "$BASE$image")"
id=$(call "$BINARY" create_document 'name=Images&locale=en' | jq -r .id)
page=$(call "$BINARY" load_document "id=$id" | jq -c .doc)
with=$(jq -c --arg url "$image" '(.blocks[] | select(.props.kind == "hero") | .props.image_url) = $url' <<<"$page")
save "$BINARY" "$id" "$with" >/dev/null
stop

start "$BINARY" "$dir" IMAGE_UPLOADS=off
is 'with IMAGE_UPLOADS=off a new one is refused' '"ImagesOff" 403' "$(upload)"
is 'and the stored one still shows' 200 "$(code "$BASE$image")"
is 'the editor offers no upload' 0 "$(curl -fsS "$BASE/" | grep -c 'data-pb="image-upload"' || true)"
stop

say 'unused images'
# age <days>: as if nobody had used it for so long. The server looks when it starts.
age() { sqlite3 "$database" "UPDATE images SET unused_since = datetime('now', '-$1 days')"; }
left() { sqlite3 "$database" 'SELECT count(*) FROM images'; }
age 8
start "$BINARY" "$dir"
sleep 2
stop
is 'one that a page uses stays, however old the mark is' 1 "$(left)"
start "$BINARY" "$dir"
save "$BINARY" "$id" "$page" >/dev/null
stop
age 6
start "$BINARY" "$dir"
sleep 2
stop
is 'one unused for 6 days stays' 1 "$(left)"
# The limit of space is what makes a day enough.
sqlite3 "$database" "UPDATE images SET unused_since = datetime('now', '-2 days'), space = 1048576"
start "$BINARY" "$dir" MAX_IMAGES_MB=1
printf 'x' >>"$WORK/dot.png"
is 'one unused for 2 days makes room for a new one' 200 "$(upload | awk '{print $NF}')"
stop
is 'and only the new one is left' 1 "$(left)"
age 8
start "$BINARY" "$dir"
sleep 2
stop
is 'one unused for 8 days is deleted' 0 "$(left)"

say 'backup and restore'
start "$BINARY" "$dir" BACKUP_DIR="$dir/backups"
sleep 2
stop
backup=$(find "$dir/backups" -name 'itzamna-*.db' | head -n 1)
[[ -n $backup ]] || fail 'there is no backup'
is 'only its owner can read it' 600 "$(stat -c %a "$backup")"
mv "$database" "$database.broken"
rm -f "$database-wal" "$database-shm"
cp "$backup" "$database"
start "$BINARY" "$dir"
is 'the page comes back' Images "$(call "$BINARY" load_document "id=$id" | jq -r .doc.name)"
stop
