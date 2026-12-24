# Security policy

**English** · [Português (Brasil)](#política-de-segurança)

**Itzamna has no authentication, by design.** It is built for one person on a trusted machine or network. Anyone who can reach the server can read, change, delete and export every page, so do not expose it to the internet without access control in front of it.

## Reporting a vulnerability

Report it privately through GitHub Security Advisories: **Security → Report a vulnerability** on this repository ([direct link](https://github.com/The-Hades-Organization/Itzamna/security/advisories/new)). Please do not open a public issue, pull request or discussion about it.

Include the commit, the steps that reproduce the problem, what happened and what you expected. We aim to acknowledge reports within 7 days and will keep you informed until a fix is available.

## Supported versions

Itzamna is pre-1.0 and has no published release. Only the latest commit on `main` receives security fixes.

## What is in scope

- **Export:** page content that escapes its string literal and becomes code in the generated project, or a file written outside the project folder when the zip is extracted.
- **Pages:** page content that runs script in the editor or in the exported page.
- **Local use:** a website you visit that reads or changes the pages of an editor running on your machine.
- **Server:** SQL injection, reading files outside the site directory, or a request that crashes the server.

## What is not in scope

- The lack of authentication itself, and what someone with access to the server can do through the editor.
- Changes you make to the exported project, and how you host it.
- Vulnerabilities in a dependency with no way to reach them through Itzamna: report these upstream.

---

# Política de segurança

**O Itzamna não tem autenticação, por decisão de projeto.** Ele é feito para uma pessoa, numa máquina ou rede confiável. Quem alcança o servidor consegue ler, alterar, apagar e exportar todas as páginas, então não o exponha à internet sem um controle de acesso na frente.

## Como reportar uma vulnerabilidade

Reporte de forma privada pelos GitHub Security Advisories: **Security → Report a vulnerability** neste repositório ([link direto](https://github.com/The-Hades-Organization/Itzamna/security/advisories/new)). Não abra issue, pull request nem discussão pública.

Inclua o commit, os passos que reproduzem o problema, o que aconteceu e o que era esperado. A meta é confirmar o recebimento em até 7 dias e manter você informado até a correção sair.

## Versões suportadas

O Itzamna está antes da 1.0 e não tem release publicada. Só o último commit da `main` recebe correções de segurança.

## O que está no escopo

- **Exportação:** conteúdo da página que escapa do literal de texto e vira código no projeto gerado, ou arquivo gravado fora da pasta do projeto ao extrair o zip.
- **Páginas:** conteúdo da página que executa script no editor ou na página exportada.
- **Uso local:** site visitado por você que lê ou altera as páginas de um editor rodando na sua máquina.
- **Servidor:** injeção de SQL, leitura de arquivos fora do diretório do site ou requisição que derruba o servidor.

## O que fica fora do escopo

- A falta de autenticação em si, e o que alguém com acesso ao servidor consegue fazer pelo editor.
- As mudanças que você faz no projeto exportado e a forma como o hospeda.
- Vulnerabilidades numa dependência sem caminho de alcance pelo Itzamna: reporte ao projeto de origem.
