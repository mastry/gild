<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gild contributors
-->

# Development container

Runs Gild development in a container, so that dependencies, build scripts, tests
and AI agents can't read the files and passwords on your computer. It works with
Apple's `container` tool on a Mac and with Docker on Linux.

The source lives in a container volume, not in a folder on your computer.
Editors connect over SSH.

## What it protects

Code in the container can't see your home directory, keychain or SSH agent.
Nothing from your computer is mounted.

It does not protect against everything:

- **Your editor connection.** A compromised container may be able to run code on
  your computer through the VS Code connection.
- **Secrets you put in the container.** Any code there can read them, including
  the Git token.
- **The network.** The container can reach the internet, and possibly services on
  your computer and local network.
- **Anything you run outside it.** That includes editor extensions installed on
  your computer.

## Setup

1. On a Mac, run `container system start` if the service isn't running. On Linux,
   see [Linux](#linux) first.

2. Build the image and start the container. The first build takes a while,
   because it compiles some Rust tools.

   ```sh
   dev/dev.sh build
   dev/dev.sh start
   ```

3. Print the SSH settings and add them to the **top** of `~/.ssh/config`. SSH uses
   the first value it finds, so a `Host *` block above them could turn on agent
   forwarding.

   ```sh
   dev/dev.sh ssh-config
   ```

4. Connect, and clone the repository:

   ```sh
   ssh gild-dev
   git clone https://github.com/mastry/gild.git
   cd gild && make test
   ```

`start` creates a key for this container in `~/.config/gild-dev`. It has no
passphrase and opens nothing else.

## Editors

**Before you connect VS Code,** add these to its User settings on your computer.
If you use a VS Code profile for the container, switch to it first, because each
profile can have its own settings:

```json
"github.gitAuthentication": false,
"git.terminalAuthentication": false
```

Otherwise VS Code answers Git's login prompts in the container with your own
GitHub login, which can usually reach all your repositories.

Don't rely on the same settings in VS Code's Remote or Workspace tabs. Those are
saved in the container, where any code can change them, and they override your
User settings. For the same reason, the User settings only stop accidental
sharing. The reliable protection is to stay signed out of GitHub in VS Code.

- **VS Code:** install the Remote - SSH extension, run "Remote-SSH: Connect to
  Host", choose `gild-dev` and open `/home/dev/gild`. Install extensions such as
  rust-analyzer on the `gild-dev` side when VS Code offers the choice.
- **Zed:** open the remote projects dialog, connect to `gild-dev` and open
  `/home/dev/gild`.

## Git

Set your name and email in the container with `git config --global`. To push,
create a fine-grained GitHub token that can access only this repository, with
read and write access to contents and an expiry date. Then run this in the
container and give the token as the password on the next push:

```sh
git config --global credential.helper store
```

This saves the token as plain text in the volume. Git must ask you for a password
on the first push. If it doesn't, something else supplied a login, and the helper
has saved it. Check which kind of token was saved:

```sh
grep -oE 'gh[a-z]_|github_pat_' ~/.git-credentials
```

It should print `github_pat_`. If it prints anything else, delete
`~/.git-credentials` and revoke that token on GitHub.

**Push often.** The volume holds the only copy of anything you haven't pushed.
While the container is stopped, `container volume prune` and
`docker volume prune --all` count the volume as unused and delete it.

### The `gh` command

The GitHub command line tool, `gh`, is installed too. It can use the same
fine-grained token. For pull requests and issues, the token also needs read and
write access to those. Run this in the container, paste the token at the blank
prompt, where it won't show, and press Enter:

```sh
read -rs T && printf '%s\n' "$T" | gh auth login --with-token; unset T
gh auth status
```

The status should show a token that starts with `github_pat_`.

`gh` says that a token needs the `repo` and `read:org` scopes. That applies only
to classic tokens, which can reach all your repositories. Fine-grained tokens
don't have scopes, and `gh` doesn't check them for any. Don't log in through the
browser either, because that token can also reach all your repositories.

`gh` saves its token in the volume, as plain text. `gh auth logout` removes it
from the container, but the token works until you delete it on GitHub.

## Claude Code

Install it inside the container, and log in there:

```sh
curl -fsSL https://claude.ai/install.sh | bash
```

It is saved in the volume, so it survives image rebuilds. Its login is another
secret that code in the container can read.

## Commands

| Command | What it does |
|---|---|
| `dev/dev.sh build` | Builds the image, with the latest stable Rust |
| `dev/dev.sh start` | Starts the container |
| `dev/dev.sh stop` | Stops it and keeps its files |
| `dev/dev.sh shell` | Opens a shell without SSH |
| `dev/dev.sh status` | Prints `running`, `stopped` or `not created` |
| `dev/dev.sh ssh-config` | Prints the SSH settings |

Set these variables to change the defaults:

| Variable | Default |
|---|---|
| `GILD_DEV_ENGINE` | `container` on a Mac, otherwise `docker` |
| `GILD_DEV_MEMORY` | `8g` |
| `GILD_DEV_CPUS` | 6, or all of them if there are fewer |
| `GILD_DEV_PORT` | `2222` |
| `GILD_DEV_NAME` | `gild-dev` |
| `GILD_DEV_KEY_DIR` | `~/.config/gild-dev` |

## Updating

To get the latest stable Rust, or after changing the Dockerfile:

```sh
dev/dev.sh build
dev/dev.sh stop
dev/dev.sh start
```

The versions of Node, Deno, Bun and cargo-deny are set in `Dockerfile`. `dev` has
no root access, so add system packages there too.

## Linux

Use [rootless Docker](https://docs.docker.com/engine/security/rootless/). With
standard Docker, the daemon runs as root, so escaping the container could give
full control of the computer. Both kinds share the computer's kernel with the
container. Apple's tool uses a separate virtual machine instead.

Rootless Docker can limit CPUs only if systemd allows it, which versions before
252 don't do by default (check with `systemctl --version`). If `start` fails with
an error about CPUs, run this, then log out and in again:

```sh
sudo mkdir -p /etc/systemd/system/user@.service.d
printf '[Service]\nDelegate=cpu cpuset io memory pids\n' |
  sudo tee /etc/systemd/system/user@.service.d/delegate.conf
sudo systemctl daemon-reload
```

## Backup and reset

To save a copy of the repository folder, including work you haven't pushed:

```sh
ssh gild-dev 'tar -cz --exclude=gild/target gild' > gild-backup.tar.gz
```

Treat the backup as untrusted: don't run code from it outside a container.

To start again from nothing, stop the container and delete its volume. **This
destroys everything in it that you haven't pushed or backed up.** The new
container has a new SSH host key, so remove the old one too.

```sh
dev/dev.sh stop
container volume rm gild-dev-home   # On Linux: docker volume rm gild-dev-home
rm ~/.config/gild-dev/known_hosts
```

## If SSH says the host key changed

If you didn't reset the container, something in it replaced the SSH server's key
folder. The container moves the replacement to `~/.sshd-replaced.*`, makes a new
key and keeps your files. Find out what happened before you trust the container
again. `dev/dev.sh shell` works without SSH. To accept the new key, remove
`~/.config/gild-dev/known_hosts`.

## Tests

```sh
sh dev/tests/dev_test.sh        # Fast, with stand-ins for the engines
sh dev/tests/container_test.sh  # Builds the image and tests a real container
```
