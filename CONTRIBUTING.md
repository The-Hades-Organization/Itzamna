# Contributing to Itzamna

**English** · [Português (Brasil)](#contribuindo-com-o-itzamna)

Thanks for your interest. Issues and pull requests are welcome in English or Brazilian Portuguese.

## Before you start

- For a bug, open an issue with the steps that reproduce it, what happened, what you expected, and your browser. For an export problem, include the generated `src/page.rs` or the compiler error.
- For a new block or a behavior change, open an issue first so we can agree on the design before you write code.
- Security problems go through [SECURITY.md](SECURITY.md), never through a public issue.

## Development

The [quick start](README.md#quick-start) sets up the editor. [docs/architecture.md](docs/architecture.md) explains how the crates fit together.

The commands CI runs:

```sh
cargo fmt --all --check
cargo clippy --locked -p pb_model -p pb_blocks -p pb_export -p pb_i18n --all-targets -- -D warnings
cargo test --locked -p pb_model -p pb_blocks -p pb_export -p pb_i18n
mkdir -p target/site                              # embed-site needs the directory to exist
cargo clippy --locked -p itzamna --no-default-features --features ssr --all-targets -- -D warnings
cargo clippy --locked -p itzamna --no-default-features --features embed-site --all-targets -- -D warnings
cargo test --locked -p itzamna --no-default-features --features embed-site
cargo clippy --locked -p itzamna --lib --no-default-features --features hydrate --target wasm32-unknown-unknown -- -D warnings
cargo test --locked -p pb_export -- --ignored     # builds and runs an exported project; takes minutes
cargo deny check                                  # needs cargo-deny
```

A change to the code also builds the release binary and tries it with the scripts of [tests/release](tests/release), which include the [browser tests](tests/e2e/README.md). CI does not run the browser test of accounts, `accounts.mjs`: run it when you change them.

## Changing blocks

- A block is a variant of `BlockKind` and `BlockProps` in `crates/pb_model` and a component in `crates/pb_blocks`. The compiler points to the matches that need the new variant; extend `BlockKind::ALL` by hand.
- `pb_blocks` and `pb_model` are copied into exported projects. When either gains a dependency, add it to `crates/pb_export/src/templates/Cargo.toml.txt` and run the ignored test.
- Use container queries (`@3xl:`) in blocks, not viewport breakpoints (`lg:`).
- Write Tailwind classes out in full. Tailwind does not see a class name assembled at run time.

## Changing the interface text

The strings of the editor live in `crates/pb_i18n`, one file per language. The compiler refuses a language that misses a key.

- **New string:** add the field to `Messages` in `messages.rs` and its text to `en.rs` and `pt_br.rs`, in the same position in the three files. Use `fn` fields for text that carries a value or a plural. In a view, read it with `i18n.text(|m| m.your_key)`.
- **New language:** add a variant to `Locale` in `crates/pb_model/src/locale.rs` and to `Locale::ALL`. The compiler then points to what is missing: the catalog in `crates/pb_i18n`, the starter content in `crates/pb_model/src/starter`, the sentences in `crates/pb_export/src/text.rs` and the code shown in the language selector. Add the catalog to `SOURCES` in the tests of `pb_i18n` by hand.
- `cargo test -p pb_i18n` fails when a text is the same in both languages. If that is right, list its key in `SAME_IN_PORTUGUESE`.

Text that ends up on the page belongs to `crates/pb_model/src/starter`, except the short copy of the items added in the inspector, which is in the catalog.

## Pull requests

- Keep each pull request to one change, with tests for the behavior it adds or fixes.
- Update `docs/` and both READMEs (`README.md` and `README.pt-BR.md`) when you change something they describe, and add a line to `CHANGELOG.md` under `Unreleased`.
- Code, comments and documentation are in English.
- Commit messages are in English and follow `<type>(<scope>): <description>`. The scope is optional, and `type` is one of `feat`, `fix`, `refactor`, `test`, `docs`, `chore`, `ci`, `build` or `perf`.

By contributing you agree that your contribution is licensed under the [MIT License](LICENSE).

---

# Contribuindo com o Itzamna

Issues e pull requests são bem-vindos em português ou inglês.

- **Bug:** abra uma issue com os passos que reproduzem o problema, o que aconteceu, o que era esperado e o seu navegador. Se for na exportação, inclua o `src/page.rs` gerado ou o erro do compilador.
- **Bloco novo ou mudança de comportamento:** abra uma issue antes, para combinarmos o desenho antes do código.
- **Segurança:** pelo [SECURITY.md](SECURITY.md#política-de-segurança), nunca por issue pública.
- **Desenvolvimento:** os comandos que o CI roda estão na seção em inglês acima, e o [docs/architecture.md](docs/architecture.md) explica como os crates se encaixam. Mudanças no código também compilam o binário de release e o testam com os scripts de [tests/release](tests/release), que incluem os [testes de navegador](tests/e2e/README.md). O CI não roda o teste de contas no navegador, `accounts.mjs`: rode-o quando mexer nelas.
- **Blocos:** o `pb_blocks` e o `pb_model` vão copiados para os projetos exportados. Dependência nova num deles entra também em `crates/pb_export/src/templates/Cargo.toml.txt`. Use container queries (`@3xl:`), não breakpoints de viewport (`lg:`), e escreva as classes do Tailwind por extenso.
- **Textos da interface:** ficam em `crates/pb_i18n`, um arquivo por idioma. A seção em inglês acima explica como acrescentar um texto ou um idioma.
- **Pull request:** uma mudança por PR, com testes. Atualize `docs/` e os dois READMEs quando mexer no que eles descrevem e acrescente uma linha ao `CHANGELOG.md` em `Unreleased`. Código, comentários e documentação são em inglês.
- **Commits:** em inglês, no formato `<tipo>(<escopo>): <descrição>`, com escopo opcional e tipo `feat`, `fix`, `refactor`, `test`, `docs`, `chore`, `ci`, `build` ou `perf`.

Ao contribuir, você concorda que sua contribuição fica sob a [licença MIT](LICENSE).
