# Deploy

Itzamna runs as one process with one SQLite file. The main path is a self-contained binary managed by
[Hephaestus](https://github.com/The-Hades-Organization/Hephaestus) on a Linux server. The Docker image, with a
Render blueprint, is the alternative.

**By default the editor has no login.** Anyone who reaches it can edit, export and delete every page. Before you
give it a public address, turn on [accounts](#accounts-with-github).

## Environment variables

| Variable | Default | Purpose |
|---|---|---|
| `PORT` | none | Port to listen on. Overrides `LEPTOS_SITE_ADDR`. Hephaestus and Render set it. |
| `HOST` | `0.0.0.0` when `PORT` is set | Address to listen on. Use `127.0.0.1` on a server you share or expose. |
| `ALLOWED_HOSTS` | none | [Names](#host-names) that people type to reach the server, separated by commas, besides `localhost` and the one in `PUBLIC_URL`. `*` allows any. |
| `DATABASE_URL` | `sqlite://data/page-builder.db` | SQLite file. The directory is created at startup. |
| `LEPTOS_ENV` | `DEV` | Set `PROD` outside development. |
| `LEPTOS_SITE_ROOT` | `target/site` | Directory with the static files. Not used by the self-contained binary. |
| `LEPTOS_OUTPUT_NAME` | `itzamna`, set at build time | Name of the wasm and CSS files under `/pkg`. |
| `AUTH_MODE` | `shared` | `shared`: no login, everybody works on the same pages. `accounts`: each person signs in with GitHub and sees only their own. |
| `BACKUP_DIR` | none | Directory for [automatic backups](#backups). Without it there are none. |
| `BACKUP_EVERY_HOURS` | `24` | Time between backups. |
| `BACKUP_KEEP` | `7` | Backups kept. The oldest ones are deleted. |
| `IMAGE_UPLOADS` | `on` with accounts or on loopback, `off` otherwise | `off` refuses new [images](#images). Those already stored keep working. |
| `MAX_IMAGE_KB` | `2048` | Size of one image. |
| `MAX_IMAGES_MB` | `256` | Space of all images together. |

These only matter with `AUTH_MODE=accounts`. The first three are required then:

| Variable | Default | Purpose |
|---|---|---|
| `PUBLIC_URL` | none | Address people type, such as `https://pages.example.org`. Must be `https`, except on `localhost`. |
| `GITHUB_CLIENT_ID` | none | From the OAuth app. |
| `GITHUB_CLIENT_SECRET` | none | From the OAuth app. Never logged. |
| `MAX_PAGES_PER_ACCOUNT` | `100` | Pages one account can have. |
| `MAX_PAGE_KB` | `512` | Size of one page. |
| `MAX_DB_MB` | `256` | Space used in the database, all accounts together, without the images. When it is reached, no page can be created or grow. |
| `MAX_IMAGES_PER_ACCOUNT` | `200` | Images one account can have. |
| `MAX_IMAGES_MB_PER_ACCOUNT` | `20` | Space of the images of one account. |
| `REQUESTS_PER_MINUTE` | `120` | API calls from one address. An open editor makes up to 50 while somebody types without stopping. |
| `EXPORTS_PER_MINUTE` | `10` | Exports from one address. |
| `NEW_PAGES_PER_HOUR` | `30` | Pages created from one address. |
| `NEW_IMAGES_PER_HOUR` | `60` | Images sent from one address, including the refused ones. |

A value that cannot be understood stops the server with an error, so a typo does not turn a protection off. Reaching
a limit refuses the new write and never deletes or cuts a page. For images, it first deletes those that no page has
used for a day.

In every mode, the server also limits, without a variable for it, what it keeps in memory: for each client, which is an
account or an address without one, and for all of them together. What does not fit waits up to 20 seconds and is then
refused, and the editor tries to save again by itself.

- A body has 3 minutes to arrive, and no more than 20 seconds without data. The headers of a request can have 32 KB.
- There can be 800 connections, 400 of them from one address, unless it is a proxy on the same machine. One is closed
  when it receives an answer at less than 64 KB a minute, or after 150 seconds without a request.
- A page can have 12,000 parts, which are the texts, names and lists in its JSON. That is more than 300 blocks.

The Docker image sets its own values for `DATABASE_URL`, `LEPTOS_ENV` and `LEPTOS_SITE_ROOT`; see the
[Dockerfile](../Dockerfile).

### Host names

The server only answers when the address in the browser has a name it knows: `localhost`, `127.0.0.1`, `[::1]`, the one
in `PUBLIC_URL`, and those in `ALLOWED_HOSTS`. The port does not matter. For any other, it answers 403 with a text that
says which name to add:

```sh
ALLOWED_HOSTS=pages.lan,192.168.0.20
```

You need it when people open the server by the name or the IP address of its machine, or when a proxy gives it a name
that is not in `PUBLIC_URL`. `ALLOWED_HOSTS=*` turns the check off. Use it only for a server that is open to everybody
on purpose, never on your own machine.

## Hephaestus

A Hephaestus release is a single ELF binary, so the static files must be inside it. The `embed-site` feature does
that, and the release script turns it on.

### Get the binary

Download the binary and `SHA256SUMS` from the
[latest release](https://github.com/The-Hades-Organization/Itzamna/releases/latest). The
[README](../README.md#with-the-release-binary) has the commands.

To deploy a commit that is not in a release, build it:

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
AUTH_MODE=shared
HOST=127.0.0.1
LEPTOS_ENV=PROD
DATABASE_URL=sqlite:///srv/apps/itzamna/data/page-builder.db
EOF
```

To let other people in, add the variables of [accounts](#accounts-with-github) and
`BACKUP_DIR=/srv/apps/itzamna/data/backups`.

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

Rollback changes the binary, not the database. Do not roll back a public server to a version from before
`AUTH_MODE` existed: that version opens the same database, ignores who owns each page, and shows all of them to
everybody. Going from 0.2.0 to 0.1.0 also [affects images](#from-010-to-020).

`hephaestus apps remove itzamna` deletes the data directory together with the app, backups included.

### Put it on a domain

Turn on accounts first. Hephaestus, up to 1.0.0, has no option to ask for a password on a domain, and it writes the
Caddy route itself: authentication added by hand to that route is lost the next time Hephaestus rewrites it.

Check that the app is in the right mode before `hephaestus domain set`. The log must say
`pages belong to accounts, with GitHub sign-in`:

```sh
sudo hephaestus logs itzamna -n 20
```

## Update

Stop Itzamna, copy the database, and start the new version. With `BACKUP_DIR` set, the server also makes a copy when
it starts, but only if the last one is old enough, so make one by hand before an update.

### With Hephaestus

Stop the app and copy the database:

```sh
sudo hephaestus stop itzamna
data=/srv/apps/itzamna/data
sudo -u hph-itzamna cp "$data/page-builder.db" "$data/page-builder.db.before-update"
sudo ls -l "$data"
```

If the list still has `page-builder.db-wal`, copy it to `page-builder.db.before-update-wal`: it has the last saves.
Then, in the directory with the new binary:

```sh
sudo hephaestus deploy itzamna ./itzamna-<version>-x86_64 --version <version>
```

The deploy starts the app. If it is refused, the app stays stopped, and `sudo hephaestus start itzamna` starts the
version you had.

### With the binary or Docker

With the binary on its own, stop it, copy `data/page-builder.db`, and start the new file from the same directory. From
another one it would create an empty database, unless `DATABASE_URL` is set.

With Docker, stop the container, copy the database inside the volume, then build and run the new version:

```sh
docker run --rm --entrypoint cp -v itzamna-data:/var/data itzamna \
  /var/data/page-builder.db /var/data/page-builder.db.before-update
```

In both cases, if `page-builder.db-wal` is still next to the database after the stop, copy it too, as
`page-builder.db.before-update-wal`: it has the last saves.

### To 1.0.0

- **From 1.0.0-rc.2.** Nothing changes but the version.
- **From 1.0.0-rc.1.** Read [the next section](#to-100-rc2-or-022).
- **From 0.2.2.** No setting to change. The forms of a project you exported before send nothing. To get
  [forms that send](compatibility.md#exported-projects), export the page again. They keep what people type in a file
  of the project, `data/forms.jsonl`, and send no email or notification.
- **From 0.2.1 or older.** Read the next sections too, down to your version. 0.2.x gets no more
  [security fixes](../SECURITY.md#supported-versions).

**Going back.** The database does not change, so 0.2.2 and the release candidates open it, with what you saved in 1.0.0.
Stop Itzamna and start the older binary, or use [Roll back](#roll-back) with Hephaestus.

You only need the copy you made before the update to undo what was saved since. To put it back:

1. Stop Itzamna.
2. Move `page-builder.db` somewhere else, and delete `page-builder.db-wal` and `page-builder.db-shm` if they are there.
3. Copy `page-builder.db.before-update` to `page-builder.db`. If you have `page-builder.db.before-update-wal`, copy it to
   `page-builder.db-wal`.
4. Start the version you want. With Hephaestus, run the copies as `hph-itzamna`, as in [Restore](#restore).

### To 1.0.0-rc.2 or 0.2.2

A field with an address of a kind it does not take is now shown as an empty one: see the
[changelog](../CHANGELOG.md). The database does not change, so you can go back to 1.0.0-rc.1 or 0.2.1. A project you exported before
stays as it is: export the page again to get the change. From an older version, read the next sections too.

### To 1.0.0-rc.1

Nothing to do from 0.2.1, and you can go back to it. Export a page again to get [forms](compatibility.md#exported-projects)
that send: a project you exported before keeps the ones it has. From an older version, read the next sections too.

### To 0.2.1

The server now refuses requests to a [name](#host-names) it does not know. Nothing changes if you open it on `localhost`,
through an SSH tunnel, or with accounts at `PUBLIC_URL`. In any other case, such as another machine on the network, a
proxy with a name of its own, or Render without accounts, set `ALLOWED_HOSTS` before you update.

A page with more than 12,000 parts, which is more than 300 blocks, opens but can no longer be saved or exported from
the editor until you remove some of it. If you have one, split it in two or export it before you update.

The database does not change, so you can go back to 0.2.0.

### From 0.1.0 to 0.2.0

- **Pages.** Nothing to do. Each page is upgraded when it is opened and written in the new format at its next save.
  Drafts and edits kept in a browser are upgraded the same way.
- **Images.** The database gets a table for them. With accounts, or when the server listens on loopback, people can
  send images as soon as you update. Set `IMAGE_UPLOADS=off` if you do not want that. In any other case, such as
  Docker without accounts, uploads are off until you set `on`. See [Images](#images).
- **Space.** Images can take up to `MAX_IMAGES_MB`, 256 by default, on top of `MAX_DB_MB`, and as much again in each
  backup. With accounts and the default limits, the 7 backups and the one being made can take up to 4 GB.
- **Going back.** 0.1.0 opens the database and the pages, but knows nothing about images: pages show them broken, and
  the projects it exports come without them. With accounts, their space counts toward `MAX_DB_MB`, so it can refuse new
  pages and pages that grow. The images are still there when you update again. From 0.2.0 on, a version refuses a
  database or a page in a format newer than the one it knows, and leaves it as it is.

## Accounts with GitHub

### Create the OAuth app

1. On GitHub, open **Settings > Developer settings > OAuth Apps > New OAuth App**. For an app that belongs to an
   organization, start from the settings of the organization.
2. **Homepage URL:** `https://pages.example.org`.
3. **Authorization callback URL:** `https://pages.example.org/auth/github/callback`. The path is always this one.
4. Leave device flow off and create the app. Copy the client ID, then generate a client secret and copy it too.

Use an app of its own for each server. For development, create one with `http://localhost:3000` as the address and set
`PUBLIC_URL=http://localhost:3000`.

### Configure the server

```sh
AUTH_MODE=accounts
PUBLIC_URL=https://pages.example.org
GITHUB_CLIENT_ID=<client id>
GITHUB_CLIENT_SECRET=<client secret>
BACKUP_DIR=/var/lib/itzamna/backups
```

Itzamna requests no scope, so GitHub only confirms who the person is. The server reads the numeric id and the login
from the public profile, and drops the access token. The server has to reach `github.com` and `api.github.com`, but only
at sign-in: people already signed in keep working while GitHub is down.

A session lasts 60 days from its last use. People can end theirs, or all of them, in the editor.

### Behind a proxy

Run the server on loopback, with the proxy on the same machine doing HTTPS. This is enough for Caddy:

```caddyfile
pages.example.org {
	reverse_proxy 127.0.0.1:9030
}
```

The limits by address use the last entry of `X-Forwarded-For`, and only when the connection comes from loopback. That
is the entry the proxy adds; the ones before it can be forged. With a proxy on another machine, or a CDN in front of
Caddy, everybody behind it counts as one address.

### Pages from before accounts

Pages created in the `shared` mode have no owner. They stay in the database but do not show up with accounts on. To give
them to somebody, have that person sign in once, stop the app, and run as its user:

```sql
UPDATE documents
SET owner_id = (SELECT user_id FROM identities WHERE provider = 'github' AND login = '<login>')
WHERE owner_id IS NULL;

UPDATE images
SET owner_id = (SELECT user_id FROM identities WHERE provider = 'github' AND login = '<login>')
WHERE owner_id IS NULL;
```

### What to know before you open it

- Whoever loses their GitHub user loses the way to their pages. You can move an account by hand, by changing `subject`
  and `login` in `identities` to those of another GitHub user, once you are sure of who is asking.
- You can read every page in the database. Say so to the people who use it if that matters to them.
- One person with many accounts can still use up `MAX_DB_MB` and `MAX_IMAGES_MB`. Watch the size of the file.

## Images

People can send PNG, JPEG, GIF and WebP images. The server tells the type from the content and refuses anything else,
SVG included. Images are stored in the database, so backups have them, and go into the exported project under
`public/images`.

- **Who can send.** With accounts, only people who are signed in. In the `shared` mode, everybody who reaches the
  server, up to `MAX_IMAGES_MB` in total. That is why uploads start off when such a server listens beyond its own
  machine, which includes Docker. If only people you trust reach it, set `IMAGE_UPLOADS=on`. If a proxy opens to
  strangers a shared server on loopback, set `off`.
- **Who can see.** With accounts, only the one that sent the image. In the `shared` mode, everybody who reaches the
  server. The server also refuses to open it from a link or for another site, so it does not work as a host for files.
  That relies on headers that browsers only send over HTTPS or to their own machine, so on a network without HTTPS a
  link does open the image. The published page has to come from the exported project.
- **Fixed limits.** An image can have up to 50 megapixels, and the images of one export up to 64 MB. The server sends
  at most 16 images at once to one account, or to one address without accounts, and the next ones wait.
- **When they are deleted.** An image that no page has used for 7 days is deleted. If the limit is reached, those unused
  for a day go at once. Deleting an account deletes its images.
- **What is stored.** The file as it was sent, including the metadata, which in a photo can say where it was taken.

## Backups

Set `BACKUP_DIR` and the server copies the database there when it starts, unless it has a recent copy, and then every
`BACKUP_EVERY_HOURS`. The copies are consistent even while people save. Files are named after the date in UTC, such as
`itzamna-20260131T031500.000Z.db`, and only the user of the server can read them.

- A failure shows up in the log as `BACKUP FAILED`, and the server goes on. Check the date of the newest file from time to
  time.
- Leave room for `BACKUP_KEEP` + 1 copies of the database, which with accounts is at most `MAX_DB_MB` + `MAX_IMAGES_MB`
  each.
- A copy on the same disk does not survive losing the disk. Send them elsewhere too, for example with `rsync` or
  `restic` from another machine.
- Without `BACKUP_DIR`, do not copy the file with `cp` while the server runs. The last saves can still be in
  `page-builder.db-wal`.

### Restore

Stop the server, put the copy in the place of the database, and delete the two auxiliary files, which belong to the old
one. With Hephaestus:

```sh
sudo hephaestus stop itzamna
data=/srv/apps/itzamna/data
sudo -u hph-itzamna mv "$data/page-builder.db" "$data/page-builder.db.broken"
sudo -u hph-itzamna rm -f "$data/page-builder.db-wal" "$data/page-builder.db-shm"
sudo -u hph-itzamna cp "$data/backups/itzamna-<date>.db" "$data/page-builder.db"
sudo hephaestus start itzamna
```

Accounts and pages come back as they were on that date. Sessions do not: everybody signs in again and finds their pages.
That keeps a session somebody ended after the backup from working again.

## Docker

```sh
docker build -t itzamna .
docker run --rm -p 127.0.0.1:8080:8080 -e PORT=8080 -v itzamna-data:/var/data itzamna
```

Open <http://localhost:8080>. The database is `/var/data/page-builder.db`, inside the volume. Leave `HOST` unset:
inside the container the app must listen on `0.0.0.0`, and the `-p` option above keeps the port on the loopback of
the machine. To open it from other machines, set [`ALLOWED_HOSTS`](#host-names) too.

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
2. Confirm. The blueprint already sets `DATABASE_URL`, allows any [host name](#host-names) and turns [image](#images)
   uploads off, and Render sets `PORT`.

The result is a public address with no login, so use it only for a demo, or add the variables of
[accounts](#accounts-with-github) and delete `IMAGE_UPLOADS` and `ALLOWED_HOSTS`.

The disk of the `free` plan is temporary: pages are lost on each deploy, restart or hibernation. To keep them, use
a paid plan and mount a disk at `/var/data`:

```yaml
plan: starter

disk:
  name: page-builder-data
  mountPath: /var/data
  sizeGB: 1
```
