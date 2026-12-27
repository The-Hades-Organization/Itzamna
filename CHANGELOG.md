# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows [Semantic Versioning](https://semver.org/) since 1.0.0. [Compatibility](docs/compatibility.md) says what that covers.

## [Unreleased]

### Changed

- The READMEs say how to make the first page, what the editor does, its limits, and what was not tested in 1.0.0. The deploy guide says what Hephaestus 1.0.0 does with a domain.

## [1.0.0] - 2026-12-27

The first stable version. From here on, a new 1.x version opens your pages and your database, and keeps the environment variables you set: see [Compatibility](https://github.com/The-Hades-Organization/Itzamna/blob/v1.0.0/docs/compatibility.md).

The database and the pages stay in the format of 0.2.2, so you can go back to it. Before you update, read [Update](https://github.com/The-Hades-Organization/Itzamna/blob/v1.0.0/docs/deploy.md#to-100). If you come from 0.2.1 or older, or from 1.0.0-rc.1, read the [notes of 0.2.2](https://github.com/The-Hades-Organization/Itzamna/releases/tag/v0.2.2) too: they have a security fix, and what to check in the projects you already exported.

These are the changes since 0.2.2. Since 1.0.0-rc.2, only the version and the documentation changed.

### Added

- **Forms that work in the exported project.** The newsletter and contact form blocks send what people type to the server of the project, which keeps it in `data/forms.jsonl`. It sends no email and no notification: you read the file. The README of the project says how, and how to send the data somewhere else. Projects exported by 0.2.2 or older have forms that send nothing, until you export the page again.
- [Compatibility](https://github.com/The-Hades-Organization/Itzamna/blob/v1.0.0/docs/compatibility.md): what stays the same between the versions of 1.x.

### Changed

- The editor is easier to use with the keyboard. Each block has a button that goes to its panel, the focus follows what you move, every button has a name for screen readers, Escape closes the drawers of a small screen, and a closed drawer is out of the way.
- Each release is tried before it is published: in a browser, behind Caddy, with Hephaestus, with databases of the earlier stable releases, and by building an exported project.
- Security fixes now go to the latest 1.x release only, and 0.2.x gets no more of them: see [Supported versions](https://github.com/The-Hades-Organization/Itzamna/blob/v1.0.0/SECURITY.md#supported-versions).

### Fixed

- Two images sent at the same time to the same block are both placed. The second one used to be refused.

### Not tested

- Signing in through the real GitHub, or with the release binary. The tests that sign in use a stand-in for GitHub and a development build, and the one in a browser does not run in CI.
- A Vimeo video with a password, and casting a video to a TV. The player does not have the permission that a page gives for casting.
- The editor with a real screen reader. The tests use the keyboard and check the names of the buttons.
- The volume that keeps the forms of an exported project on Fly.io.
- The Docker image and the Render blueprint of this repository, in this version. CI does not build them.

## [1.0.0-rc.2] - 2026-12-27

The second release candidate for 1.0, with what changed in 0.2.2. The database and the pages do not change. The [notes of the release](https://github.com/The-Hades-Organization/Itzamna/releases/tag/v1.0.0-rc.2) say who should update, and what to check in the projects you already exported.

### Changed

- The video in a page runs with the permissions a player needs, and no others.

### Fixed

- Each field takes the addresses that make sense in it. Videos and images take `http`, `https` and paths, images also take `data:image/`, and links take those of a site, `mailto:`, `tel:` and anchors. Any other counts as an empty field, also in pages you already saved.

## [1.0.0-rc.1] - 2026-12-27

A release candidate for 1.0: what changes until then are fixes. The database and the pages stay in the format of 0.2.1, so you can go back to it. Before you update from 0.2.0 or earlier, read [Update](https://github.com/The-Hades-Organization/Itzamna/blob/v1.0.0-rc.1/docs/deploy.md#update).

### Added

- **Forms that work in the exported project.** The newsletter and contact form blocks send what people type to the server of the project, which keeps it in `data/forms.jsonl`. The README of the project says how to read it and how to send it somewhere else. The panel of both blocks says so before you export. Until now these forms sent nothing.
- [Compatibility](https://github.com/The-Hades-Organization/Itzamna/blob/v1.0.0-rc.1/docs/compatibility.md): what stays the same between the versions of 1.x.

### Changed

- The editor is easier to use with the keyboard and a screen reader. Each block has a button that goes to its panel, the focus follows what you move, every button has a name, Escape closes the drawers of a small screen, and a closed drawer is out of the way.
- Each release is tried before it is published: in a browser, behind Caddy, with Hephaestus, with databases of the earlier releases, and by building an exported project.

### Fixed

- Two images sent at the same time to the same block are both placed. The second one used to be refused.

## [0.2.2] - 2026-12-27

The database and the pages do not change. The [notes of the release](https://github.com/The-Hades-Organization/Itzamna/releases/tag/v0.2.2) say who should update, and what to check in the projects you already exported.

### Changed

- The video in a page runs with the permissions a player needs, and no others.

### Fixed

- Each field takes the addresses that make sense in it. Videos and images take `http`, `https` and paths, images also take `data:image/`, and links take those of a site, `mailto:`, `tel:` and anchors. Any other counts as an empty field, also in pages you already saved.

## [0.2.1] - 2026-12-27

**If you open Itzamna by a name or an address other than `localhost` or the one in `PUBLIC_URL`, set `ALLOWED_HOSTS` before you update.** See [Host names](https://github.com/The-Hades-Organization/Itzamna/blob/v0.2.1/docs/deploy.md#host-names). The database does not change.

This is a security release. The [notes of the release](https://github.com/The-Hades-Organization/Itzamna/releases/tag/v0.2.1) say who is affected.

### Added

- `ALLOWED_HOSTS`, with the names the server answers to besides `localhost` and the one in `PUBLIC_URL`. A request to any other gets an answer that says what to set.

### Changed

- What the server keeps in memory has a limit for all clients together, and not only for each one. Connections, headers and the number of items in a page have limits too. See [Environment variables](https://github.com/The-Hades-Organization/Itzamna/blob/v0.2.1/docs/deploy.md#environment-variables).
- A page that could not be sent in time is saved again without waiting for the next edit.

## [0.2.0] - 2026-12-27

Images can be uploaded, and saved pages say which format they have. Pages from 0.1.0 are upgraded when you open them. Before you update, copy the database: see [Update](https://github.com/The-Hades-Organization/Itzamna/blob/v0.2.0/docs/deploy.md#update).

### Added

- **Images.** A button in the image fields sends a PNG, JPEG, GIF or WebP file, up to 2 MB. The type comes from the content, and SVG is refused. Images are stored in the database, so backups have them, and the exported project has those of the page. Each account only sees its own, and the server does not show them to other sites.
- **Limits for images.** By size and for the whole server, and with accounts also by account and by address, each with a variable. Uploads start on only with accounts or when the server listens only on its own machine; `IMAGE_UPLOADS` changes that. An image that no page has used for 7 days is deleted.
- **Format of the pages.** The database and the drafts in the browser carry a format version. Pages without one, from 0.1.0, are upgraded when they are opened and written in the new format when they are saved.
- An update guide, with what to know before you go back to an older version.

### Changed

- A page or a database in a format newer than the server knows is refused with a clear message, and left as it is.
- **Security.** One address can have only 8 requests with a large body under way, and a body has 3 minutes to arrive, with no more than 20 seconds without data. Version 0.1.0 limits the size of a body, but not these, so slow requests could take much of the memory of the server. Update if other people can reach yours.

### Fixed

- Tests that start several servers could stop each other.
- The browser test of drag and drop looks for the right marker.

## [0.1.0] - 2026-12-27

First release. By default there is no authentication: see the warning in the README before you expose the server.

### Added

- **Editor.** Canvas with drag and drop, inline text editing, an inspector for block properties and the theme, undo and redo, and desktop, tablet and phone previews. On small screens the palette and the inspector become drawers.
- **Blocks.** 22 blocks in five groups: essentials, content, conversion, social proof and media.
- **Pages.** Several pages in one SQLite database, saved automatically. Switching pages keeps an edit that was still waiting to be saved, and closing the tab asks first.
- **Accounts.** With `AUTH_MODE=accounts`, people sign in with GitHub and only see their own pages, in any browser. Without signing in, a draft stays in the browser and moves to the account later. There are limits per account and per address. The default is still a single set of pages with no login.
- **Deleting.** A button deletes the open page, after asking.
- **Backups.** With `BACKUP_DIR` set, the server makes periodic copies of the database.
- **Languages.** The interface in English and Brazilian Portuguese, and a language for each page, declared in the exported HTML.
- **Export.** A zip with a complete cargo-leptos + Axum project, with optional Docker, Compose and Fly.io files.
- **Deploy.** A script that builds a self-contained Linux binary, a Hephaestus app description, a Dockerfile and a Render blueprint. `HOST` chooses the interface to listen on.
- **Security.** Requests from other sites cannot write, pages cannot be framed, and answers with somebody's pages are not cached.
- **Repository.** English documentation with a Brazilian Portuguese README, contribution and security guides, MIT license, issue and pull request templates, CI and Dependabot.
- **Releases.** A `v*` tag builds the Linux x86_64 binary, runs it, and publishes it with `SHA256SUMS`.
- Link to the website in both READMEs.
