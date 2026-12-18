# shellcheck shell=sh
# SPDX-License-Identifier: Apache-2.0
# SPDX-FileCopyrightText: 2026 The Gild contributors

# /etc/profile resets PATH in login shells. Keep these in step with Dockerfile
# and sshd_config.
export RUSTUP_HOME=/usr/local/rustup
export CARGO_HOME=/home/dev/.cargo
export PATH=/home/dev/.local/bin:/home/dev/.cargo/bin:/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
