#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# SPDX-FileCopyrightText: 2026 The Gild contributors

# Tests dev.sh with stand-ins for the container engines.

set -eu

dev_sh=$(cd "$(dirname "$0")/.." && pwd)/dev.sh
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

mkdir "$tmp/bin"
# Records its arguments and answers queries from the STUB_* variables.
cat > "$tmp/bin/engine" <<'STUB'
#!/bin/sh
engine=${0##*/}
echo "$engine $*" >> "$STUB_LOG"
# Running a container changes the state that later queries report.
[ ! -f "$STUB_LOG.state" ] || STUB_STATE=$(cat "$STUB_LOG.state")
case "$1 ${2:-}" in
  "run "*) echo "$STUB_AFTER_RUN" > "$STUB_LOG.state" ;;
  "exec "*) [ "$STUB_SSHD" = yes ] ;;
  "logs "*) echo "message from the container" ;;
  "system status" | "info "*) [ "$STUB_DOWN" = no ] || { echo "cannot connect" >&2; exit 1; } ;;
  "image inspect") [ "$STUB_IMAGE" = yes ] ;;
  "volume inspect") [ "$STUB_VOLUME" = yes ] ;;
  "list "* | "ps "*)
    [ "$STUB_STATE" = none ] && exit 0
    case " $* " in
      *" --all "*) echo gild-dev-test ;;
      *) [ "$STUB_STATE" = stopped ] || echo gild-dev-test ;;
    esac ;;
