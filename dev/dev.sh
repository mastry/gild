#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# SPDX-FileCopyrightText: 2026 The Gild contributors

# Builds and runs the development container with Apple's container tool or with
# Docker. See README.md in this folder.

set -eu

usage() {
  cat >&2 <<'USAGE'
Usage: dev/dev.sh <command>

  build       Build the image
  start       Start the container
  stop        Stop the container, keeping its files
  shell       Open a shell in the container
  status      Show whether the container is running
  ssh-config  Print the block to add to ~/.ssh/config
USAGE
  exit 2
}

fail() {
  echo "dev.sh: $1" >&2
  exit 1
}

script_dir=$(cd "$(dirname "$0")" && pwd)
os=$(uname -s)

if [ "$os" = Darwin ]; then
  engine=${GILD_DEV_ENGINE:-container}
else
  engine=${GILD_DEV_ENGINE:-docker}
fi
name=${GILD_DEV_NAME:-gild-dev}
volume=$name-home
port=${GILD_DEV_PORT:-2222}
memory=${GILD_DEV_MEMORY:-8g}
key_dir=${GILD_DEV_KEY_DIR:-$HOME/.config/gild-dev}
key=$key_dir/id_ed25519

# Docker refuses to start a container with more CPUs than the host has.
default_cpus() {
  if [ "$os" = Darwin ]; then
    host_cpus=$(sysctl -n hw.ncpu)
  else
    host_cpus=$(nproc)
  fi
  if [ "$host_cpus" -lt 6 ]; then echo "$host_cpus"; else echo 6; fi
}

require_engine() {
  case $engine in
    container) check="system status" ;;
    docker) check="info" ;;
    *) fail "GILD_DEV_ENGINE must be container or docker, not $engine" ;;
  esac
  command -v "$engine" > /dev/null || fail "$engine is not installed"
  # shellcheck disable=SC2086 # $check is one or two words.
  "$engine" $check > /dev/null 2>&1 || fail "$engine is not running"
}

# Lists container names. Takes the extra arguments for the list command.
container_names() {
  if [ "$engine" = container ]; then
    container list "$@" --quiet
  else
    docker ps "$@" --format '{{.Names}}'
  fi
}

# Prints "running", "stopped" or "not created".
state() {
  running=$(container_names)
  all=$(container_names --all)
  if printf '%s\n' "$running" | grep -qx -- "$name"; then
    echo running
  elif printf '%s\n' "$all" | grep -qx -- "$name"; then
    echo stopped
  else
    echo "not created"
  fi
}

build() {
  # --pull picks up new Rust releases. Unchanged images still use the cache.
  if [ "$engine" = container ]; then
    # Apple's builder has 2 GB by default, which is tight for the Rust tools.
    container build --memory "$memory" --cpus "$cpus" --pull \
      --tag "$name" "$script_dir"
  else
    docker build --pull --tag "$name" "$script_dir"
  fi
}

start() {
  current=$(state)
  if [ "$current" = running ]; then
    echo "$name is already running"
    return
  fi
  # Without this check the engine would look for the image on Docker Hub.
  "$engine" image inspect "$name" > /dev/null 2>&1 ||
    fail "there is no $name image yet. Run dev/dev.sh build first"

  if [ ! -f "$key" ]; then
    mkdir -p "$key_dir"
    chmod 700 "$key_dir"
    ssh-keygen -q -t ed25519 -N '' -C "$name" -f "$key"
  fi
  [ -s "$key.pub" ] || ssh-keygen -y -f "$key" > "$key.pub"
  "$engine" volume inspect "$volume" > /dev/null 2>&1 ||
    "$engine" volume create "$volume" > /dev/null
  # A stopped container would still use the image it was created from.
  [ "$current" = "not created" ] || "$engine" rm "$name" > /dev/null

  "$engine" run --detach --init --name "$name" \
    --publish "127.0.0.1:$port:22" \
    --volume "$volume:/home/dev" \
    --memory "$memory" --cpus "$cpus" \
    --env "GILD_DEV_PUBLIC_KEY=$(cat "$key.pub")" \
    "$name" > /dev/null
  wait_for_sshd
  echo "$name is running"
}

# The engine reports success once the container starts, even if it then exits.
wait_for_sshd() {
  tries=0
  while [ "$(state)" = running ] && [ "$tries" -lt 30 ]; do
    if "$engine" exec "$name" test -e /run/sshd.pid 2> /dev/null; then return; fi
    tries=$((tries + 1))
    sleep 1
  done
  "$engine" logs "$name" >&2 || true
  fail "$name did not start its SSH server. Its log is above"
}

stop() {
  current=$(state)
  if [ "$current" = "not created" ]; then
    echo "$name is not running"
    return
  fi
  [ "$current" = stopped ] || "$engine" stop "$name" > /dev/null
  "$engine" rm "$name" > /dev/null
  echo "$name is stopped. Its files are kept in the $volume volume"
}

shell() {
  [ "$(state)" = running ] || fail "$name is not running. Run dev/dev.sh start first"
  exec "$engine" exec --interactive --tty --user dev --workdir /home/dev \
    "$name" bash -l
}

ssh_config() {
  # shellcheck disable=SC2088 # ssh expands the tilde.
  case $key_dir in
    "$HOME"/*) shown_dir="~/${key_dir#"$HOME"/}" ;;
    *) shown_dir=$key_dir ;;
  esac
  cat <<CONFIG
Host $name
  HostName 127.0.0.1
  Port $port
  User dev
  IdentityFile $shown_dir/id_ed25519
  IdentitiesOnly yes
  ForwardAgent no
  UserKnownHostsFile $shown_dir/known_hosts
  StrictHostKeyChecking accept-new
CONFIG
}

[ $# -eq 1 ] || usage
case $1 in
  build | start | stop | shell | status) require_engine ;;
esac
case $1 in
  build | start) cpus=${GILD_DEV_CPUS:-$(default_cpus)} ;;
esac
case $1 in
  build) build ;;
  start) start ;;
  stop) stop ;;
  shell) shell ;;
  status) state ;;
  ssh-config) ssh_config ;;
  *) usage ;;
esac
