# syntax=docker/dockerfile:1
#
# Imagem de producao do page-builder (usada pelo Render via render.yaml).
#
# A stage de build parte do Node, e nao do Rust: o Tailwind v4 exige Node >= 20
# e o que o Debian empacota fica atras disso, enquanto instalar Rust em cima do
# Node e' uma linha de rustup. A versao do Rust nao vem da imagem — vem do
# rust-toolchain.toml do repositorio, que e' quem pina o nightly.

# ---------------------------------------------------------------- build ------
FROM node:22-bookworm-slim AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
      build-essential ca-certificates curl \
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

# Binario pronto do cargo-leptos. Compila-lo da fonte custaria ~10 minutos de
# CPU em cada deploy; a versao e' fixa para o build ser reprodutivel.
ARG CARGO_LEPTOS_VERSION=0.3.7
RUN curl -sSfL "https://github.com/leptos-rs/cargo-leptos/releases/download/v${CARGO_LEPTOS_VERSION}/cargo-leptos-x86_64-unknown-linux-musl.tar.gz" \
      | tar xz -C /usr/local/bin --strip-components=1 \
          "cargo-leptos-x86_64-unknown-linux-musl/cargo-leptos" \
    && cargo-leptos --version

# O cargo-leptos chama o Tailwind por node_modules/.bin/tailwindcss; sem este
# passo ele nao encontra o CLI e a folha de estilo sai vazia.
COPY package.json package-lock.json ./
RUN npm ci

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
