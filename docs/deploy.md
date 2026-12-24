# Deploy

Itzamna runs as one process with one SQLite file. The main path is a self-contained binary managed by
[Hephaestus](https://github.com/The-Hades-Organization/Hephaestus) on a Linux server. The Docker image, with a
Render blueprint, is the alternative.

**The editor has no login.** Anyone who reaches it can edit, export and delete every page. Keep it on loopback,
or put access control in front of it, before you give it a public address.

## Environment variables

| Variable | Default | Purpose |
|---|---|---|
| `PORT` | none | Port to listen on. Overrides `LEPTOS_SITE_ADDR`. Hephaestus and Render set it. |
| `HOST` | `0.0.0.0` when `PORT` is set | Address to listen on. Use `127.0.0.1` on a server you share or expose. |
| `DATABASE_URL` | `sqlite://data/page-builder.db` | SQLite file. The directory is created at startup. |
| `LEPTOS_ENV` | `DEV` | Set `PROD` outside development. |
| `LEPTOS_SITE_ROOT` | `target/site` | Directory with the static files. Not used by the self-contained binary. |
| `LEPTOS_OUTPUT_NAME` | `itzamna`, set at build time | Name of the wasm and CSS files under `/pkg`. |

The Docker image sets its own values for `DATABASE_URL`, `LEPTOS_ENV` and `LEPTOS_SITE_ROOT`; see the
[Dockerfile](../Dockerfile).

## Hephaestus

A Hephaestus release is a single ELF binary, so the static files must be inside it. The `embed-site` feature does
that, and the release script turns it on.

### Build the release

```sh
scripts/build-release.sh
```

The script needs Docker with buildx and 8 GB of free disk. It builds the committed code of `HEAD` and writes
`target/dist/itzamna-<version>-x86_64` and `target/dist/SHA256SUMS`. The version is the short commit hash unless
you pass `--version`. `--help` lists the other options.

The build runs in Debian bookworm (glibc 2.36). A binary built directly on a rolling distribution can require a
newer glibc than the server has; the script refuses a result that needs more than 2.39, the version in Ubuntu
24.04. SQLite is compiled into the binary.

Without Docker, run the same two builds yourself, in the same directory:

```sh
npm ci
cargo leptos build --release --precompress
cargo build --release --locked --bin itzamna --no-default-features --features embed-site
```

The first one makes the site and the second embeds it. The paths of the server functions depend on the directory of
the build, so a server built somewhere else does not answer the site it embeds.

The disk used by the script is freed at the end. With `--keep-cache` it stays, and the next build is faster; free
it later with `docker buildx rm itzamna-release`.

### Create the app

[`hephaestus.toml`](../hephaestus.toml) describes the app: name, port, limits and health check. Change the port in
both places if 9030 is taken on your server. On the server:

```sh
sudo hephaestus plan hephaestus.toml
sudo hephaestus apply hephaestus.toml
```

`plan` exits with 17 when there is something to apply. `apply` creates the app but does not start it.

Then set the variables:

```sh
sudo hephaestus env set itzamna --stdin <<'EOF'
HOST=127.0.0.1
LEPTOS_ENV=PROD
DATABASE_URL=sqlite:///srv/apps/itzamna/data/page-builder.db
EOF
```

The app logs `listening on http://127.0.0.1:9030` when it is ready. An invalid `HOST` or `PORT` stops it with an
error instead of falling back to every interface.

`data/` is the only directory the app can write to. It is outside the releases, so deploy and rollback do not
touch it. `/srv/apps` is the usual Hephaestus root; adjust the path if your installation uses another one.

### Deploy a version

Copy the binary to the server, compare its checksum with `SHA256SUMS`, and run:

```sh
sudo hephaestus deploy itzamna ./itzamna-<version>-x86_64 --version <version>
```

Hephaestus restarts the app and requests `/pkg/itzamna.css`. If it does not answer 2xx, the previous version comes
back. On the first deploy there is no previous version, and the app stays stopped.

The strategy is `restart`, with a short interruption, because two versions must not write to the same SQLite file.

### Check it

```sh
sudo ss -ltnp 'sport = :9030'
curl -s http://127.0.0.1:9030/ | grep -c data-pb-block
sudo hephaestus health itzamna
sudo hephaestus logs itzamna -n 50
```

`ss` must show `127.0.0.1:9030`. If it shows `0.0.0.0:9030`, stop the app and check `HOST`.

### Open the editor

Without a domain, use an SSH tunnel from your machine, then open <http://localhost:9030>:

```sh
ssh -N -L 9030:127.0.0.1:9030 <user>@<server>
```

### Roll back

```sh
sudo hephaestus releases itzamna
sudo hephaestus rollback itzamna
sudo hephaestus rollback itzamna --release <version>
```

Rollback changes the binary, not the database.

### Back up the pages

Hephaestus backs up only its managed Postgres databases, not this file. Take a consistent copy with SQLite's own
backup, as the user of the app, then move it out of the data directory:

```sh
sudo -u hph-itzamna python3 - <<'EOF'
import sqlite3
source = sqlite3.connect("/srv/apps/itzamna/data/page-builder.db")
target = sqlite3.connect("/srv/apps/itzamna/data/backup.db")
source.backup(target)
EOF
sudo mv /srv/apps/itzamna/data/backup.db /root/itzamna-backup.db
```

The database runs in WAL mode, so the last saves can still be in `page-builder.db-wal`. Do not copy the file with
`cp` while the app runs, and do not open it as root: SQLite can leave auxiliary files
that the app cannot write to. Keep a copy off the server too.

`hephaestus apps remove itzamna` deletes the data directory together with the app.

### Put it on a domain

Do not run `hephaestus domain set` while the editor has no login. Hephaestus 0.1.0 has no option to protect a
domain, and it writes the Caddy route itself: authentication added by hand to that route is lost the next time
Hephaestus rewrites it.

## Docker

```sh
docker build -t itzamna .
docker run --rm -p 127.0.0.1:8080:8080 -e PORT=8080 -v itzamna-data:/var/data itzamna
```

Open <http://localhost:8080>. The database is `/var/data/page-builder.db`, inside the volume. Leave `HOST` unset:
inside the container the app must listen on `0.0.0.0`, and the `-p` option above keeps the port on the loopback of
the machine.

Check two things that fail silently:

- `/pkg/itzamna.css` has tens of KB. If it is empty, Tailwind did not run.
- The HTML of `/` contains `data-pb-block`, so rendering and SQLite work.

### How the image is built

- **Base image.** The build starts from Node, because Tailwind v4 needs Node 20 or newer. `rust-toolchain.toml`
  selects the Rust version.
- **`npm ci` runs before the build.** `cargo leptos` calls Tailwind from `node_modules`.
- **`cargo-chef` caches the dependencies.** It compiles them in layers that change only with `Cargo.toml` or
  `Cargo.lock`. The two `cargo chef cook` commands must use the same features, profiles and targets as
  `cargo leptos build`; if they differ, Cargo compiles everything again.

Measured on a development machine, a cold build took 3 min 50 s and a build with only code changes took 53 s. The
image had 167 MB.

## Render

The [`render.yaml`](../render.yaml) blueprint builds the same image:

1. In the Render dashboard, choose **New > Blueprint** and select the repository.
2. Confirm. The blueprint already sets `DATABASE_URL`, and Render sets `PORT`.

The result is a public address with no login, so use it only for a demo.

The disk of the `free` plan is temporary: pages are lost on each deploy, restart or hibernation. To keep them, use
a paid plan and mount a disk at `/var/data`:

```yaml
plan: starter

disk:
  name: page-builder-data
  mountPath: /var/data
  sizeGB: 1
```
