# syntax=docker/dockerfile:1
#
# Production image of Itzamna (used by Render through render.yaml).
#
# The build stage starts from Node, not Rust: Tailwind v4 needs Node >= 20 and
# Debian's package is older than that, while installing Rust on top of Node is
# one line of rustup. The Rust version does not come from the image but from the
# repository's rust-toolchain.toml, which pins the nightly.
#
# Caching is per Docker layer, which is what Render keeps between deploys.
# See docs/deploy.md.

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

# The toolchain comes before the source on purpose: downloading the pinned nightly
# and the wasm target is slow and only has to happen again when
# rust-toolchain.toml changes. `rustup show` installs what the file declares.
COPY rust-toolchain.toml ./
RUN rustup show

# Prebuilt binaries. Compiling either of them from source would cost minutes of
# CPU per deploy; the versions are pinned to keep the build reproducible.
ARG CARGO_CHEF_VERSION=0.1.78
RUN curl -sSfL "https://github.com/LukeMathWalker/cargo-chef/releases/download/v${CARGO_CHEF_VERSION}/cargo-chef-x86_64-unknown-linux-musl.tar.xz" \
      | tar xJ -C /usr/local/bin --strip-components=1 \
          "cargo-chef-x86_64-unknown-linux-musl/cargo-chef" \
    && cargo chef --version

# -------------------------------------------------------------- planner ------
# Reads only the manifests and writes a recipe: the list of dependencies, with
# none of the project's code. It lets the compiled dependencies be cached in a
# layer that does not go stale with every line changed in src/.
FROM base AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# -------------------------------------------------------------- builder ------
FROM base AS builder

ARG CARGO_LEPTOS_VERSION=0.3.7
RUN curl -sSfL "https://github.com/leptos-rs/cargo-leptos/releases/download/v${CARGO_LEPTOS_VERSION}/cargo-leptos-x86_64-unknown-linux-musl.tar.gz" \
      | tar xz -C /usr/local/bin --strip-components=1 \
          "cargo-leptos-x86_64-unknown-linux-musl/cargo-leptos" \
    && cargo-leptos --version

# cargo-leptos runs Tailwind from node_modules/.bin/tailwindcss; without this step
# it does not find the CLI and the stylesheet comes out empty.
COPY package.json package-lock.json ./
RUN npm ci

# Compiles the dependencies. This layer is only rebuilt when the recipe changes,
# that is, when a Cargo.toml or Cargo.lock does.
#
# There are two cooks because cargo-leptos compiles twice, with different
# features, profile and target. The flags below mirror the ones it uses; any
# difference would make cargo treat the artifacts as stale and rebuild
# everything, leaving the cache useless.
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --no-default-features --features ssr --recipe-path recipe.json
RUN CARGO_TARGET_DIR=/app/target/front cargo chef cook \
      --profile wasm-release --target wasm32-unknown-unknown \
      --no-default-features --features hydrate --recipe-path recipe.json

COPY . .
# --precompress leaves a .br and a .gz next to each asset, so the server never
# spends CPU compressing them.
RUN cargo leptos build --release --precompress

# -------------------------------------------------------------- runtime ------
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/itzamna ./itzamna
COPY --from=builder /app/target/site ./site

# The server reads its configuration from these variables: there is no Cargo.toml
# in the container to take it from.
ENV LEPTOS_ENV=PROD \
    LEPTOS_OUTPUT_NAME=itzamna \
    LEPTOS_SITE_ROOT=./site \
    LEPTOS_SITE_PKG_DIR=pkg \
    LEPTOS_SITE_ADDR=0.0.0.0:3000

# Meant for a persistent disk mounted at /var/data. Without one the directory
# still exists but is ephemeral: see docs/deploy.md.
ENV DATABASE_URL=sqlite:///var/data/page-builder.db

EXPOSE 3000
CMD ["./itzamna"]
