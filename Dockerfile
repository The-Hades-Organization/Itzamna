# syntax=docker/dockerfile:1
#
# Imagem de producao do page-builder (usada pelo Render via render.yaml).
#
# A stage de build parte do Node, e nao do Rust: o Tailwind v4 exige Node >= 20
# e o que o Debian empacota fica atras disso, enquanto instalar Rust em cima do
# Node e' uma linha de rustup. A versao do Rust nao vem da imagem — vem do
# rust-toolchain.toml do repositorio, que e' quem pina o nightly.
#
# O cache e' por camada do Docker, que e' o que o Render guarda entre deploys.
# Ver DEPLOY.md, "O que o Dockerfile faz, e por que".

# ----------------------------------------------------------------- base ------
FROM node:22-bookworm-slim AS base

RUN apt-get update && apt-get install -y --no-install-recommends \
      build-essential ca-certificates curl xz-utils \
    && rm -rf /var/lib/apt/lists/*

ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --no-modify-path --profile minimal --default-toolchain none

WORKDIR /app

# A toolchain vem antes do codigo-fonte de proposito: baixar o nightly pinado e
# o target wasm e' o passo mais lento do build e so' precisa ser refeito quando
# o rust-toolchain.toml muda. `rustup show` instala o que o arquivo declara.
COPY rust-toolchain.toml ./
RUN rustup show

# Binarios prontos. Compilar qualquer um dos dois da fonte custaria minutos de
# CPU em cada deploy; as versoes sao fixas para o build ser reprodutivel.
ARG CARGO_CHEF_VERSION=0.1.78
RUN curl -sSfL "https://github.com/LukeMathWalker/cargo-chef/releases/download/v${CARGO_CHEF_VERSION}/cargo-chef-x86_64-unknown-linux-musl.tar.xz" \
      | tar xJ -C /usr/local/bin --strip-components=1 \
          "cargo-chef-x86_64-unknown-linux-musl/cargo-chef" \
    && cargo chef --version

# ---------------------------------------------------------------- plano ------
# Le so' os manifestos e produz uma receita: a lista de dependencias, sem nada
# do codigo do projeto. E' o que permite cachear a compilacao das dependencias
# numa camada que nao invalida a cada linha alterada em src/.
FROM base AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ---------------------------------------------------------------- build ------
FROM base AS builder

ARG CARGO_LEPTOS_VERSION=0.3.7
RUN curl -sSfL "https://github.com/leptos-rs/cargo-leptos/releases/download/v${CARGO_LEPTOS_VERSION}/cargo-leptos-x86_64-unknown-linux-musl.tar.gz" \
      | tar xz -C /usr/local/bin --strip-components=1 \
          "cargo-leptos-x86_64-unknown-linux-musl/cargo-leptos" \
    && cargo-leptos --version

# O cargo-leptos chama o Tailwind por node_modules/.bin/tailwindcss; sem este
# passo ele nao encontra o CLI e a folha de estilo sai vazia.
COPY package.json package-lock.json ./
RUN npm ci

# Compila as dependencias. Esta camada so' e' refeita quando a receita muda —
# isto e', quando um Cargo.toml ou o Cargo.lock mudam.
#
# Sao duas cozidas porque o cargo-leptos compila duas vezes, com combinacoes
# diferentes de feature, perfil e alvo. Os parametros abaixo espelham exatamente
# os que ele usa; qualquer divergencia faria o cargo considerar os artefatos
# invalidos e recompilar tudo do zero, deixando o cache sem efeito nenhum.
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --no-default-features --features ssr --recipe-path recipe.json
RUN CARGO_TARGET_DIR=/app/target/front cargo chef cook \
      --profile wasm-release --target wasm32-unknown-unknown \
      --no-default-features --features hydrate --recipe-path recipe.json

COPY . .
RUN cargo leptos build --release

# -------------------------------------------------------------- runtime ------
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/page_builder ./page_builder
COPY --from=builder /app/target/site ./site

# get_configuration(None) le a configuracao destas variaveis: no container nao
# existe Cargo.toml de onde herda-las.
ENV LEPTOS_ENV=PROD \
    LEPTOS_OUTPUT_NAME=page_builder \
    LEPTOS_SITE_ROOT=./site \
    LEPTOS_SITE_PKG_DIR=pkg \
    LEPTOS_SITE_ADDR=0.0.0.0:3000

# Caminho pensado para receber um disco persistente montado em /var/data. Sem
# disco o diretorio existe assim mesmo, mas e' efemero — veja DEPLOY.md.
ENV DATABASE_URL=sqlite:///var/data/page-builder.db

EXPOSE 3000
CMD ["./page_builder"]
