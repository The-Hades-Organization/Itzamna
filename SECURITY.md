# Security policy

**English** · [Português (Brasil)](#política-de-segurança)

**By default Itzamna has no authentication.** The `shared` mode is built for one person on a trusted machine or network. Anyone who can reach the server can read, change, delete and export every page, so do not expose it to the internet.

**With `AUTH_MODE=accounts`** people sign in with GitHub, and each account reaches only its own pages. That is the mode for a public address, behind HTTPS. Whoever runs the server can read every page.

## Reporting a vulnerability

Report it privately through GitHub Security Advisories: **Security → Report a vulnerability** on this repository ([direct link](https://github.com/The-Hades-Organization/Itzamna/security/advisories/new)). Please do not open a public issue, pull request or discussion about it.

Include the version or the commit, the steps that reproduce the problem, what happened and what you expected. We aim to acknowledge reports within 7 days and will keep you informed until a fix is available.

## Supported versions

| Version | Security fixes |
|---|---|
| Latest 1.x release | Yes |
| Older 1.x releases | No: update to the latest one |
| 0.x and the 1.0.0 release candidates | No, since 1.0.0 |

Security fixes go to `main` and to a new 1.x release. There will be no more 0.2.x releases. Version 1.0.0 opens the same database, and [Update](docs/deploy.md#to-100) says what to check when you come from 0.2.x.

## What is in scope

- **Accounts:** reading, changing, deleting or exporting the page or an image of another account, learning that it exists, signing somebody into an account that is not theirs, or using a session that ended.
- **Export:** page content that escapes its string literal and becomes code in the generated project, or a file written outside the project folder when the zip is extracted.
- **Pages:** page content that runs script in the editor or in the exported page.
- **Local use:** a website you visit that reads or changes the pages of an editor running on your machine.
- **Server:** SQL injection, reading files outside the site directory, or a request that crashes the server.

## What is not in scope

- In the `shared` mode, the lack of authentication itself and what someone with access to the server can do through the editor.
- Using up the limits of a server from many addresses.
- Changes you make to the exported project, and how you host it.
- Vulnerabilities in a dependency with no way to reach them through Itzamna: report these upstream.

---

# Política de segurança

**Por padrão, o Itzamna não tem autenticação.** O modo `shared` é feito para uma pessoa, numa máquina ou rede confiável. Quem alcança o servidor consegue ler, alterar, apagar e exportar todas as páginas, então não o exponha à internet.

**Com `AUTH_MODE=accounts`**, as pessoas entram com o GitHub e cada conta só alcança as próprias páginas. É o modo para um endereço público, atrás de HTTPS. Quem administra o servidor consegue ler todas as páginas.

## Como reportar uma vulnerabilidade

Reporte de forma privada pelos GitHub Security Advisories: **Security → Report a vulnerability** neste repositório ([link direto](https://github.com/The-Hades-Organization/Itzamna/security/advisories/new)). Não abra issue, pull request nem discussão pública.

Inclua a versão ou o commit, os passos que reproduzem o problema, o que aconteceu e o que era esperado. A meta é confirmar o recebimento em até 7 dias e manter você informado até a correção sair.

## Versões suportadas

| Versão | Correções de segurança |
|---|---|
| A 1.x mais recente | Sim |
| Outras 1.x | Não: atualize para a mais recente |
| 0.x e as candidatas da 1.0.0 | Não, desde a 1.0.0 |

As correções de segurança entram na `main` e numa release nova da série 1.x. Não haverá outras versões 0.2.x. A 1.0.0 abre o mesmo banco, e [Update](docs/deploy.md#to-100), em inglês, diz o que conferir ao sair da 0.2.x.

## O que está no escopo

- **Contas:** ler, alterar, apagar ou exportar a página ou uma imagem de outra conta, descobrir que ela existe, fazer alguém entrar numa conta que não é a dele ou usar uma sessão encerrada.
- **Exportação:** conteúdo da página que escapa do literal de texto e vira código no projeto gerado, ou arquivo gravado fora da pasta do projeto ao extrair o zip.
- **Páginas:** conteúdo da página que executa script no editor ou na página exportada.
- **Uso local:** site visitado por você que lê ou altera as páginas de um editor rodando na sua máquina.
- **Servidor:** injeção de SQL, leitura de arquivos fora do diretório do site ou requisição que derruba o servidor.

## O que fica fora do escopo

- No modo `shared`, a falta de autenticação em si e o que alguém com acesso ao servidor consegue fazer pelo editor.
- Esgotar os limites de um servidor a partir de muitos endereços.
- As mudanças que você faz no projeto exportado e a forma como o hospeda.
- Vulnerabilidades numa dependência sem caminho de alcance pelo Itzamna: reporte ao projeto de origem.
