# Compatibility

What stays the same between the versions of Itzamna 1.x, and what can change. Every version of the 1.x series can
replace the one before it with the steps in [Update](deploy.md#update). A change that breaks something listed here as
kept waits for 2.0.

| | Kept in 1.x | Can change |
|---|---|---|
| [Pages](#pages) | A page saved by any earlier release opens | The format number, which only goes up |
| [Database](#database) | A database written by any earlier release opens | Tables, columns and indexes |
| [Environment variables](#environment-variables) | Names, meaning and accepted values | New variables, and higher default limits |
| [Exported projects](#exported-projects) | A project you exported needs nothing from Itzamna | What the next export contains |

## Pages

A page is saved as JSON with a `format` number. This version writes format 2 and reads 1 and 2. Format 1 is what 0.1.0
wrote, without a number.

- An old page is upgraded in memory when it is opened and written in the new format at its next save. The pages and
  drafts kept in a browser go through the same steps.
- A version that finds a page in a format newer than its own refuses to open it and changes nothing.
- The JSON is not an interface for other programs. New blocks and fields can appear in any version.

## Database

The database is one SQLite file with a schema number in `user_version`. All releases so far use schema 1, and 0.1.0
opens what this version writes.

- The server brings the file up to date when it starts, in one transaction. An interruption leaves it as it was.
- The number only goes up when an older version would damage or misread the file. An older version then refuses to
  open it. The [update notes](deploy.md#update) of a release say when that happens, because going back then takes the
  copy you made before the update.
- A backup is a database like any other, so all of this applies to it.
- The tables are not an interface for other programs.

## Environment variables

The variables are listed in [Environment variables](deploy.md#environment-variables). In 1.x, none of them is removed
or renamed, and no value accepted today changes its meaning. A limit you set is respected as it is. Default limits do
not get lower.

## Exported projects

The zip is an ordinary Cargo project. It includes the source of the components it uses, and never contacts Itzamna, so
updating or removing Itzamna does not affect it.

- `rust-toolchain.toml` pins the compiler. The zip has no `Cargo.lock`: your first build writes one with the newest
  compatible dependencies. Commit it, so that later builds use the same ones.
- Itzamna does not import a project back. Exporting the page again makes a new project, without the changes you made to
  the old one.
- The files, the names of the components and their props can differ between the exports of two versions.
- What people send with the forms stays in the format of the project you deployed, described in its README.

## What is not covered

- **The HTTP API.** The paths under `/api` are for the editor of the same version, and change with each build. Reload
  the tabs that were open during an update.
- **`/images` and `/export`.** The addresses of images saved in pages keep working. The rest of the requests and answers
  can change.
- **The interface.** Texts, layout and keyboard shortcuts.
- **The crates of this repository.** They are not published, and have no stable Rust API.
- **Log messages.**
