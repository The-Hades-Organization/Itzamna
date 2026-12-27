# syntax=docker/dockerfile:1
#
# Builds the self-contained Linux x86_64 release. Run it through
# scripts/build-release.sh, which also checks the result and cleans up.
#
# Debian bookworm has glibc 2.36, but the binary only needs the version of the newest
# symbol it uses: 2.34 for release 0.1.0. The last step writes it to glibc-required
# and build-release.sh refuses one above its limit. SQLite is compiled in by sqlx.

FROM node:22-bookworm-slim@sha256:c88745c2d38bc82ba20d2bdfdb18423b1d2b8968dbcfc6dbae140044ed14b31e AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
      build-essential ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --no-modify-path --profile minimal --default-toolchain none

WORKDIR /app

COPY rust-toolchain.toml ./
RUN rustup show

ARG CARGO_LEPTOS_VERSION=0.3.7
ARG CARGO_LEPTOS_SHA256=97f9269a23837918be8a01c18c46239d060d87bb070f65625381be4a41159eda
RUN curl -sSfLo /tmp/cargo-leptos.tar.gz "https://github.com/leptos-rs/cargo-leptos/releases/download/v${CARGO_LEPTOS_VERSION}/cargo-leptos-x86_64-unknown-linux-musl.tar.gz" \
    && echo "${CARGO_LEPTOS_SHA256}  /tmp/cargo-leptos.tar.gz" | sha256sum --check --quiet \
    && tar xzf /tmp/cargo-leptos.tar.gz -C /usr/local/bin --strip-components=1 \
         "cargo-leptos-x86_64-unknown-linux-musl/cargo-leptos" \
    && rm /tmp/cargo-leptos.tar.gz

COPY package.json package-lock.json ./
RUN npm ci

COPY . .

# 0 lets cargo use every core.
ARG BUILD_JOBS=0

# Two builds: the server embeds target/site, so the site has to be finished
# before the server that embeds it is compiled. Both run in the same directory
# because the paths of the server functions contain a hash of it: a server built
# elsewhere would not answer the calls of this wasm.
# The intermediate files are removed in the same step to keep them out of the layer.
RUN set -eu; \
    if [ "$BUILD_JOBS" -gt 0 ]; then export CARGO_BUILD_JOBS="$BUILD_JOBS"; fi; \
    cargo fetch --locked; \
    cargo leptos build --release --precompress; \
    test -s target/site/pkg/itzamna.css; \
    test -s target/site/pkg/itzamna.wasm; \
    cargo build --release --locked --bin itzamna --no-default-features --features embed-site; \
    mkdir /out; \
    cp target/release/itzamna /out/itzamna; \
    strip /out/itzamna; \
    objdump -T /out/itzamna | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -n 1 > /out/glibc-required; \
    rm -rf target

FROM scratch
COPY --from=builder /out/ /
