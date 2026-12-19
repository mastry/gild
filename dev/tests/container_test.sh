#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# SPDX-FileCopyrightText: 2026 The Gild contributors

# Builds the image and tests a real container, with either engine. Uses its own
# container, volume, port and key, and removes the container and volume after.

set -eu

dev_sh=$(cd "$(dirname "$0")/.." && pwd)/dev.sh
tmp=$(mktemp -d)
export GILD_DEV_NAME=gild-dev-test GILD_DEV_PORT=2223 GILD_DEV_KEY_DIR="$tmp/keys"
volume=gild-dev-test-home
if [ "$(uname -s)" = Darwin ]; then default=container; else default=docker; fi
engine=${GILD_DEV_ENGINE:-$default}
failures=0

existing=$("$dev_sh" status)
if [ "$existing" != "not created" ] || "$engine" volume inspect "$volume" > /dev/null 2>&1; then
  echo "The container gild-dev-test or the volume $volume already exists." >&2
  echo "Remove them first if they are left over from an earlier test." >&2
  rm -rf "$tmp"
  exit 1
fi

cleanup() {
  "$dev_sh" stop > /dev/null 2>&1 || true
  "$engine" volume rm "$volume" > /dev/null 2>&1 || true
  rm -rf "$tmp"
}
trap cleanup EXIT
trap 'exit 1' INT TERM

check() {
  description=$1
  shift
  if "$@"; then
    echo "ok: $description"
  else
    echo "FAILED: $description"
    failures=$((failures + 1))
  fi
}

remote() { ssh -F "$tmp/ssh_config" -o BatchMode=yes -o ConnectTimeout=5 "$@"; }
refused() { ! "$@" > /dev/null 2>&1; }

wait_for_ssh() {
  tries=0
  until remote gild-dev-test true 2> "$tmp/ssh_error"; do
    tries=$((tries + 1))
    if [ "$tries" -ge 30 ]; then
      echo "FAILED: SSH did not answer" >&2
      cat "$tmp/ssh_error" >&2
      "$engine" logs gild-dev-test >&2 || true
      exit 1
    fi
    sleep 1
  done
}

# Succeeds if something accepts connections on the address and port.
port_open() { nc -z -w 2 "$1" "$2" > /dev/null 2>&1; }

host_addresses() {
  if command -v ip > /dev/null; then
    ip -4 -o addr show | awk '{ sub("/.*", "", $4); print $4 }'
  else
    ifconfig | awk '$1 == "inet" { print $2 }'
  fi | grep -v '^127\.'
}

"$dev_sh" build
"$dev_sh" start
"$dev_sh" ssh-config > "$tmp/ssh_config"
wait_for_ssh

check "logs in as dev" [ "$(remote gild-dev-test id -un)" = dev ]

tools='cargo --version && rust-analyzer --version && node --version && npm --version && deno --version && bun --version && gh --version && clang --version && jq --version'
check "tools work in a non-interactive session" remote gild-dev-test "$tools"
check "tools work in a login shell" remote gild-dev-test "bash -lc '$tools'"
# ring, which compiler-wasm depends on, has C code that has to be built for wasm.
check "clang compiles C for wasm" remote gild-dev-test 'echo "int x;" | clang --target=wasm32-unknown-unknown -x c -c -o /dev/null -'
# shellcheck disable=SC2016 # Expanded in the container.
check "the Rust source is installed" remote gild-dev-test 'test -d "$(rustc --print sysroot)/lib/rustlib/src/rust/library"'
# shellcheck disable=SC2016 # Expanded in the container.
check "Cargo's cache is in the volume" [ "$(remote gild-dev-test 'echo $CARGO_HOME')" = /home/dev/.cargo ]
check "dev can write to its home" remote gild-dev-test 'touch ~/write-test'
check "SFTP works" sh -c 'echo "ls /home/dev" | sftp -F "$1" -b - gild-dev-test > /dev/null' sh "$tmp/ssh_config"

check "root can't log in" refused remote -l root gild-dev-test true
check "login needs the key" refused ssh -F /dev/null -o BatchMode=yes -o IdentityAgent=none \
  -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -p 2223 dev@127.0.0.1 true
