# Image standalone d'ailiance_coder.
#
# Multi-stage : un étage builder compile le binaire `ailiance_coder` depuis les
# sources, un étage runtime minimal (Debian slim) embarque le binaire et installe
# bubblewrap + ripgrep via apt. Dans un conteneur, le sandbox Linux préfère le
# `bwrap` système sur le PATH et la recherche utilise le `rg` système — inutile
# de bundler ces helpers, on saute donc la compilation de bubblewrap.
#
# Build :   docker build -t ailiance-coder .
# Version : docker run --rm ailiance-coder --version

FROM rust:slim AS builder

# Dépendances système : toolchain C (ring, zstd-sys, libsqlite3-sys…) absent de
# rust:slim, plus curl + ca-certificates pour que le build de la crate `v8`
# télécharge sa lib statique prébuildée (sinon panique "curl: No such file").
RUN apt-get update \
  && apt-get install -y --no-install-recommends \
       build-essential \
       pkg-config \
       cmake \
       perl \
       libssl-dev \
       curl \
       ca-certificates \
       python3 \
  && rm -rf /var/lib/apt/lists/*

# La compilation de bubblewrap (crate coder-bwrap) est inutile ici : on s'appuie
# sur le bubblewrap système du runtime. Cela évite aussi la dépendance libcap-dev.
ENV AILIANCE_CODER_SKIP_BWRAP_BUILD=1

WORKDIR /src
COPY . .

# rust-toolchain.toml épingle la version ; rustup l'installe automatiquement.
WORKDIR /src/coder-rs
RUN cargo build --release -p coder-cli --bin ailiance_coder

FROM debian:stable-slim AS runtime

RUN apt-get update \
  && apt-get install -y --no-install-recommends \
       ca-certificates \
       bubblewrap \
       ripgrep \
       git \
  && rm -rf /var/lib/apt/lists/*

COPY --from=builder /src/coder-rs/target/release/ailiance_coder /usr/local/bin/ailiance_coder

ENV AILIANCE_CODER_HOME=/root/.ailiance_coder

# find_coder_home() exige que AILIANCE_CODER_HOME existe quand la variable est
# définie : on provisionne le répertoire dès la construction de l'image.
RUN mkdir -p "$AILIANCE_CODER_HOME"

# Smoke de build : échoue si le binaire ne s'exécute pas.
RUN ailiance_coder --version

ENTRYPOINT ["ailiance_coder"]
