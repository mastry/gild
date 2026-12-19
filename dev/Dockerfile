# SPDX-License-Identifier: Apache-2.0
# SPDX-FileCopyrightText: 2026 The Gild contributors

# Every base image is published for arm64 and x86-64, so the build picks the
# right one for the machine it runs on.
FROM node:25.9.0-trixie-slim AS node
FROM denoland/deno:bin-2.2.15 AS deno
FROM oven/bun:1.2.23 AS bun

FROM rust:1-trixie AS cargo-tools
RUN cargo install --locked --root /tools watchexec-cli
RUN cargo install --locked --root /tools wasm-pack
RUN cargo install --locked --root /tools cargo-deny --version 0.18.6

FROM rust:1-trixie

# gh comes from GitHub's own package repository, because Debian's version is old.
RUN curl -fsSL -o /etc/apt/keyrings/githubcli.gpg \
    https://cli.github.com/packages/githubcli-archive-keyring.gpg \
  && chmod 644 /etc/apt/keyrings/githubcli.gpg \
  && echo "deb [signed-by=/etc/apt/keyrings/githubcli.gpg] https://cli.github.com/packages stable main" \
    > /etc/apt/sources.list.d/githubcli.list \
  && apt-get update \
  && apt-get install -y --no-install-recommends \
    clang gh git jq less make openssh-server procps \
  && rm -rf /var/lib/apt/lists/* /etc/ssh/ssh_host_*

# The base image lets every user write to Cargo's folder, which is on root's PATH.
RUN rustup component add clippy rustfmt rust-analyzer rust-src \
  && rustup target add wasm32-unknown-unknown \
  && chmod -R go-w /usr/local/cargo

COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
COPY --from=deno /deno /usr/local/bin/deno
COPY --from=bun /usr/local/bin/bun /usr/local/bin/bun
COPY --from=cargo-tools /tools/bin/ /usr/local/bin/
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
  && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx \
  && ln -s bun /usr/local/bin/bunx

# sshd refuses key logins for an account locked with "!", which is what useradd
# sets. "*" also has no valid password, but doesn't lock the account.
RUN useradd --create-home --uid 1000 --shell /bin/bash dev \
  && usermod --password '*' dev

COPY sshd_config /etc/ssh/sshd_config
COPY profile.sh /etc/profile.d/gild-dev.sh
COPY entrypoint.sh /usr/local/sbin/gild-dev-entrypoint

# Keep these in step with sshd_config and profile.sh, which also put dev's own
# folders on PATH. They are left out here because the entrypoint runs as root.
ENV RUSTUP_HOME=/usr/local/rustup \
  CARGO_HOME=/home/dev/.cargo \
  PATH=/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

EXPOSE 22
ENTRYPOINT ["/usr/local/sbin/gild-dev-entrypoint"]
