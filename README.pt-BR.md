<p align="center">
  <img src="assets/banner.svg" alt="Itzamna: arraste os blocos, fique com o código. Construtor visual de páginas que exporta um projeto Leptos + Axum completo." width="100%">
</p>

# Itzamna

[![CI](https://github.com/The-Hades-Organization/Itzamna/actions/workflows/ci.yml/badge.svg)](https://github.com/The-Hades-Organization/Itzamna/actions/workflows/ci.yml)
[![Licença: MIT](https://img.shields.io/badge/licen%C3%A7a-MIT-blue.svg)](LICENSE)
![Rust nightly](https://img.shields.io/badge/rust-nightly-orange.svg)

[English](README.md) · **Português (Brasil)**

O Itzamna é um construtor visual de landing pages escrito em Rust. Você arrasta blocos para o canvas, edita os textos direto na página, ajusta o tema e exporta um projeto [Leptos](https://leptos.dev) + Axum completo, para compilar, alterar e hospedar onde quiser.

É para quem programa em Rust, quer montar a página visualmente e, no fim, ficar com código comum na mão. O projeto exportado não depende de um Itzamna rodando.

[Site](https://itzamna-hades.vercel.app/pt-br/) · [Arquitetura](docs/architecture.md) · [Deploy](docs/deploy.md) · [Como contribuir](CONTRIBUTING.md#contribuindo-com-o-itzamna) · [Changelog](CHANGELOG.md)

> [!WARNING]
> **Por padrão, o Itzamna não tem autenticação** (`AUTH_MODE=shared`). Quem alcança o servidor consegue ler, alterar, apagar e exportar todas as páginas, então use esse modo só na sua máquina ou numa rede de confiança. Com a variável `PORT` definida, o servidor passa a escutar em todas as interfaces de rede, e não só em `127.0.0.1`; acrescente `HOST=127.0.0.1` para mantê-lo local.
>
> Para abrir à internet, use `AUTH_MODE=accounts`: cada pessoa entra com o GitHub e só vê as próprias páginas. Veja [Contas](#contas).

> [!NOTE]
> O Itzamna está perto da 1.0: a 1.0.0-rc.2 é uma candidata a lançamento, na [página de versões](https://github.com/The-Hades-Organization/Itzamna/releases), e o binário da release, abaixo, é a última versão estável. Uma versão nova converte as páginas salvas pelas anteriores, e, a partir da 0.2.0, uma versão antiga recusa as páginas que não conhece. Antes de atualizar, pare o Itzamna e copie o banco: veja [Update](docs/deploy.md#update), em inglês.
>
> - **Funciona hoje:** os 22 blocos, a edição de texto na própria página, arrastar e soltar, temas, desfazer e refazer, envio de imagens, salvamento automático em SQLite, várias páginas, contas com login pelo GitHub, prévia de desktop, tablet e celular e a exportação do projeto.
> - **Em aberto:** outras formas de entrar além do GitHub. No projeto exportado, os blocos de captura de e-mail e de formulário de contato guardam o que as pessoas enviam num arquivo do seu servidor e não avisam ninguém.

## Como rodar

### Com o binário da release

A [release mais recente](https://github.com/The-Hades-Organization/Itzamna/releases/latest) traz um arquivo único para Linux x86_64, com tudo dentro. Ele precisa da glibc 2.34 ou mais nova, como a do Debian 12 e a do Ubuntu 22.04.

```sh
base=https://github.com/The-Hades-Organization/Itzamna/releases/download/v0.2.2
curl -fL --remote-name-all "$base/itzamna-0.2.2-x86_64" "$base/SHA256SUMS"
sha256sum --check SHA256SUMS
chmod +x itzamna-0.2.2-x86_64
./itzamna-0.2.2-x86_64       # http://127.0.0.1:3000
```

Assim ele abre no modo padrão, que não tem login e só escuta na sua máquina. Para usar outra porta e continuar local, defina as duas variáveis: `HOST=127.0.0.1 PORT=8080 ./itzamna-0.2.2-x86_64`. Leia o aviso acima antes de abrir para outras pessoas. Para abri-lo por um nome ou endereço que não seja `localhost`, defina `ALLOWED_HOSTS`: veja [Host names](docs/deploy.md#host-names), em inglês.

### A partir do código

Em outros sistemas, ou para mexer no código, você precisa do [rustup](https://rustup.rs) e do Node.js 20 ou mais novo (para o Tailwind CSS). O `rust-toolchain.toml` fixa a toolchain nightly e o target wasm.

```sh
rustup toolchain install     # instala o que o rust-toolchain.toml fixa
cargo install --locked cargo-leptos
npm install
cargo leptos watch           # http://127.0.0.1:3000
```

### Onde ficam as páginas

O banco, `data/page-builder.db`, é criado na primeira execução, na pasta em que você inicia o Itzamna. Para guardá-lo em outro lugar, defina `DATABASE_URL`, por exemplo `sqlite:///var/data/page-builder.db`.

## Blocos

| Grupo | Blocos |
|---|---|
| Essenciais | Navegação, hero, benefícios, chamada para ação, rodapé |
| Conteúdo | Perguntas frequentes, lista de itens, números, texto, comparativo, abas de recursos, passo a passo, texto com imagem, citação |
| Conversão | Planos, captura de e-mail, formulário de contato |
| Prova social | Depoimentos, logos de clientes, equipe |
| Mídia | Galeria, vídeo |

## O que você exporta

O botão de exportar baixa um zip com um projeto cargo-leptos. O `src/page.rs` traz a sua página, um componente por bloco com as props por extenso, e o `crates/pb_blocks` traz o código dos blocos. Uma caixa de seleção acrescenta `Dockerfile`, `docker-compose.yml` e `fly.toml`.

O canvas e a página exportada usam o mesmo crate `pb_blocks`, então o markup de cada bloco existe uma vez só. A página de [arquitetura](docs/architecture.md) explica essa e as outras decisões de projeto.

## Contas

Com `AUTH_MODE=accounts`, a página pertence à conta que a criou e ninguém mais consegue abri-la. A conta é um usuário do GitHub: a mesma pessoa encontra as mesmas páginas em qualquer navegador. O Itzamna não pede nenhuma permissão ao GitHub e guarda só o id numérico e o login do usuário.

Sem entrar, dá para experimentar o editor e exportar o resultado. Esse rascunho fica no navegador e vai para a conta quando você entra. Para enviar imagens, é preciso ter uma conta. Nenhuma página é apagada sozinha: só o dono apaga.

Quem perde o acesso ao usuário do GitHub perde o acesso às páginas daqui. Exporte as que importam.

O [guia de deploy](docs/deploy.md#accounts-with-github), em inglês, mostra como ligar.

## Idiomas

O editor está disponível em inglês e em português do Brasil. Vale o idioma escolhido na barra superior, depois o que o navegador pede e, por fim, o inglês.

Páginas e blocos novos nascem no idioma da interface. Trocar o idioma não traduz o que já foi escrito. Cada página também tem um idioma próprio, definido na aba Tema e declarado no HTML exportado. Páginas salvas antes dessa opção abrem como português do Brasil.

A documentação em `docs/` é em inglês.

## Estrutura

| Caminho | O que tem |
|---|---|
| `crates/pb_model` | O documento, o tema e as props de cada bloco. Sem dependência de UI. |
| `crates/pb_blocks` | Os blocos e as primitivas de UI, compartilhados com o projeto exportado. |
| `crates/pb_export` | Geração do `src/page.rs` e do zip. Só no servidor. |
| `crates/pb_i18n` | Os textos do editor em cada idioma. |
| `src/editor` | Paleta, canvas, arrastar e soltar, inspetor, barra superior. |
| `src/state` | Estado do editor e histórico de desfazer. |
| `src/api` | Server functions: o que o navegador pode pedir ao servidor. |
| `src/server` | Rotas, controle de acesso, login, persistência em SQLite e backups. |
| `tests/e2e` | Testes de navegador (Puppeteer). |
| `tests/release` | Scripts que testam o binário de release no CI. |

## Testes

```sh
cargo test -p pb_model -p pb_blocks -p pb_export -p pb_i18n
cargo test -p itzamna --no-default-features --features ssr   # servidor e estado do editor
cargo test -p pb_export -- --ignored     # compila e roda um projeto exportado; leva minutos
```

Hidratação, arrastar e soltar, edição na página, salvamento automático, contas e troca de idioma precisam de um navegador de verdade: veja [tests/e2e](tests/e2e/README.md).

## Deploy

Você pode hospedar o binário da release. O repositório também traz o script que o gera, um `Dockerfile` e um blueprint do Render. A página de [deploy](docs/deploy.md) explica a hospedagem e como manter o arquivo SQLite entre um deploy e outro. Antes, leia o aviso no começo desta página.

## Compatibilidade

[docs/compatibility.md](docs/compatibility.md), em inglês, diz o que as versões 1.x mantêm: páginas, banco, variáveis de ambiente e projetos exportados.

## Como contribuir

Issues e pull requests são bem-vindos em português ou inglês. Leia antes o [CONTRIBUTING.md](CONTRIBUTING.md#contribuindo-com-o-itzamna) e reporte vulnerabilidades de forma privada, como descreve o [SECURITY.md](SECURITY.md#política-de-segurança).

## Licença e créditos

O Itzamna sai sob a [licença MIT](LICENSE), que vale também para os crates copiados para os projetos exportados.

As classes Tailwind de alguns componentes de UI vêm do [rust-ui](https://rust-ui.com) (MIT), os ícones do [Lucide](https://lucide.dev) (ISC) e os logos das redes sociais do [Simple Icons](https://simpleicons.org) (CC0). Os avisos de licença estão em [docs/third-party.md](docs/third-party.md).
