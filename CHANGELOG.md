# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project aims to follow [Semantic Versioning](https://semver.org/) once it reaches 1.0.

## [Unreleased]

No version has been released yet.

### Added

- **Editor.** Canvas with drag and drop, inline text editing, an inspector for block properties and the theme, undo and redo, and desktop, tablet and phone previews. On small screens the palette and the inspector become drawers.
- **Blocks.** 22 blocks in five groups: essentials, content, conversion, social proof and media.
- **Pages.** Several pages in one SQLite database, saved automatically. Switching pages keeps an edit that was still waiting to be saved, and closing the tab asks first.
- **Languages.** The interface in English and Brazilian Portuguese, and a language for each page, declared in the exported HTML.
- **Export.** A zip with a complete cargo-leptos + Axum project, with optional Docker, Compose and Fly.io files.
- **Deploy.** A script that builds a self-contained Linux binary, a Hephaestus app description, a Dockerfile and a Render blueprint. `HOST` chooses the interface to listen on.
- **Repository.** English documentation with a Brazilian Portuguese README, contribution and security guides, MIT license, issue and pull request templates, CI and Dependabot.
