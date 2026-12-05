# Jaywalk

A native Git and Jujutsu diff viewer for macOS and Linux. Review a whole branch, an
individual commit, or the evolution of a jj change without leaving the viewer.

![Jaywalk showing jj history on the left, a Fluid diff with additions, removals, and modifications in the center, and the changed-files tree on the right](docs/images/fluid-diff.png)

- Switch between inline, side-by-side, and Fluid diffs. Fluid keeps each file
  at its natural height and connects corresponding changes as you scroll.
- Browse commit history, local and remote references, and changed or unchanged
  files in a list or directory tree.
- Review recorded jj rewrites with separate change and file evolution timelines.
- Read a complete changeset as a collapsed overview, then open a file for a closer look.
- Adjust panels, fonts, wrapping, and keyboard shortcuts through live TOML settings.

## Install

The published macOS build requires **Apple Silicon and macOS 15 or later**.
Use the [Jaywalk Homebrew tap](https://github.com/sorahn/homebrew-tap) to install
the app and its `jw` command together.

```sh
brew install --cask sorahn/tap/jaywalk
```

You can also download the **macos-arm64 DMG** from the
[latest GitHub release](https://github.com/sorahn/jaywalk/releases/latest).
Drag **Jaywalk.app** into **Applications**, eject the disk image, and open
Jaywalk. To add `jw`, choose **Install or check jw command…** in the Jaywalk menu.
See the [macOS installation guide](docs/installation.md) for PATH setup and updates.

Install Git for Git repositories. For Jujutsu repositories, install `jj` 0.47
or later and Git for interdiffs. Local reviews work without a hosting account.

### Linux with Nix

With Nix flakes enabled on x86-64 or ARM64 Linux, run Jaywalk from source:

```sh
nix run github:sorahn/jaywalk -- /path/to/repo
```

To install both `jaywalk` and `jw` into your Nix profile:

```sh
nix profile add github:sorahn/jaywalk
jw /path/to/repo
```

From a local checkout, run `nix build`. The app uses your desktop's Wayland or
X11 session and requires a working Vulkan driver. Outside NixOS, you may need
a [Vulkan wrapper for Nix applications](https://github.com/nix-community/nixGL)
to use your host's GPU driver.

## Build from source

Clone the repo and run the build commands from its root. You'll need Rust and Cargo
(the project tests with Rust 1.100.0) and [just](https://just.systems/) for the recipes.

```sh
git clone https://github.com/sorahn/jaywalk.git
cd jaywalk
```

**macOS.** Install full Xcode with the Icon Composer build tools. Build and open a
local app bundle with:

```sh
just bundle release
open target/release/Jaywalk.app
```

To build and install the development launcher into `~/.local/bin`, run
`just install-cli ~/.local/bin release` and put that directory on your PATH.

**Fedora and openSUSE Tumbleweed.** Follow the
[Linux prerequisites](docs/development.md#build-and-install-on-fedora-or-opensuse-linux),
then run `just package-rpm` on the distribution where you'll install it. Install
the RPM path printed by the build with `sudo dnf install ./path/to/jaywalk.rpm`
on Fedora or `sudo zypper install ./path/to/jaywalk.rpm` on openSUSE.

The [development guide](docs/development.md) covers direct script commands,
custom Xcode paths, signing, and development checks.

## Open a comparison

```sh
jw                                      # welcome page and recent repositories
jw .                                    # current Git or jj repository
jw /path/to/repository                  # another repository
jw . --base REV --tip REV                # explicit revision endpoints
jw diff before.txt after.txt            # two files
jw diff /path/to/before /path/to/after    # two directory trees
```

You can also open repositories or compare files from the welcome page.
Ctrl+R searches your recent repositories. Reopening a repository focuses its
existing window. In the recent picker, Cmd+Enter on macOS or Ctrl+Enter on
Linux and Windows opens a separate window. Other repositories open additional
windows in the same application.

A repository opens to the current-work overview. In plain Git, this compares the
working tree (including staged, unstaged and untracked changes) with the common
ancestor of HEAD and the locally known integration branch: a unique remote
default branch, otherwise a single local `main`/`master`/`trunk`. Tracking a feature
branch does not make that upstream the integration target. If the target or
common ancestor is missing or ambiguous, the caption explains the fallback to
HEAD → working tree; choose a branch/base explicitly to review another scope.
No fetch is performed. jj retains its mutable-stack default. Select a commit to review its
changes, or select a file to open the diff viewer. **All changes** returns to
the comparison you opened. In jj repositories, **Evolution** lets you inspect
recorded versions of a change and what changed between rewrites.

Normal repository viewing does not commit, snapshot your working copy, fetch
remotes or resolve merges. jj comparisons use recorded snapshots; plain Git
comparisons include staged, unstaged and untracked worktree files. Optional
[local PR review](docs/settings.md#local-pr-review-local_review) can acquire pinned
Git objects in private storage, or check out a PR in a clean plain-Git repository
with guarded restoration. These actions are disabled by default.
See the [usage guide](docs/usage.md) for comparison behavior, live updates, and
integration with `jj diff` and `git difftool`.

## Review a Git repository over SSH

Choose **Open SSH repository…** from the command palette or run:

```sh
jw --ssh 'devbox:~/src/project'
```

Use an SSH hostname or config alias that already accepts key-based sign-in
and whose host key is trusted on this machine. Jaywalk downloads a temporary
read-only Git snapshot with history and working changes. Refresh captures a
new snapshot. Recents remembers the SSH address so you can reconnect later.
This preview supports plain Git and limits transfers to a 512 MiB history bundle
and 64 MiB of working changes.

## Get around

| Action | macOS shortcut | Linux / Windows shortcut |
| --- | --- | --- |
| Find any file in the selected revision | Cmd+Shift+P | Ctrl+Shift+P |
| Command palette | Cmd+P | Ctrl+P |
| Recent repositories | Ctrl+R | Ctrl+R |
| Previous / next change | Cmd+Up / Cmd+Down | Ctrl+Up / Ctrl+Down |
| Previous / next file | Cmd+[ / Cmd+] | Ctrl+[ / Ctrl+] |
| Previous / next history entry | Cmd+Shift+[ / Cmd+Shift+] | Ctrl+Alt+Up / Ctrl+Alt+Down |
| Back / forward through visited views | Cmd+Option+Left / Cmd+Option+Right | Ctrl+Alt+Left / Ctrl+Alt+Right |
| All changes | Cmd+Shift+B | Ctrl+Shift+B |
| Settings | Cmd+, | Ctrl+, |

All shortcuts are remappable. The [keybindings guide](docs/keybindings.md)
lists every command, its defaults, and how to customize application and widget bindings.

## Make it yours

Open Settings with the shortcut above. Use **Edit TOML…** to edit
`~/.config/jaywalk/config.toml`. Settings apply live, and invalid edits keep
the last working configuration. With `XDG_CONFIG_HOME`, configuration lives
under `$XDG_CONFIG_HOME/jaywalk/` instead.

Keybinding overrides live in a separate TOML file, selected from the config:

```toml
[keyboard]
profile = "keybindings/default.toml"
```

First use creates sparse, commented configuration files without overwriting
existing files. **Open keybindings** edits the active profile, and **Select
keybindings profile…** switches profiles from the command palette. Profile files
can live anywhere; relative paths resolve beside the config.

Panel sizes, placement, and other interface choices are remembered per repository
by default. Use **Reset repository interface choices** to restore configured defaults.

- [Settings reference](docs/settings.md)
- [Keybindings and profiles](docs/keybindings.md)
- [Usage and diff-tool integration](docs/usage.md)
- [Development](docs/development.md)

## License

Jaywalk's original code is [GPL-3.0-only](LICENSE). Third-party code retains its
own licenses, including the Apache-2.0 licensed vendored components; see
[vendor/README.md](vendor/README.md) and [additional icon notices](assets/icons/README.md).

See [context menus](docs/context-menus.md) for panel, file and history actions.
