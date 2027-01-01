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

[Site](https://itzamna-hades.vercel.app/pt-br/) · [Arquitetura](docs/architecture.md) · [Deploy](docs/deploy.md) · [Compatibilidade](docs/compatibility.md) · [Segurança](SECURITY.md#política-de-segurança) · [Como contribuir](CONTRIBUTING.md#contribuindo-com-o-itzamna) · [Changelog](CHANGELOG.md)

> [!WARNING]
> **Por padrão, o Itzamna não tem autenticação** (`AUTH_MODE=shared`). Quem alcança o servidor consegue ler, alterar, apagar e exportar todas as páginas, então use esse modo só na sua máquina ou numa rede de confiança. Com a variável `PORT` definida, o servidor passa a escutar em todas as interfaces de rede, e não só em `127.0.0.1`; acrescente `HOST=127.0.0.1` para mantê-lo local.
>
> Para abrir à internet, use `AUTH_MODE=accounts`: cada pessoa entra com o GitHub e só vê as próprias páginas. Veja [Contas](#contas).

> [!NOTE]
> A 1.0.0 é a primeira versão estável. As próximas versões 1.x continuam abrindo as suas páginas e o seu banco: veja [Compatibilidade](#compatibilidade). O que ele não faz e o que não foi testado está em [Limites](#limites).

Se esta ferramenta foi útil para você, considere deixar uma ⭐: ajuda outras pessoas a encontrá-la.

## Como rodar

### Com o binário da release

A [release mais recente](https://github.com/The-Hades-Organization/Itzamna/releases/latest) traz um arquivo único para Linux x86_64, com tudo dentro. Ele precisa da glibc 2.34 ou mais nova, como a do Debian 12 e a do Ubuntu 22.04.

```sh
base=https://github.com/The-Hades-Organization/Itzamna/releases/download/v1.0.0
curl -fL --remote-name-all "$base/itzamna-1.0.0-x86_64" "$base/SHA256SUMS"
sha256sum --check SHA256SUMS
chmod +x itzamna-1.0.0-x86_64
./itzamna-1.0.0-x86_64       # http://127.0.0.1:3000
```

Assim ele abre no modo padrão, que não tem login e só escuta na sua máquina. Para usar outra porta e continuar local, defina as duas variáveis: `HOST=127.0.0.1 PORT=8080 ./itzamna-1.0.0-x86_64`. Leia o aviso acima antes de abrir para outras pessoas. Para abri-lo por um nome ou endereço que não seja `localhost`, defina `ALLOWED_HOSTS`: veja [Host names](docs/deploy.md#host-names), em inglês.

### A partir do código

Em outros sistemas, ou para mexer no código, você precisa do [rustup](https://rustup.rs) e do Node.js 20 ou mais novo (para o Tailwind CSS). O `rust-toolchain.toml` fixa a toolchain nightly e o target wasm.

```sh
rustup toolchain install     # instala o que o rust-toolchain.toml fixa
cargo install --locked cargo-leptos
npm install
cargo leptos watch           # http://127.0.0.1:3000
```

### A primeira página

O editor abre com uma página de exemplo. Arraste um bloco da esquerda para ela ou clique nele para colocá-lo no fim. Para mudar um texto, clique nele: Enter confirma e Escape cancela. O painel da direita traz as propriedades do bloco selecionado e, na aba Tema, as cores, a fonte e o modo escuro. A página é salva sozinha. O botão **Exportar** baixa o projeto.

No celular, os blocos e o painel abrem como gavetas: toque num bloco para colocá-lo na página e use os botões de seta dele para mudá-lo de lugar.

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

## O que o editor faz

- **Páginas.** Várias no mesmo banco, salvas enquanto você edita, com desfazer e refazer.
- **Prévias.** A página como ela aparece no desktop, no tablet e no celular.
- **Tema.** Cor da marca, tons neutros, arredondamento, fonte e modo escuro, com seis combinações de cores prontas para começar.
- **Imagens.** PNG, JPEG, GIF e WebP, com até 2 MB cada por padrão. Elas ficam no banco e vão para o projeto exportado. O envio começa desligado num servidor sem contas que escuta além da própria máquina: veja [Images](docs/deploy.md#images), em inglês.
- **Teclado.** Cada bloco tem um botão que leva ao painel dele, e o foco acompanha o que você move.
- **Backups.** Com `BACKUP_DIR` definido, o servidor copia o banco para lá sozinho: veja [Backups](docs/deploy.md#backups), em inglês.

## O que você exporta

O botão de exportar baixa um zip com um projeto cargo-leptos. O `src/page.rs` traz a sua página, um componente por bloco com as props por extenso, e o `crates/pb_blocks` traz o código dos blocos. Uma caixa de seleção, marcada por padrão, acrescenta `Dockerfile`, `docker-compose.yml` e `fly.toml`.

Para rodá-lo, você precisa do rustup, do cargo-leptos e do Node.js 20 ou mais novo, como em [A partir do código](#a-partir-do-código). O `README.md` do zip, em inglês, traz os comandos.

O que as pessoas enviam pelos blocos de captura de e-mail e de formulário de contato fica no seu servidor, em `data/forms.jsonl`. O projeto não manda e-mail nem avisa ninguém: você lê o arquivo ou muda o `src/forms.rs` para mandar os dados a outro lugar. No Fly.io, crie antes um volume, senão os formulários se perdem: o README do zip mostra como. Nos projetos exportados pela 0.2.2 ou por versões anteriores, os formulários não enviam nada até você exportar a página de novo.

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

Você pode hospedar o binário da release, sozinho ou com o [Hephaestus](https://github.com/The-Hades-Organization/Hephaestus). O repositório também traz um `Dockerfile` e um blueprint do Render, que o CI não monta. O [guia de deploy](docs/deploy.md), em inglês, explica todos esses caminhos, cada variável de ambiente e como atualizar. Antes, leia o aviso no começo desta página.

## Limites

- O binário da release é só para Linux x86_64. Nos outros sistemas, é preciso compilar o código.
- Com contas, só dá para entrar pelo GitHub.
- Duas abas ou duas pessoas editando a mesma página sobrescrevem uma à outra: vale o último salvamento.
- Um projeto exportado não volta para o editor. Exportar de novo cria outro projeto, sem as mudanças que você fez no anterior.
- As páginas exportadas com a Inter, a fonte padrão, carregam essa fonte do Google Fonts. As outras três opções não carregam nada de fora.

**Sem teste na 1.0.0:**

- O login pelo GitHub de verdade ou com o binário da release. Os testes usam um substituto do GitHub e uma compilação de desenvolvimento.
- A imagem Docker e o blueprint do Render deste repositório.
- O volume que guarda os formulários de um projeto exportado no Fly.io.
- O editor com um leitor de tela de verdade.
- Vídeos do Vimeo com senha e a transmissão de um vídeo para a TV.

## Compatibilidade

[docs/compatibility.md](docs/compatibility.md), em inglês, tem os detalhes. Em resumo, toda versão 1.x:

- abre as páginas e o banco de qualquer versão anterior, inclusive as 0.x;
- mantém os nomes e o significado das variáveis de ambiente;
- não mexe nos projetos que você exportou, que não dependem do Itzamna.

Antes de atualizar, pare o Itzamna e copie o banco: veja [Update](docs/deploy.md#update), em inglês. Dá para voltar a uma versão mais antiga enquanto o formato do banco for o mesmo, como da 1.0.0 para a 0.2.2.

As correções de segurança saem só para a 1.x mais recente: veja o [SECURITY.md](SECURITY.md#versões-suportadas).

## Como contribuir

Issues e pull requests são bem-vindos em português ou inglês. Leia antes o [CONTRIBUTING.md](CONTRIBUTING.md#contribuindo-com-o-itzamna) e reporte vulnerabilidades de forma privada, como descreve o [SECURITY.md](SECURITY.md#política-de-segurança).

## Licença e créditos

O Itzamna sai sob a [licença MIT](LICENSE), que vale também para os crates copiados para os projetos exportados.

As classes Tailwind de alguns componentes de UI vêm do [rust-ui](https://rust-ui.com) (MIT), os ícones do [Lucide](https://lucide.dev) (ISC) e os logos das redes sociais do [Simple Icons](https://simpleicons.org) (CC0). Os avisos de licença estão em [docs/third-party.md](docs/third-party.md).
