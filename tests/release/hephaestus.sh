#!/usr/bin/env bash
# The commands of docs/deploy.md for Hephaestus: create, update, roll back and restore.
# Changes the machine: it installs Hephaestus with systemd. Only for a disposable one.
source "$(dirname "$0")/lib.sh"
[[ ${CI:-} == true ]] || fail 'this installs services; run it in CI'
version=${HEPHAESTUS:-0.3.1}
old_version=${PREVIOUS_ONE:-0.2.0}
repo=$(realpath "$HERE/../..")
PORT=9030
BASE=http://127.0.0.1:$PORT
cd "$WORK"

say 'install Hephaestus'
from=https://github.com/The-Hades-Organization/Hephaestus/releases/download/v$version
name=hephaestus-x86_64-unknown-linux-musl
curl -fsSL --remote-name-all "$from/$name" "$from/SHA256SUMS"
sha256sum --check --quiet --ignore-missing SHA256SUMS
sudo install -m 0755 "$name" /usr/local/bin/hephaestus
curl -fsSL -o hephaestus.service \
  "https://raw.githubusercontent.com/The-Hades-Organization/Hephaestus/v$version/packaging/hephaestus.service"
printf 'socket_allowed_uids = [0]\nhttp_port = 8787\n' >config.toml
sudo install -d -m 0700 /etc/hephaestus /var/lib/hephaestus
# The unit of 0.3.1 does not start without it.
sudo install -d -m 0755 /srv/apps
sudo install -m 0600 config.toml /etc/hephaestus/config.toml
sudo install -m 0644 hephaestus.service /etc/systemd/system/hephaestus.service
sudo systemctl daemon-reload
sudo systemctl enable --now hephaestus.service || true
for _ in $(seq 30); do sudo hephaestus status >/dev/null 2>&1 && break; sleep 1; done
sudo hephaestus status || { sudo journalctl --no-pager -u hephaestus -n 40; fail 'Hephaestus does not start'; }

curl -fsSLO "https://github.com/The-Hades-Organization/Itzamna/releases/download/v$old_version/itzamna-$old_version-x86_64"
chmod +x "itzamna-$old_version-x86_64"
cp "$BINARY" itzamna-new-x86_64
old=$PWD/itzamna-$old_version-x86_64

say 'create the app'
sudo hephaestus plan "$repo/hephaestus.toml" && found=0 || found=$?
is 'plan finds something to apply' 17 "$found"
sudo hephaestus apply "$repo/hephaestus.toml"
sudo hephaestus env set itzamna --stdin <<'EOF'
AUTH_MODE=shared
HOST=127.0.0.1
LEPTOS_ENV=PROD
DATABASE_URL=sqlite:///srv/apps/itzamna/data/page-builder.db
EOF
sudo hephaestus deploy itzamna "./itzamna-$old_version-x86_64" --version "$old_version"
up() { curl -fsS --retry 20 --retry-delay 1 --retry-connrefused -o /dev/null "$BASE/"; }
up
id=$(call "$old" create_document 'name=Before&locale=en' | jq -r .id)

say 'update'
sudo hephaestus stop itzamna
data=/srv/apps/itzamna/data
sudo -u hph-itzamna cp "$data/page-builder.db" "$data/page-builder.db.before-update"
sudo ls -l "$data"
if sudo test -e "$data/page-builder.db-wal"; then
  sudo -u hph-itzamna cp "$data/page-builder.db-wal" "$data/page-builder.db.before-update-wal"
fi
sudo hephaestus deploy itzamna ./itzamna-new-x86_64 --version new
up
is 'the page is there' Before "$(call "$BINARY" load_document "id=$id" | jq -r .doc.name)"
page=$(call "$BINARY" load_document "id=$id" | jq -c '.doc | .name = "After"')
save "$BINARY" "$id" "$page" >/dev/null

say 'check it'
sudo ss -Hltn 'sport = :9030' | awk '{print $4}' >listening
is 'it only listens on loopback' 127.0.0.1:9030 "$(cat listening)"
sudo hephaestus health itzamna
sudo hephaestus logs itzamna -n 50 >app.txt
ok 'the log says so' grep -q 'listening on http://127.0.0.1:9030' app.txt

say 'roll back'
sudo hephaestus releases itzamna
sudo hephaestus rollback itzamna
up
is 'the version from before has the page' After "$(call "$old" load_document "id=$id" | jq -r .doc.name)"
sudo hephaestus rollback itzamna --release new
up
is 'and back' After "$(call "$BINARY" load_document "id=$id" | jq -r .doc.name)"

say 'restore'
sudo hephaestus stop itzamna
sudo -u hph-itzamna mv "$data/page-builder.db" "$data/page-builder.db.broken"
sudo -u hph-itzamna rm -f "$data/page-builder.db-wal" "$data/page-builder.db-shm"
sudo -u hph-itzamna cp "$data/page-builder.db.before-update" "$data/page-builder.db"
sudo hephaestus start itzamna
up
is 'the copy has the page as it was' Before "$(call "$BINARY" load_document "id=$id" | jq -r .doc.name)"
