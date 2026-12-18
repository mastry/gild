<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gild contributors
-->

# Development Container Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build one dev image for Apple `container` and Docker, with the source in a volume and editors connecting over SSH.

**Architecture:** `dev/Dockerfile` installs toolchains outside `/home/dev`. `dev/entrypoint.sh` starts as root, prepares the volume and runs `sshd`. `dev/dev.sh` runs on the host and hides the differences between the two engines.

**Tech Stack:** Dockerfile, POSIX `sh`, OpenSSH, Apple `container` 1.7.1, Docker.

**Spec:** `docs/superpowers/specs/2026-12-18-dev-container-design.md`

## Global Constraints

- Work on branch `dev-container`. The first commit holds the spec and this plan. Don't push.
- Never mount a host path or the Docker socket, forward the SSH agent, use `container machine`, or edit `~/.ssh/config`.
- No command deletes a volume. Tests may delete only the volume they created, `gild-dev-test-home`.
- The build context is `dev/`, never the repo root (`target/` is 76 GB).
- Nothing is hardcoded to arm64 or x86-64.
- Versions: Rust stable, Node 25, Deno 2.2, Bun 1.2, cargo-deny 0.18.6.
- Scripts are POSIX `sh` with `set -eu`, pass `shellcheck`, and carry the repo's SPDX header.
- Tests use `GILD_DEV_NAME=gild-dev-test`, `GILD_DEV_PORT=2223` and a temporary `GILD_DEV_KEY_DIR`, so they never touch the real container, volume or key.

## Review Focus

1. The laptop has fewer than 6 CPUs: Docker rejects `--cpus 6`, so `start` must use the smaller of 6 and the host's count. Test in Task 2.
2. `start` after a rebuild while an old stopped container exists: it must be replaced and use the new image. Tests in Tasks 2 and 3.
3. `start` when already running: say so and exit 0, without interrupting open sessions. Test in Task 2.
4. The chosen engine is missing or not running: print one clear error and exit non-zero. Test in Task 2.
5. A non-interactive SSH command, which is how editors start their servers, must find `cargo`, `node`, `deno` and `bun`. Test in Task 3.

---

### Task 1: Image and entrypoint

**Files:**
- Create: `dev/Dockerfile`, `dev/entrypoint.sh`, `dev/sshd_config`, `dev/profile.sh`

**Interfaces:**
- Produces: an image that takes the environment variable `GILD_DEV_PUBLIC_KEY`, listens on port 22, and expects a volume at `/home/dev`.

- [ ] **Step 1: Create the branch and commit the spec and plan**

- [ ] **Step 2: Write `dev/Dockerfile`**

  - Base `rust:1-trixie`. Add clippy, rustfmt, rust-analyzer and target `wasm32-unknown-unknown`.
  - Copy Node, Deno and Bun from their official multi-architecture images, pinned to the newest patch of 25, 2.2 and 1.2. Include `npm`, `npx` and `bunx`.
  - In a separate stage, `cargo install --locked` watchexec-cli, wasm-pack and cargo-deny 0.18.6. Copy only the binaries.
  - apt: `openssh-server`, `git`, `make`, `less`, `procps`. Delete the SSH host keys that the package generates.
  - User `dev`, UID 1000, shell `/bin/bash`, no sudo. Set its password field to `*`, because `sshd` refuses key logins for an account locked with `!`.
  - `RUSTUP_HOME=/usr/local/rustup` and `CARGO_HOME=/home/dev/.cargo`. `PATH` starts with `/home/dev/.local/bin:/home/dev/.cargo/bin:/usr/local/cargo/bin`.

- [ ] **Step 3: Write `dev/sshd_config` and `dev/profile.sh`**

  `sshd_config`: `AllowUsers dev`, `PermitRootLogin no`, `PasswordAuthentication no`, `KbdInteractiveAuthentication no`, `AuthenticationMethods publickey`, `AllowAgentForwarding no`, `X11Forwarding no`, `AllowTcpForwarding yes`, `AuthorizedKeysFile /etc/ssh/gild_authorized_keys`, `HostKey /home/dev/.sshd/ssh_host_ed25519_key`, the SFTP subsystem (Zed and VS Code may use it), and one `SetEnv` line with `PATH`, `RUSTUP_HOME` and `CARGO_HOME`.

  `profile.sh` is installed to `/etc/profile.d/` and exports the same three values, because `/etc/profile` resets `PATH` in login shells.

- [ ] **Step 4: Write `dev/entrypoint.sh`**

  In order: fail with a message if `GILD_DEV_PUBLIC_KEY` is empty; `chown dev:dev /home/dev` (not recursive); copy `/etc/skel` files that are missing; fail if `/home/dev/.sshd` is a symlink; create it root-owned with mode 700; generate the ed25519 host key if missing; write the public key to `/etc/ssh/gild_authorized_keys`; create `/run/sshd`; `exec /usr/sbin/sshd -D -e`.

- [ ] **Step 5: Build and check**

  Run: `container build --memory 8g --cpus 6 -t gild-dev-test dev`, then in a throwaway container with `--entrypoint sh`: `cargo --version && cargo clippy --version && rust-analyzer --version && node --version && deno --version && bunx --version && watchexec --version && wasm-pack --version && cargo-deny --version`.
  Expected: exit 0, with the pinned versions. `shellcheck dev/entrypoint.sh` is clean.

- [ ] **Step 6: Commit**

### Task 2: Host script

**Files:**
- Create: `dev/dev.sh`
- Test: `dev/tests/dev_test.sh`

**Interfaces:**
- Consumes: the image from Task 1.
- Produces: `dev/dev.sh build|start|stop|shell|status|ssh-config`. Anything else prints usage and exits 2.

