#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# SPDX-FileCopyrightText: 2026 The Gild contributors

# Prepares the home volume, then runs the SSH server. Runs as root.

set -eu

# dev can write to some folders on the image's usual PATH, and this runs as root.
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

fail() {
  echo "gild-dev: $1" >&2
  exit 1
}

home=/home/dev
key_dir=$home/.sshd
host_key=$key_dir/ssh_host_ed25519_key

[ -n "${GILD_DEV_PUBLIC_KEY:-}" ] || fail "GILD_DEV_PUBLIC_KEY is not set"

# A new volume may be empty and owned by root.
chown dev:dev "$home"
for file in /etc/skel/.[!.]*; do
  target=$home/${file##*/}
  [ -e "$target" ] || [ -L "$target" ] || setpriv --reuid dev --regid dev --init-groups cp "$file" "$target"
done

# dev owns the volume, so it could replace this folder with its own or a link.
# It can't make one that root owns.
if [ -e "$key_dir" ] || [ -L "$key_dir" ]; then
  [ "$(stat -c '%F %u %a' "$key_dir")" = "directory 0 700" ] ||
    fail "$key_dir is not a private folder owned by root. Something replaced it"
else
  mkdir -m 700 "$key_dir"
fi
[ -f "$host_key" ] || ssh-keygen -q -t ed25519 -N '' -C gild-dev -f "$host_key"

printf '%s\n' "$GILD_DEV_PUBLIC_KEY" > /etc/ssh/gild_authorized_keys
chmod 644 /etc/ssh/gild_authorized_keys

mkdir -p /run/sshd
exec /usr/sbin/sshd -D -e
