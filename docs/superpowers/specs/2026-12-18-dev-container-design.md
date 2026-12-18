<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gild contributors
-->

# Development container: design

Approved 2026-12-18.

## Intent

Run Gild development inside a container so that code run during development
(dependencies, build scripts, tests, AI agents) cannot read the developer's
personal files or saved passwords. The prompt was a macOS bug that let any local
process decrypt the login keychain.

## Goals

1. One Dockerfile that works with Apple `container` on an arm64 Mac and with
   Docker on a Linux laptop.
2. Edit from VS Code and Zed on the host, over SSH.
3. `make test` passes inside the container.
4. Source, caches and settings survive rebuilding the image.

## Non-goals

- Restricting outbound network access.
- Publishing the image to a registry. Each machine builds its own.
- Replacing CI, or building macOS and Windows release binaries.
- Protecting against an attacker who targets the editor's SSH connection. A
  compromised container may be able to use it to run code on the host.

## Anti-goals

- Mounting any host directory, including the checkout or the home directory.
- Forwarding the host's SSH agent, or copying host credentials in.
- Mounting the Docker socket.

## Approaches

- **Source in a volume, editors over SSH (chosen).** Nothing from the host is
  mounted. Work must be pushed regularly, because deleting the volume deletes it.
- **Source mounted from the host, editors opening it locally.** Simpler, but
  container code could change Git hooks and editor tasks that the host runs, and
  rust-analyzer would run build scripts on the host.
- **The editors' dev container features.** No native support for Apple
  `container` was found, only a third-party Docker API bridge.

## Design

### Files

- `dev/Dockerfile`
- `dev/entrypoint.sh`: prepares the volume, then starts the SSH server
- `dev/dev.sh`: the host-side script
- `dev/README.md`: setup, editor connection, Git token, backup and reset

### Image

Debian-based, with the tools CI and the Makefile use:

- Rust stable with clippy, rustfmt, rust-analyzer and the
  `wasm32-unknown-unknown` target
- Node 25, Deno 2.2, Bun 1.2
- make, Git, a C toolchain, watchexec, wasm-pack, cargo-deny
- OpenSSH server

Erlang and Elixir are left out. `CONTRIBUTING.md` still lists them, but CI does
not install them and the compiler no longer runs them. Downloads select the
architecture at build time, so nothing is hardcoded to arm64 or x86-64.

Claude Code is not part of the image. It can be installed in the home volume,
with its own login.

### Storage

One named volume, `gild-dev-home`, mounted at `/home/dev`. It holds the clone,
`target/`, Cargo's cache, editor servers, SSH host keys and the Git token.
Toolchains live outside it, so rebuilding the image updates them.

A new Apple volume may be owned by root, while Docker copies ownership from the
image. The entrypoint therefore starts as root and sets ownership of the volume's
top directory before starting the SSH server.

### SSH

- Published on `127.0.0.1:2222` only.
- Public key login as `dev` only. No passwords, root login or agent forwarding.
  TCP forwarding stays on because VS Code needs it.
- `dev` has no sudo. System packages are added through the Dockerfile.
- A key pair used only for this container is created on the host. Only the public
  key is passed in.
- Toolchain paths are set so that SSH sessions see them. Variables set with
  `ENV` in a Dockerfile do not reach SSH logins.

### Host script

`dev/dev.sh` takes `build`, `start`, `stop`, `shell`, `status` and `ssh-config`.
It uses `container` on macOS and `docker` on Linux, with an environment variable
to override the choice.

- `start` sets memory and CPUs explicitly. Apple's default is 1 GB and 4 CPUs.
  Proposed default: 8 GB and 6 CPUs, both overridable.
- `ssh-config` prints a `Host gild-dev` block to add by hand. The script does not
  edit `~/.ssh/config`.
- There is no command that deletes the volume. The README gives the manual step.

It does not use Apple's `container machine`, whose default on this Mac is to
mount the home directory read-write.

### Git access

Clone over HTTPS inside the container. Push with a fine-grained GitHub token
limited to the Gild repository. Anything in the container can read that token, so
it should have an expiry date.

### Linux laptop

Rootless Docker is recommended, because standard Docker shares the host kernel
and its daemon runs as root. The README covers this; the script does not enforce
it.

## Verification

On the Mac: build, start, connect over SSH, clone, run `make test`, then rebuild
the image and confirm that the volume's contents are still there. Also confirm
that no host path is visible in the container and that port 2222 is not reachable
from the network. Connect from both editors.

On the Linux laptop, the developer runs the same steps. It cannot be tested from
the Mac.
