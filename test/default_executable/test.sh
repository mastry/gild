#!/bin/sh

# SPDX-License-Identifier: Apache-2.0
# SPDX-FileCopyrightText: 2026 The Gild contributors

set -eu

GILD_COMMAND=${GILD_COMMAND:-"cargo run --quiet --"}
LAUNCHER=_gild/bin/default_executable.mjs

g() {
  echo "Running: $GILD_COMMAND $*"
  $GILD_COMMAND "$@"
}

# The whole output is compared, so this fails if main is called twice.
check_launcher() {
  output=$(node "$1")
  if [ "$output" != "Hello from the default executable" ]; then
    echo "ERROR: unexpected output from $1: $output"
    exit 1
  fi
}

echo Resetting the build directory to get to a known state
rm -fr _gild

echo Building should write a launcher that calls main
g build
check_launcher "$LAUNCHER"

echo The launcher should work from another directory
(cd src && check_launcher "../$LAUNCHER")

echo Type checking should keep the launcher
g check
check_launcher "$LAUNCHER"

echo Running a module of a dependency should keep the launcher
g run --module=hello_joe
check_launcher "$LAUNCHER"

echo
echo Success! 💖
echo