esac
STUB
# shellcheck disable=SC2016 # The stubs expand these when they run.
printf '#!/bin/sh\necho "$STUB_OS"\n' > "$tmp/bin/uname"
# shellcheck disable=SC2016
printf '#!/bin/sh\necho "$STUB_CPUS"\n' > "$tmp/bin/nproc"
cp "$tmp/bin/nproc" "$tmp/bin/sysctl"
printf '#!/bin/sh\n' > "$tmp/bin/sleep"
cp "$tmp/bin/engine" "$tmp/bin/container"
mv "$tmp/bin/engine" "$tmp/bin/docker"
chmod +x "$tmp"/bin/*

export PATH="$tmp/bin:$PATH" STUB_LOG="$tmp/log"
failures=0

setup() {
  rm -rf "${tmp:?}/home"
  mkdir "$tmp/home"
  : > "$STUB_LOG"
  rm -f "$STUB_LOG.state"
  export HOME="$tmp/home" STUB_OS=Darwin STUB_CPUS=12 STUB_DOWN=no STUB_IMAGE=yes STUB_VOLUME=yes STUB_STATE=none
  export STUB_AFTER_RUN=running STUB_SSHD=yes
  export GILD_DEV_NAME=gild-dev-test GILD_DEV_PORT=2223 GILD_DEV_KEY_DIR="$tmp/home/keys"
  unset GILD_DEV_ENGINE GILD_DEV_MEMORY GILD_DEV_CPUS
}

# Runs dev.sh, setting $status and $output.
run() {
  status=0
  output=$("$dev_sh" "$@" 2>&1) || status=$?
}

check() {
  description=$1
  shift
  if "$@"; then
    echo "ok: $description"
  else
    echo "FAILED: $description"
    echo "  status: $status, output: $output"
    sed 's/^/  log: /' "$STUB_LOG"
    failures=$((failures + 1))
  fi
}

logged() { grep -qF -- "$1" "$STUB_LOG"; }
not_logged() { ! logged "$1"; }
logged_times() { [ "$(grep -oF -- "$2" "$STUB_LOG" | wc -l)" -eq "$1" ]; }
output_has() { case $output in *"$1"*) true ;; *) false ;; esac; }
mode_is() { [ "$(find "$1" -prune -perm "$2")" = "$1" ]; }
run_line() { grep -n -- "$1" "$STUB_LOG" | head -1 | cut -d: -f1; }

# engine_defaults
setup; run start
check "Darwin uses container" logged "container run "
setup; STUB_OS=Linux; run start
check "Linux uses docker" logged "docker run "
setup; export GILD_DEV_ENGINE=docker; run start
check "GILD_DEV_ENGINE overrides the default" logged "docker run "
setup; export GILD_DEV_ENGINE=other; run start
check "an unsupported engine is an error" [ "$status" -ne 0 ]
check "the unsupported engine is named" output_has other

# build
setup; run build
check "Apple's builder gets more memory" logged "container build --memory 8g --cpus 6"
check "Apple's build updates the base images" logged "--pull"
check "the build context is dev/" logged " ${dev_sh%/dev.sh}"
setup; STUB_OS=Linux; run build
check "docker build runs" logged "docker build "
check "docker build updates the base images" logged "--pull"
check "docker build has no resource flags" not_logged "--memory"

# start_arguments
for os in Darwin Linux; do
  setup; STUB_OS=$os; STUB_VOLUME=no; run start
  check "$os: start succeeds" [ "$status" -eq 0 ]
  check "$os: publishes on loopback only" logged "--publish 127.0.0.1:2223:22 "
  check "$os: publishes one port" logged_times 1 "--publish"
  check "$os: mounts the volume" logged "--volume gild-dev-test-home:/home/dev "
  check "$os: mounts nothing else" logged_times 1 "--volume"
  check "$os: no --mount" not_logged "--mount"
  check "$os: no agent forwarding" not_logged "--ssh"
  check "$os: sets memory" logged "--memory 8g "
  check "$os: sets CPUs" logged "--cpus 6 "
  check "$os: creates the missing volume" logged "volume create gild-dev-test-home"
done
setup; run start
check "an existing volume isn't created again" not_logged "volume create"
setup; export GILD_DEV_MEMORY=16g GILD_DEV_CPUS=2; run start
check "memory can be changed" logged "--memory 16g "
check "CPUs can be changed" logged "--cpus 2 "

# cpus_limited_by_host
for os in Darwin Linux; do
  setup; STUB_OS=$os; STUB_CPUS=4; run start
  check "$os: CPUs limited by the host" logged "--cpus 4 "
done

# start_without_image
setup; STUB_IMAGE=no; run start
check "start without an image fails" [ "$status" -ne 0 ]
check "start without an image says to build" output_has "dev.sh build"
check "start without an image runs nothing" not_logged "container run"

# start_when_running
setup; STUB_STATE=running; run start
check "start when running succeeds" [ "$status" -eq 0 ]
check "start when running says so" output_has "already running"
check "start when running runs nothing" not_logged "container run"
check "start when running removes nothing" not_logged "container rm"

# start_replaces_stopped
setup; STUB_STATE=stopped; run start
check "start removes a stopped container" logged "container rm gild-dev-test"
check "start then runs a new one" logged "container run "
check "removal comes first" [ "$(run_line 'container rm')" -lt "$(run_line 'container run')" ]
check "start never deletes a volume" not_logged "volume rm"
check "start never deletes a volume (Apple)" not_logged "volume delete"

# engine_missing. Apple's tool is in neither of these folders on any system.
setup; mkdir "$tmp/home/bin"; cp "$tmp/bin/uname" "$tmp/home/bin/uname"
old_path=$PATH; PATH="$tmp/home/bin:/usr/bin:/bin"; export GILD_DEV_ENGINE=container
run start; PATH=$old_path
check "a missing engine is an error" [ "$status" -ne 0 ]
check "a missing engine is explained" output_has "container is not installed"

# engine_not_running
for engine in container docker; do
  setup; STUB_DOWN=yes; export GILD_DEV_ENGINE=$engine; run start
  check "$engine not running is an error" [ "$status" -ne 0 ]
  check "$engine not running is explained" output_has "$engine is not running"
done

# key_created_once
setup; run start
key=$GILD_DEV_KEY_DIR/id_ed25519
check "start creates a key" [ -f "$key" ]
check "the key directory is private" mode_is "$GILD_DEV_KEY_DIR" 700
check "the public key is passed in" logged "GILD_DEV_PUBLIC_KEY=$(cat "$key.pub" 2>/dev/null || echo missing)"
check "the private key isn't passed in" not_logged "PRIVATE KEY"
before=$(cat "$key" 2>/dev/null || true); run start
check "a second start keeps the key" [ "$before" = "$(cat "$key" 2>/dev/null || true)" ]

rm "$key.pub"; rm -f "$STUB_LOG.state"; : > "$STUB_LOG"; run start
check "a missing public key is made again" logged "GILD_DEV_PUBLIC_KEY=ssh-ed25519 "

# start_failure
setup; STUB_AFTER_RUN=stopped; run start
check "a container that exits is an error" [ "$status" -ne 0 ]
check "a container that exits shows its log" output_has "message from the container"
setup; STUB_SSHD=no; run start
check "no SSH server is an error" [ "$status" -ne 0 ]
check "no SSH server shows the log" output_has "message from the container"

# stop
setup; STUB_STATE=running; run stop
check "stop stops the container" logged "container stop gild-dev-test"
check "stop removes the container" logged "container rm gild-dev-test"
check "stop keeps the volume" not_logged "volume"
setup; run stop
check "stop with no container succeeds" [ "$status" -eq 0 ]

# shell
setup; STUB_STATE=running; run shell
check "shell runs as dev" logged "exec --interactive --tty --user dev --workdir /home/dev gild-dev-test bash -l"
setup; run shell
check "shell needs a running container" [ "$status" -ne 0 ]
check "shell says to start it" output_has "dev.sh start"

# status
for state in running stopped none; do
  setup; STUB_STATE=$state; run status
  [ "$state" != none ] || state="not created"
  check "status: $state" [ "$output" = "$state" ]
done

# ssh_config
setup; unset GILD_DEV_NAME GILD_DEV_PORT GILD_DEV_KEY_DIR; run ssh-config
expected='Host gild-dev
  HostName 127.0.0.1
  Port 2222
  User dev
  IdentityFile ~/.config/gild-dev/id_ed25519
  IdentitiesOnly yes
  ForwardAgent no
  UserKnownHostsFile ~/.config/gild-dev/known_hosts
  StrictHostKeyChecking accept-new'
check "ssh-config prints the default block" [ "$output" = "$expected" ]
setup; export GILD_DEV_KEY_DIR=/keys; run ssh-config
check "ssh-config uses the name" output_has "Host gild-dev-test"
check "ssh-config uses the port" output_has "Port 2223"
check "ssh-config uses the key directory" output_has "IdentityFile /keys/id_ed25519"

# unknown_command
setup; run nonsense
check "an unknown command exits 2" [ "$status" -eq 2 ]
check "an unknown command prints usage" output_has "Usage"
setup; run
check "no command exits 2" [ "$status" -eq 2 ]

echo
[ "$failures" -eq 0 ] || { echo "$failures failed"; exit 1; }
echo "all passed"