# Runs under its own agent, so there is always one that could be forwarded.
# shellcheck disable=SC2016
agent=$(ssh-agent ssh -F "$tmp/ssh_config" -o BatchMode=yes -A gild-dev-test 'echo "socket:$SSH_AUTH_SOCK"')
check "the agent isn't forwarded" [ "$agent" = socket: ]
# Can't cover VS Code, which can pass in a GitHub login. See the README.
check "Git has no saved login or helper" remote gild-dev-test \
  '! git config --get-all credential.helper && ! test -e ~/.git-credentials && ! test -e ~/.netrc'
check "there is no sudo" refused remote gild-dev-test 'command -v sudo'
# A Linux user called dev would have the same home path as the container.
if [ "$HOME" != /home/dev ]; then
  check "the host's home isn't there" refused remote gild-dev-test "test -e '$HOME'"
  check "the host's home isn't mounted" refused remote gild-dev-test "grep -F '$HOME' /proc/mounts"
fi

check "the port answers on loopback" port_open 127.0.0.1 2223
addresses=$(host_addresses)
[ -n "$addresses" ] || echo "skipped: no network address to test the port on"
for address in $addresses; do
  check "the port is closed on another host address" refused port_open "$address" 2223
done

remote gild-dev-test 'echo kept > ~/marker'
host_key=$(cat "$tmp/keys/known_hosts")
# Programs in dev's own folders must not run as root when the container starts.
# The stand-ins record who ran them, then run the real program.
# shellcheck disable=SC2016 # Expanded in the container.
remote gild-dev-test 'mkdir -p ~/.local/bin ~/.cargo/bin
for folder in ~/.local/bin ~/.cargo/bin; do
  for program in chown chmod mkdir ssh-keygen setpriv cp sshd; do
    printf "#!/bin/sh\necho ran >> /home/dev/ran-as-\$(/usr/bin/id -u)\nPATH=/usr/sbin:/usr/bin exec %s \"\$@\"\n" "$program" > "$folder/$program"
    chmod +x "$folder/$program"
  done
done'
remote gild-dev-test 'chown --version > /dev/null'
check "the stand-in programs work" remote gild-dev-test 'test -e ~/ran-as-1000'
"$dev_sh" stop
"$dev_sh" build
"$dev_sh" start
wait_for_ssh
check "files survive a rebuild" [ "$(remote gild-dev-test 'cat ~/marker')" = kept ]
check "the host key survives a rebuild" [ "$host_key" = "$(cat "$tmp/keys/known_hosts")" ]
check "dev's programs don't run as root" refused remote gild-dev-test 'test -e ~/ran-as-0'

# shellcheck disable=SC2016 # Expanded in the container.
check "dev can't write to folders on root's PATH" refused "$engine" exec --user dev gild-dev-test \
  sh -c 'IFS=:; for folder in $PATH; do [ ! -w "$folder" ] || exit 0; done; exit 1'

# dev owns the home directory, so it can swap the host key folder for its own.
remote gild-dev-test 'mv ~/.sshd ~/old-sshd && mkdir -m 700 ~/.sshd &&
  ssh-keygen -q -t ed25519 -N "" -f ~/.sshd/ssh_host_ed25519_key'
planted=$(remote gild-dev-test 'cut -d" " -f2 ~/.sshd/ssh_host_ed25519_key.pub')
"$dev_sh" stop
"$dev_sh" start
check "the container starts after a key folder swap" [ "$("$dev_sh" status)" = running ]
check "SSH reports the changed host key" refused remote gild-dev-test true
rm "$tmp/keys/known_hosts"
check "SSH works once the old host key is removed" remote gild-dev-test true
check "the planted host key isn't used" refused grep -qF "$planted" "$tmp/keys/known_hosts"
check "the new host key folder is private" [ "$(remote gild-dev-test 'stat -c "%u %a" ~/.sshd')" = "0 700" ]
check "files survive a key folder swap" [ "$(remote gild-dev-test 'cat ~/marker')" = kept ]

echo
[ "$failures" -eq 0 ] || { echo "$failures failed"; exit 1; }
echo "all passed"