| Variable | Default |
|---|---|
| `GILD_DEV_ENGINE` | `container` on Darwin, otherwise `docker` |
| `GILD_DEV_NAME` | `gild-dev` (also the image name; the volume is `<name>-home`) |
| `GILD_DEV_PORT` | `2222` |
| `GILD_DEV_MEMORY` | `8g` |
| `GILD_DEV_CPUS` | the smaller of 6 and the host's CPU count |
| `GILD_DEV_KEY_DIR` | `~/.config/gild-dev` |

- [ ] **Step 1: Write the failing tests**

  `dev_test.sh` puts stub `container`, `docker`, `uname`, `nproc` and `sysctl` programs first on `PATH`. The engine stubs log their arguments and return canned output. Cases:

  - `engine_defaults`: `container` for Darwin, `docker` for Linux; `GILD_DEV_ENGINE` overrides both.
  - `start_arguments`: the `run` call contains `--publish 127.0.0.1:2223:22`, `--volume gild-dev-test-home:/home/dev`, `--memory 8g` and `--cpus`. It has exactly one `--volume`, and no `--mount` or `--ssh`.
  - `cpus_limited_by_host`: with 4 host CPUs, `--cpus 4`.
  - `start_when_running`: no `run` call, prints `already running`, exits 0.
  - `start_replaces_stopped`: `rm` of the container, then `run`. No `volume rm` or `volume delete`.
  - `engine_missing` and `engine_not_running`: non-zero exit, and an error that names the engine.
  - `key_created_once`: the first `start` creates `id_ed25519` in the key directory (mode 700); the second leaves it unchanged. Only the `.pub` content appears in the engine log.
  - `ssh_config`: the output equals the block in Step 3.
  - `unknown_command`: exits 2.

- [ ] **Step 2: Run `sh dev/tests/dev_test.sh`.** Expected: FAIL, `dev.sh` not found.

- [ ] **Step 3: Implement `dev/dev.sh`**

  - `build`: build context is the script's own directory. Pass `--memory` and `--cpus` to Apple's build only, whose builder defaults to 2 GB.
  - `start`: create the key if missing (`ssh-keygen -t ed25519 -N ''`), create the volume if missing, then `run --detach --init`.
  - `stop`: stop and remove the container. The volume stays.
  - `shell`: `exec` an interactive `bash -l` as `dev` in `/home/dev`.
  - `status`: print `running`, `stopped` or `not created`.
  - `ssh-config` prints this, with the configured name, port and key directory:

```
Host gild-dev
  HostName 127.0.0.1
  Port 2222
  User dev
  IdentityFile ~/.config/gild-dev/id_ed25519
  IdentitiesOnly yes
  ForwardAgent no
  UserKnownHostsFile ~/.config/gild-dev/known_hosts
  StrictHostKeyChecking accept-new
```

- [ ] **Step 4: Run `sh dev/tests/dev_test.sh && shellcheck dev/dev.sh dev/tests/dev_test.sh`.** Expected: all cases pass, no warnings.

- [ ] **Step 5: Commit**

### Task 3: Test against a real container

**Files:**
- Create: `dev/tests/container_test.sh`

**Interfaces:**
- Consumes: `dev/dev.sh` and its variables. Works with either engine, so the same script checks the laptop.

- [ ] **Step 1: Write the test**

  Build and start, then wait until SSH answers (poll, 30-second limit). A trap removes the test container and `gild-dev-test-home`. Refuse to start if either already exists. Use the output of `ssh-config` as the `ssh -F` file. Assertions:

  - `ssh gild-dev-test id -un` prints `dev`.
  - Non-interactive `ssh gild-dev-test 'cargo --version && node --version && deno --version && bun --version'` exits 0. The same through `bash -lc` exits 0.
  - Login as `root`, and login as `dev` without the key, both fail.
  - With `ssh -A`, `SSH_AUTH_SOCK` is empty in the session.
  - `sudo` is not found.
  - `/proc/mounts` has no entry containing the host's `$HOME`, and `test -e "$HOME"` with the host's value fails inside.
  - Connecting to port 2223 on each non-loopback host address fails.
  - After writing `~/marker`, then `stop`, `build`, `start`: `~/marker` is still there and the SSH host key is unchanged.

- [ ] **Step 2: Run `sh dev/tests/container_test.sh`.** Expected: all assertions pass. Fix Task 1 or 2 files if not.

- [ ] **Step 3: Commit**

### Task 4: README and full check

**Files:**
- Create: `dev/README.md`

- [ ] **Step 1: Write `dev/README.md`**

  Sections: what it protects and what it doesn't; first-time setup; connecting VS Code (needs the Remote - SSH extension) and Zed; Git token; installing Claude Code in the home volume; changing memory and CPUs; updating toolchains; rootless Docker on Linux; backup and reset.

  It must say:
  - Put the `ssh-config` block at the top of `~/.ssh/config`, because SSH uses the first value it finds and a later `Host *` could otherwise turn on agent forwarding.
  - A compromised container may be able to run code on the host through the VS Code connection.
  - Code in the container can read the Git token, and can reach the network, possibly including services on the host and local network.
  - Push often. The manual volume deletion command destroys everything that isn't pushed.

- [ ] **Step 2: Run the repo's tests in the real container**

  Run `dev/dev.sh build && dev/dev.sh start`. Copy the current commit in without credentials by sending a `git bundle` over SSH, and clone it to `~/gild`. Set `origin` to `https://github.com/mastry/gild.git`. Then run `make test` in `~/gild`.
  Expected: exit 0. If something fails, run the same command on the host to see whether the container is the cause, and report either way.

- [ ] **Step 3: Commit**

- [ ] **Step 4: Hand over to the developer**

  They add the SSH block, connect from VS Code and Zed, and run `sh dev/tests/container_test.sh` and `make test` on the laptop.
