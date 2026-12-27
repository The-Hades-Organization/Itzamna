#!/usr/bin/env bash
# Accounts behind Caddy with HTTPS, as in docs/deploy.md: host names, cookies and the
# address each client is counted under. `CADDY` is the path to Caddy.
source "$(dirname "$0")/lib.sh"
CADDY=${CADDY:-caddy}
HTTPS=8443
site=pages.localtest.example
public=https://$site:$HTTPS
dir=$WORK/proxy

cat >"$WORK/Caddyfile" <<EOF
{
	admin off
	auto_https disable_redirects
	skip_install_trust
	storage file_system $WORK/caddy
}
$site:$HTTPS {
	tls internal
	reverse_proxy 127.0.0.1:$PORT
}
other.localtest.example:$HTTPS {
	tls internal
	reverse_proxy 127.0.0.1:$PORT
}
EOF
"$CADDY" run --config "$WORK/Caddyfile" >"$WORK/caddy.log" 2>&1 &
caddy=$!
trap 'kill "$caddy" 2>/dev/null || true; stop; rm -rf "$WORK"' EXIT

start "$BINARY" "$dir" AUTH_MODE=accounts PUBLIC_URL="$public" GITHUB_CLIENT_ID=client \
  GITHUB_CLIENT_SECRET=secret REQUESTS_PER_MINUTE=5
for _ in $(seq 20); do [[ -s $WORK/caddy/pki/authorities/local/root.crt ]] && break; sleep 1; done

# visit <address> <curl arguments>: through Caddy, from an address of this machine
visit() {
  local from=$1
  shift
  curl -sS --max-time 30 --cacert "$WORK/caddy/pki/authorities/local/root.crt" --interface "$from" \
    --resolve "$site:$HTTPS:127.0.0.1" --resolve "other.localtest.example:$HTTPS:127.0.0.1" "$@"
}
status() { visit "$1" -o /dev/null -w '%{http_code}' "${@:2}"; }
list=$public$(api "$BINARY" list_documents)

is 'the editor opens over HTTPS' 200 "$(status 127.0.0.1 --retry 5 --retry-all-errors "$public/")"
is 'a name that is not in PUBLIC_URL is refused' 403 \
  "$(status 127.0.0.1 "https://other.localtest.example:$HTTPS/")"

say 'sign-in'
visit 127.0.0.1 -o /dev/null -D "$WORK/headers" "$public/auth/github/login"
grep -qi '^location: https://github.com/login/oauth/authorize' "$WORK/headers" \
  && pass 'the sign-in goes to GitHub'
grep -i '^location' "$WORK/headers" | grep -q "redirect_uri=https%3A%2F%2Fpages.localtest.example%3A$HTTPS%2Fauth" \
  && pass 'and comes back to PUBLIC_URL'
grep -i '^set-cookie: __Host-' "$WORK/headers" | grep -qi '; secure' && pass 'its cookie only goes over HTTPS'
is 'a sign-in that started elsewhere is refused' "/?sign_in=expired" \
  "$(visit 127.0.0.1 -o /dev/null -D - "$public/auth/github/callback?code=x&state=y" \
    | tr -d '\r' | sed -n 's/^[Ll]ocation: //p')"

say 'addresses'
for _ in 1 2 3 4 5; do status 127.0.0.2 --data '' "$list" >/dev/null; done
is 'an address over its rate is refused' 429 "$(status 127.0.0.2 --data '' "$list")"
is 'also when it says that it is another' 429 \
  "$(status 127.0.0.2 -H 'x-forwarded-for: 203.0.113.9' --data '' "$list")"
is 'and another one goes on' 200 "$(status 127.0.0.3 --data '' "$list")"
is 'and is not blamed for what the first one forges' 200 \
  "$(for _ in 1 2 3 4 5 6; do status 127.0.0.2 -H 'x-forwarded-for: 127.0.0.4' --data '' "$list" >/dev/null; done
    status 127.0.0.4 --data '' "$list")"

say 'an account'
# What signing in with GitHub leaves in the database, which has only the hash of the token.
token=$(printf 'ab%.0s' $(seq 32))
sqlite3 "$dir/data/page-builder.db" "
  PRAGMA busy_timeout = 5000;
  INSERT INTO users (id) VALUES ('ana');
  INSERT INTO identities (provider, subject, user_id, login) VALUES ('github', '1', 'ana', 'ana');
  INSERT INTO sessions (token_hash, user_id, expires_at)
    VALUES ('$(printf '%s' "$token" | sha256sum | cut -d' ' -f1)', 'ana', datetime('now', '+1 day'));" >/dev/null
create=$public$(api "$BINARY" create_document)
new=(--data 'name=x&locale=en' "$create")
session=(-b "__Host-itzamna_session=$token")
is 'without a session nothing can be created' 401 "$(status 127.0.0.5 "${new[@]}")"
is 'with it, a page is' 200 "$(status 127.0.0.5 "${session[@]}" -H "origin: $public" "${new[@]}")"
is 'but not from another site' 403 \
  "$(status 127.0.0.5 "${session[@]}" -H 'origin: https://evil.example' "${new[@]}")"
visit 127.0.0.5 "${session[@]}" "$public/" | grep -q 'data-pb="page-switcher"' && pass 'and the editor shows the pages'
