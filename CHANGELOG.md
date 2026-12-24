# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project aims to follow [Semantic Versioning](https://semver.org/) once it reaches 1.0.

## [Unreleased]

## [0.1.0] - 2026-12-24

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
