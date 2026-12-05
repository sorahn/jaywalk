# Keybindings

Jaywalk uses the same commands for shortcuts, the command palette and native
menus. All application shortcuts and framework/widget bindings can be remapped
or disabled in a separate TOML keybindings profile, selected by your
[configuration](settings.md#keyboard-profiles-keyboard). Updates apply live, and
menus, command-palette hints and action-aware tooltips follow the active keymap.
The first shortcut in an array is the primary one shown in hints.

On Linux, `secondary` means Ctrl. The shipped `[platform.linux]` defaults use
Ctrl+Shift+R for refresh (leaving Ctrl+R for recent repositories) and F11 for
fullscreen. They apply before sparse user profiles, including profiles containing
only a few overrides. macOS retains Ctrl+R for recents and Ctrl+Cmd+F for fullscreen.
The tables below show the common/macOS defaults; these two Linux defaults replace
the corresponding entries. User overrides always take precedence over shipped defaults. Profiles can also
contain `[platform.linux]` or `[platform.macos]` command tables; the matching table
overrides that file's common `[keybindings]` values, and other tables are ignored.
The shipped keybindings file can be copied or selected directly as a profile.

The shipped platform-specific entries are:

| Profile key | Default | Meaning |
| --- | --- | --- |
| `platform.linux.refresh` | `["secondary-shift-r"]` | Linux refresh shortcut. |
| `platform.linux.fullscreen` | `["f11"]` | Linux fullscreen shortcut. |

## Unified picker

The existing shortcuts open one picker with editable prefixes. Changing or removing the prefix switches mode; `?` lists available modes and the current remappable shortcut hints. Selecting a help result fills its prefix without navigating the viewer.

| Prefix | Mode | Default shortcut |
|---|---|---|
| none | Files in the captured comparison | Secondary+Shift+P |
| `>` | Commands, with current setting/state hints | Secondary+P, F1 |
| `:` | Go to a source line in the focused file side | Ctrl+G |
| `~` | Recent repositories | Ctrl+R |
| `!` | Pull requests | Open pull request command |
| `?` | Modes and prefixes | Picker modes and prefixes command |
| `/` | Search repository history | Find in history command |
| `@` | Symbols on the focused file side | Secondary+Shift+O |
| `#` | Symbols across snapshot files | Secondary+T |

Welcome puts **Command palette** first under Getting started and links directly to
**Settings**, recent repositories and picker help. All assigned shortcut hints use
the current keymap. On macOS the defaults include Cmd+P (commands), Cmd+, (Settings),
Cmd+O (open repository), Ctrl+R (recent repositories), and Cmd+Shift+P (files after
opening a repository). Settings opens its retained window and leaves Welcome open.

For example: `src/main.rs`, `>refresh`, `:120`, `~jaywalk`, `!fix scrolling`, `/fix crash author:alex after:2026-11-01`. Start a literal filename with `./` if it begins with a mode character, such as `./!important.rs`. File/line modes explain when a comparison/file is unavailable on Welcome. Escape dismisses the root picker and restores its originating focus. Nested PR filters retain parent queries, selection and scrolling; Escape returns one step. The full PR browsing page remains reachable through **Browse pull requests**.

The PR picker starts on **For me**: GitHub assignments and review requests appear before authored PRs, without duplicates. Text matching takes precedence over that default grouping. Tab → Scope offers separate Assigned to me, Review requested and Authored by me filters. Bitbucket review requests also appear before authored PRs, using its internal workspace aggregation endpoint with the existing OAuth connection. Assigned to me remains GitHub-only. Bitbucket discovery covers up to ten workspaces (preferred workspace first), three pages per workspace and ten pages per category; limits are labeled as partial results. The internal endpoint is undocumented: failures are shown and keep previously loaded results; Authored by me remains available separately. Results retain the same refresh, cache and restart-snapshot behavior. Independent accounts fetch concurrently (default three), with list and dispatch priority from the config’s `[[accounts]]` order; fast results appear without waiting for slower accounts. Account names and preferred workspaces also live in those config entries; credentials stay in the OS store.

**Review PR locally…** (`review_pr_locally`) lists matching opened/recent repositories inside the picker and opens the pinned PR using local Git objects. It follows `local_review.mode`; an explicit invocation in default hosted mode uses isolated acquisition. **Restore review checkout…** (`restore_review_checkout`) lists active/interrupted checkout receipts and restores only when the clean-state and ownership checks pass. It also performs guarded cleanup of a Jaywalk-created review branch when that review captured `local_review.cleanup_created_branch=true`. Both commands start unbound and can be assigned in a keybinding profile. Escape cancels matching/acquisition and retains the current view; protected checkout/restoration finishes under its receipt even if the picker closes. No generic Fetch/Pull or semantic definition command is added by these actions. See [local review settings](settings.md#local-pr-review-local_review).

**Checkout branch…** (`checkout_branch`) lists the current plain-Git repository's local branches first, followed by known remote-tracking branches. From a repository-free window it first offers known repositories; PR reviews match their known local repositories. Search filters the captured branch list inside the palette, without fetching on each keystroke. **Checkout this branch** (`checkout_this_branch`) uses the named branch or pinned PR source of the aggregate review, even while inspecting another commit. Both start unbound and can be assigned in a keybinding profile.

These explicit checkouts persist after the review/window closes. They use the existing clean-checkout guards, refuse conflicting local branch names, and create missing local names without the remote prefix. The open review stays pinned; Refresh resumes following the workspace. PR checkout can acquire its exact captured commit when `local_review.fetch_missing` permits it. Generic branch checkout lists already known refs and does not fetch. jj/colocated checkout remains deferred. Escape cancels preparation; once switching begins, it stops waiting while the guarded Git operation finishes. Temporary review leases/recovery receipts must be restored first.


**Go to symbol in file** (`go_to_file_symbol`) searches declarations on the side focused when the picker opened. **Go to symbol in project** (`go_to_project_symbol`) searches all available files in the captured comparison, including unchanged files. Project results use After sources, with Before sources for deleted files; file search falls back to the existing side for added/deleted files. Results include declaration kind, container, path, source line and side. Enter opens that file and reveals its source line in the active diff mode. Search symbol names, containers or paths; only the first 200 matches are displayed, so refine the query for more specific results. Both commands are remappable using those profile keys.

Indexing runs in the background and Escape cancels further indexing. Two indexes are retained per window for the exact captured comparison/scope; later working-tree edits cannot change an existing index. Hosted PRs expose changed files only, which the picker labels explicitly. Unsupported and unavailable files and partial results are counted below the search input. Initial declaration support covers Rust, JavaScript/JSX, TypeScript/TSX, Python, Go, C/C++, Java, C#, Ruby and PHP; this is syntactic navigation, not semantic Go to Definition. Indexes are bounded to 5,000 visited files, 20,000 symbols, 32 MiB of source text and a 15-second build budget, with a 250-ms per-file parse/extraction budget and the existing per-file text limit. Source reads already in flight finish before cancellation takes effect. No checkout, repository writes or LSP process is involved.

**Manage accounts in picker** opens account/provider choices without leaving the current viewer. **Connect account**, **Reconnect account**, **Check connection**, **Disconnect account**, **Choose Bitbucket workspace**, and **Import development setup** continue inside the picker too. Nested steps preserve the parent query, selection and scroll. Disconnect requires a separate local-removal confirmation; Keep account is selected first. Browser authorization opens the browser, never a credential-entry field in the picker. Escape cancels an action owned by that picker, then backs out/closes; it does not cancel another window's account action. **Accounts** and **Open Accounts page** open the Accounts destination in the separate Settings window, reusing it and preserving any unsaved settings draft. `manage_accounts` starts unbound and is remappable.

Browser connections use configured client registrations. The Accounts page also offers masked GitHub token entry and explicit import from an installed GitHub CLI; these token paths do not require an OAuth client registration. The development-import action copies an existing local registration; this does not provision a new developer OAuth application or decide public-build credential distribution. Failures and browser-wait status stay below the search input, with keyboard rows for cancel/reopening the browser when applicable.

An empty command query offers actions for the current view, preceded by up to two learned favorites. Commands can learn frequency/recency across restarts. Exact and strong prefix matches keep priority over weak fuzzy matches; usage reorders similarly relevant results. Disable learning with `picker.adaptive_command_order = false`, or use **Clear command usage history** to reset its shared history. New commands `go_to_line`, `picker_help` and `clear_command_usage` are remappable; the last two start unbound. Existing recent-picker secondary-enter and modifier-click behavior is unchanged.

File search covers the complete captured catalog, displays up to 200 matches, and shows a count when more matches remain. Type to narrow the results; repeated openings reuse cached paths. **Bitbucket: Choose workspace…** is available only with a configured Bitbucket account.

## Files and profile selection

On first use, Jaywalk creates `~/.config/jaywalk/config.toml` and a sparse
`~/.config/jaywalk/keybindings/default.toml` if they do not exist. With
`XDG_CONFIG_HOME`, both live beneath `$XDG_CONFIG_HOME/jaywalk/`. The generated
files contain examples rather than copies of every shipped default, so new defaults
can take effect after updates. Existing files are never overwritten.

Keep application settings in the main config:

```toml
[keyboard]
profile = "keybindings/default.toml"
additional_directories = ["../shared/keys"]
```

The folder is a convention, not a requirement. `profile` accepts any relative or
absolute file path; relative paths and extra discovery folders resolve beside the
active config, including an explicit `--config`. Paths do not expand `~` or variables.
Put the `[keybindings]` and `[[keymap]]` examples below in that selected file, not
in `config.toml`. Unspecified shortcuts inherit [shipped defaults](../config/keybindings.toml).

Cmd+, edits the main config. **Open keybindings** edits the active profile through
`settings.editor`. **Select keybindings profile…** (`select_keybindings`) opens **Keyboard Shortcuts**
in the retained Settings window, above Accounts. Its header keeps the profile selector and right-aligned Edit TOML action above the search field. The ? beside Keyboard Shortcuts opens help below the title, bounded to the content pane. The command list scrolls below this fixed header. The profile dropdown lists the
recommended folder, additional discovery folders and the current profile. Create
another TOML file in those folders to add a profile. Invalid profiles remain
listed but cannot replace working bindings. **Open keybindings file…**
(`open_keybindings`) still opens the active saved profile in your editor.

Search application commands by label, key or current shortcut, including modifier
aliases: Cmd/Command/Super/Meta/Win, Alt/Option/Opt, Ctrl/Control/Ctl, Shift,
Fn/Function, and the platform-resolved Secondary modifier. Native symbols and named
key aliases (Return/Enter, Esc/Escape, arrows, Spacebar, Page Up/Down) also match.
Shortcut terms must match one binding, rather than combining different alternatives.

Idle shortcut fields show native keycaps (for example ⌃ ⌥ ⇧ ⌘ on macOS), with a
gap between chord steps. Clicking or tabbing into a field exposes its existing
GPUI notation for editing; spaces still form chords. Layout and field height stay
the same. Each command has compact side-by-side Primary and Alternate slots, labeled once above the list. Command keys appear in label tooltips instead of a second text line.
Clear removes just that slot's binding without moving the other field. Leaving an
alternate empty creates no override; clearing both slots unbinds the command.
Profiles with additional alternatives keep them in extra rows, and TOML remains
available for adding more than two. Reset restores that command's shipped
bindings, removing common and current-platform overrides while preserving other
platforms. Toolkit `[[keymap]]` action/context rules remain in TOML.

Profile selection and valid remaps preview immediately after Enter or leaving a
field. Save also validates the active field. **Save** persists profile and settings
drafts together; **Discard** restores saved bindings without writing files.
Unsaved edits to multiple profiles are retained while switching between them.
Collision/parse failures leave the working keymap intact. A changed profile file
or changed config key rejects the save before any document is replaced. All files
are validated/staged first and failures during replacement attempt rollback;
concurrent external edits are preserved. Each file replacement is atomic, rather
than claiming a filesystem-wide atomic transaction. Manual edits continue to reload
live. Both commands start unbound and can be assigned shortcuts in a profile.
For example, `open_keybindings = ["secondary-k secondary-s"]` in `[keybindings]`.

## Default review navigation

| Action | macOS shortcut | Alternatives |
| --- | --- | --- |
| Back / forward through visited views | Cmd+Option+Left / Cmd+Option+Right | Mouse navigation buttons; comparison-bar arrows |
| Previous / next change | Cmd+Up / Cmd+Down | Option+Shift+F5 / Option+F5; Shift+F7 / F7 |
| Previous / next file | Cmd+[ / Cmd+] | Option+Up / Option+Down |
| Previous / next history entry | Cmd+Shift+[ / Cmd+Shift+] | Cmd+Option+Up / Cmd+Option+Down |
| All changes | Cmd+Shift+B | |
| Overview of the current comparison | Cmd+K, then O | |
| Find any repository file | Cmd+Shift+P | |
| Command palette | Cmd+P | F1 |
| Open recent repository | Ctrl+R | File → Open recent repository; welcome More… |
| Open settings | Cmd+, | |
| Toggle wrap | Option+Z | Cmd+K, then Z |
| Toggle line numbers | Cmd+; | |
| Inline / side-by-side / Fluid | Cmd+K, then 1 / 2 / 3 | |

The overview is the position before the first entry in the visible history
list. Cmd+Shift+] from whole-branch overview selects that first entry;
Cmd+Shift+[ from the first entry returns to whole-branch overview. Navigation
does not wrap at either end. Selecting a revision follows the graph's visible
ordering and its current remote filters.

Cmd+Up/Down review navigation overrides source movement in the read-only Fluid
editors and standard diff, including overview. Editable search/picker inputs
retain their text-navigation behavior. Copy, selection and ordinary cursor
movement retain the framework's normal context-sensitive behavior unless you
remap them explicitly. macOS-reserved shortcuts, text composition and system
application switching are outside Jaywalk's keymap.

Back and Forward retrace visited comparisons, overviews and files in this window,
including evolution version/mode selections. They are separate from next/previous
file or graph ordering. Returning restores the recorded comparison and reading
position where possible, including retained files absent from that comparison.
Overview disclosures remain shared with their retained diff model; scrolling
restores a bounded list position. Restored views stay pinned until you Refresh
or explicitly select another comparison. Scrolling, repeated selection and live
refresh do not create entries; leaving a restored location for a new destination
clears the forward path. Back during a new pending load cancels it and restores
the last displayed destination; unfinished destinations are not recorded.
History is in memory, per window, capped by `navigation.history_limit`.

Ctrl+R works from the welcome screen and repository views. It searches all saved
recent repositories, independent of the welcome preview count. An empty query preserves most-recent-first ordering; typing filters names
and paths, prioritizing exact, prefix and contiguous repository-name matches
before fuzzy names and parent paths. Enter opens the selected repository and Escape dismisses the picker.
Cmd+Enter (`secondary-enter`, remappable as `open_in_new_window`) opens the selected
result in a new window in the same app process, even if that repository is already
open. Command-click does the same on picker results and welcome recent entries.
The shortcut is active only inside the recent picker, including its Open repository
fallback; it does not change Enter in other pickers. Ordinary Enter/click follows
`application.single_window_mode`: enabled replaces the originating
viewer, including for a different repository; disabled (the default) opens a new window.
Reopening the same comparison in the reused window preserves its selection. With no viewer window, the command opens a welcome window first.
The picker always offers Open repository below matching repositories as a fallback. Welcome, Compare files
or folders, and Clear recent repositories are also remappable commands; they
start unbound. Repository-only commands are unavailable on Welcome.
Back/Forward navigates central pages as well as comparisons. Welcome uses the
current main window; Accounts opens within Settings and leaves that viewer untouched.

## Key notation

Use GPUI notation in strings:

- `secondary` is Cmd on macOS and Ctrl elsewhere.
- `ctrl`, `alt` and `shift` specify those modifiers explicitly. `alt` is Option
  on macOS. This remains a macOS-first application; these aliases do not imply
  every platform integration is implemented.
- Hyphens join modifiers and a key, such as `"secondary-shift-p"`.
- Shifted punctuation uses the produced character in GPUI's macOS event format:
  `"secondary-}"` represents Cmd+Shift+] and `"secondary-{"` represents
  Cmd+Shift+[ on a US-style layout. This is why the history defaults use braces;
  do not spell these as `"secondary-shift-]"` or `"secondary-shift-["`.
  Character placement can differ with your keyboard layout.
- Spaces separate chord strokes: `"secondary-k 1"` is Cmd+K followed by 1,
  without holding Cmd for the second stroke.
- Multiple strings give alternatives, not a chord:
  `["secondary-down", "alt-f5"]` binds either shortcut to the same command.
- A chord prefix can delay a matching single-stroke shortcut; avoid assigning
  an immediate command to the prefix of another chord unless that is intended.

## Remap application commands: `[keybindings]`

Map a command ID to an array of shortcuts. An override replaces that command's
entire array; unspecified commands inherit defaults. `[]` removes every
shortcut for that command, while leaving its menu/palette action available.
Remove the setting to restore defaults. Use `[]`, not `[""]`, to unbind.

For example, use only F7 for changes and disable the history-panel shortcut:

```toml
[keybindings]
next_change = ["f7"]
previous_change = ["shift-f7"]
toggle_history = []
```

Application shortcuts are active in repository windows, with context-specific
source overrides for change navigation. Application-level commands such as
Quit and Open repository also work without a repository window. Some commands
require suitable content: an evolution command needs jj metadata, for example.
Unbound commands remain remappable; no artificial default is assigned to every
layout/reset/remote-management command merely to fill the table.

| Setting | Default | Command |
| --- | --- | --- |
| `keybindings.open_pull_request` | `[]` | Open pull request… (pick a PR within the command palette, then open its published diff in the viewer) |
| `keybindings.accounts` | `[]` | Accounts… |
| `keybindings.refresh_review_status` | `[]` | Refresh read-only PR checks/reviews without replacing the pinned diff. |
| `keybindings.update_published_review` | `[]` | Explicitly load the latest published PR comparison; the current snapshot stays visible on failure. |
| `keybindings.open_review_in_browser` | `[]` | Open the retained hosted review in its provider. |
| `keybindings.browse_pull_requests` | `[]` | Browse pull requests… (retained central page) |
| `keybindings.connect_account` | `[]` | Connect account… |
| `keybindings.reconnect_account` | `[]` | Reconnect account… |
| `keybindings.disconnect_account` | `[]` | Disconnect account… (asks for confirmation) |
| `keybindings.choose_hosting_workspace` | `[]` | Bitbucket: Choose workspace… |
| `keybindings.check_account` | `[]` | Check account connection… |
| `keybindings.cancel_account_sign_in` | `[]` | Cancel account sign-in |
| `keybindings.import_hosting_setup` | `[]` | Developer: Import hosting setup… |
| `keybindings.about` | `[]` | About Jaywalk |
| `keybindings.open_repository` | `["secondary-o"]` | Open repository… |
| `keybindings.open_ssh_repository` | `[]` | Open SSH repository… |
| `keybindings.open_recent` | `["ctrl-r"]` | Open recent repository |
| `keybindings.open_in_new_window` | `["secondary-enter"]` | Open selected recent repository in a new window (recent picker only) |
| `keybindings.compare_paths` | `[]` | Compare files or folders |
| `keybindings.show_welcome` | `[]` | Welcome |
| `keybindings.clear_recent` | `[]` | Clear recent repositories |
| `keybindings.find_file` | `["secondary-shift-p"]` | Find any repository file |
| `keybindings.show_commands` | `["secondary-p", "f1"]` | Command palette |
| `keybindings.show_settings` | `["secondary-,"]` | Show the native Settings window |
| `keybindings.show_default_settings` | `[]` | Show the read-only built-in defaults |
| `keybindings.open_settings` | `[]` | Open the TOML file in the configured editor |
| `keybindings.open_keybindings` | `[]` | Open active keybindings profile |
| `keybindings.select_keybindings` | `[]` | Select keybindings profile… |
| `keybindings.version_patch` | `["secondary-k p"]` | Version patch |
| `keybindings.since_previous` | `["secondary-k s"]` | Since previous version |
| `keybindings.refresh` | `["secondary-r"]` | Refresh recorded changes |
| `keybindings.all_changes` | `["secondary-shift-b"]` | All changes |
| `keybindings.overview` | `["secondary-k o"]` | Changeset overview |
| `keybindings.search_history` | `[]` | Find in history (`/` palette mode) |
| `keybindings.load_more_history` | `[]` | Load another graph page |
| `keybindings.latest_history` | `[]` | Return the graph to latest history |
| `keybindings.go_to_reference` | `[]` | Go to branch or bookmark in the command palette |
| `keybindings.remote_history_sources` | `[]` | Toggle individual remote history sources in the command palette |
| `keybindings.review_selected_reference` | `["shift-enter"]` | Review selected branch changes (branch/bookmark picker only) |
| `keybindings.show_references` | `["secondary-k r"]` | Browse references |
| `keybindings.toggle_reference_labels` | `[]` | Toggle reference labels |
| `keybindings.show_all_remotes` | `[]` | Show all remote history |
| `keybindings.hide_all_remotes` | `[]` | Hide all remote history |
| `keybindings.reveal_selected_revision` | `["secondary-k h"]` | Reveal inspected revision in history |
| `keybindings.toggle_history` | `["secondary-b"]` | Toggle history panel |
| `keybindings.toggle_files` | `["secondary-shift-e"]` | Toggle changed files panel |
| `keybindings.toggle_change_evolution` | `["secondary-k e"]` | Toggle change evolution |
| `keybindings.toggle_file_evolution` | `["secondary-k f"]` | Toggle file evolution |
| `keybindings.toggle_wrap` | `["alt-z", "secondary-k z"]` | Toggle word wrap |
| `keybindings.toggle_unchanged_lines` | `[]` | Toggle overview-style unchanged-line folding in single-file inline/side-by-side diffs. |
| `keybindings.toggle_line_numbers` | `["secondary-;"]` | Toggle line numbers |
| `keybindings.view_inline` | `["secondary-k 1"]` | View: inline |
| `keybindings.view_side_by_side` | `["secondary-k 2"]` | View: side by side |
| `keybindings.view_fluid` | `["secondary-k 3"]` | View: Fluid |
| `keybindings.go_back` | `["secondary-alt-left"]` | Back through visited views |
| `keybindings.go_forward` | `["secondary-alt-right"]` | Forward through visited views |
| `keybindings.next_change` | `["secondary-down", "alt-f5"]` | Next change |
| `keybindings.previous_change` | `["secondary-up", "alt-shift-f5"]` | Previous change |
| `keybindings.next_file` | `["secondary-]", "alt-down"]` | Next file |
| `keybindings.previous_file` | `["secondary-[", "alt-up"]` | Previous file |
| `keybindings.next_revision` | `["secondary-}", "secondary-alt-down"]` | Next revision |
| `keybindings.previous_revision` | `["secondary-{", "secondary-alt-up"]` | Previous revision |
| `keybindings.zoom_in` | `["secondary-="]` | Increase font size |
| `keybindings.zoom_out` | `["secondary--"]` | Decrease font size |
| `keybindings.reset_zoom` | `["secondary-0"]` | Reset font size |
| `keybindings.reset_layout` | `[]` | Reset panel layout |
| `keybindings.history_left` | `[]` | Move history to left |
| `keybindings.history_right` | `[]` | Move history to right |
| `keybindings.files_left` | `[]` | Move changed files to left |
| `keybindings.files_right` | `[]` | Move changed files to right |
| `keybindings.swap_sidebars` | `[]` | Swap sidebar order |
| `keybindings.change_evolution_sidebar` | `[]` | Dock change evolution below history |
| `keybindings.change_evolution_bottom` | `[]` | Dock change evolution at bottom |
| `keybindings.file_evolution_sidebar` | `[]` | Dock file evolution below changed files |
| `keybindings.file_evolution_bottom` | `[]` | Dock file evolution at bottom |
| `keybindings.reset_interface` | `[]` | Reset repository interface choices |
| `keybindings.quit` | `["secondary-q"]` | Quit Jaywalk |
| `keybindings.close_window` | `["secondary-w"]` | Close window |
| `keybindings.minimize` | `["secondary-m"]` | Minimize |
| `keybindings.fullscreen` | `["ctrl-secondary-f"]` | Toggle full screen |
| `keybindings.hide` | `["secondary-h"]` | Hide Jaywalk |
| `keybindings.hide_others` | `["secondary-alt-h"]` | Hide others |
| `keybindings.show_all` | `[]` | Show all |

## Remap widget shortcuts: `[[keymap]]`

Framework actions cover source editing/navigation, clipboard operations,
selection, tree navigation, palette confirmation/cancellation and other
controls. These are separate from application commands. Advanced overrides
rebind existing actions in their original contexts, preserving their action
parameters; they do not invent new actions or change a control's behavior.

| Setting | Default | Meaning |
| --- | --- | --- |
| `keymap` | `[]` | Advanced widget-action overrides in the profile. Entries require `action` and `keys`; optional `context` and `from` select original bindings. |

Each `[[keymap]]` entry has these fields:

| Field | Required | Meaning |
| --- | --- | --- |
| action | Yes | Exact framework action name, such as `"input::Copy"` or `"ui::SelectDown"`. |
| keys | Yes | Replacement shortcut array. `[]` disables matching defaults. |
| context | No | Match one exact original context predicate. Omitted matches every original context for this action; `""` selects global bindings. |
| from | No | Select one original shortcut, including a complete chord. Useful for actions whose original shortcuts carry different parameters. |

If you copied the complete shipped keyboard defaults, remove their top-level `keymap = []`
before adding `[[keymap]]` entries; TOML cannot define the same array twice.
For a normal overrides-only file, just add the entries below. To restore every
widget default, remove all `[[keymap]]` entries or set `keymap = []` at the root
of the file, before any section headers. The array replaces defaults as a whole.

### Copy without changing where it works

This replaces the default Copy shortcuts in every original context, including
source, diff and text input. It keeps the focus predicates rather than making
Copy a global action everywhere:

```toml
[[keymap]]
action = "input::Copy"
keys = ["secondary-insert"]
```

### Tree-only navigation

Limit plain J/K keys to the tree so they do not consume text typed into a search
field or palette:

```toml
[[keymap]]
action = "ui::SelectDown"
context = "Tree"
keys = ["j"]

[[keymap]]
action = "ui::SelectUp"
context = "Tree"
keys = ["k"]
```

### Replace one parameterized shortcut

Some actions have several defaults with different parameters. Selecting the
original shortcut preserves its payload and leaves other variants unchanged:

```toml
[[keymap]]
action = "ui::Confirm"
context = "Command"
from = "enter"
keys = ["ctrl-enter"]
```

Use a matching original predicate, not a new desired scope. `context = "Input"`
selects defaults already bound in `Input`; it does not move bindings from
`Diff` into `Input`. Predicates use GPUI expressions (`&&`, `||`, `!`, `>` and
context values), but a selector must normalize to an existing predicate.
`from` refers to the pristine default shortcut, even after earlier reloads.

### Common framework actions and contexts

| Actions | Typical original context | Purpose |
| --- | --- | --- |
| `input::Copy`, `input::SelectAll` | `Input`, `Diff`, and other registered contexts | Clipboard copy and select all; omit context to update every default. |
| `input::MoveLeft`, `input::MoveRight`, `input::MoveUp`, `input::MoveDown` | `Input` | Cursor navigation. |
| `input::MoveToStart`, `input::MoveToEnd` | `Input` | Start/end of source or text. Review change bindings take precedence in read-only source. |
| `input::Search` | `Input` | The input component's search action where supported. This does not add search to views without that feature. |
| `ui::SelectUp`, `ui::SelectDown` | `Tree`, `Command` and other controls | Navigate rows. |
| `ui::SelectLeft`, `ui::SelectRight` | `Tree` | Collapse/expand or navigate tree hierarchy. |
| `ui::Confirm` | `Command`, `Tree` and other controls | Confirm a choice; use `from` for parameterized variants. |
| `ui::Cancel` | `Command` and other controls | Cancel/dismiss. |
| `diff::ScrollUp`, `diff::ScrollDown`, `diff::ScrollLeft`, `diff::ScrollRight` | `Diff` | Scroll the standard/overview diff. |
| `diff::PageUp`, `diff::PageDown`, `diff::First`, `diff::Last` | `Diff` | Page or endpoint navigation. |
| `diff::ExtendUp`, `diff::ExtendDown` | `Diff` | Extend source-line selection. |

Framework action names and original predicates follow the bundled GPUI Kit
version. A rule that matches no original binding is an error, not a silently
ignored customization. Other registered widget actions can be remapped using
the same mechanism; the list above is a guide to common controls, not a whitelist.

## Validation, priority and live updates

- Invalid keystrokes/context expressions, unknown fields, empty shortcut strings
  and duplicate application shortcuts assigned to different commands reject the
  settings update. Unknown application command IDs are errors too.
- Advanced rules are resolved against the app's actual toolkit defaults before
  installing them. Unknown action/context/from combinations, overlapping rules,
  or conflicting replacement keys in an identical context produce an error.
  Unbind the competing action or narrow the rule with `context`/`from`.
- Contexts can intentionally reuse keys. A plain arrow in a search input need
  not do the same thing as that arrow in a tree. More specific/deeper widget
  contexts take priority over application-wide commands. Review-specific
  bindings override normal movement only in read-only source/diff contexts.
- A rejected live update keeps the previous configuration and keymap active.
  A startup error is reported through launch diagnostics; use `--foreground`
  when investigating it. New-window requests with invalid rules are rejected
  without replacing the active keymap.
- Reload starts from retained pristine widget defaults, not the already-remapped
  map. Removing a rule restores the original binding. Later component bindings
  are incorporated when the keymap version changes; the app does not discard
  them when rebuilding application shortcuts.
- The keymap is application-wide. Opening with another config or saving changed
  bindings applies that map to the shared app process. It is not part of the
  remembered per-repository interface state.

## Why these defaults

The navigation grouping is deliberate: Cmd+arrows moves within a diff,
Cmd+brackets moves between files, and adding Shift moves through history.
The overview is the position before history entry one. These are Jaywalk's
chosen defaults, not a claim that every diff app agrees.

The comparison checked shipped resources from Fork 2.71.1, Kaleidoscope 3.9 and
Sublime Merge Build 2132 without launching them, plus official shortcut references.
This compares shipped defaults, not personal overrides or every dynamic menu.

- Fork, Kaleidoscope and Sublime Merge share Cmd+F / Cmd+G / Cmd+Shift+G for
  find/next/previous match. Cmd+, is the familiar settings shortcut.
- Fork and Sublime Merge use Cmd+P for quick launch/palette-style access, while
  Jaywalk defaults to Cmd+P for commands (`>`) and Cmd+Shift+P for files
  (no prefix). Both actions can be remapped in keybindings.
- Kaleidoscope documents Cmd+Down/Up for change navigation. VS Code uses
  Option+F5 / Option+Shift+F5, with F7-family accessible diff navigation. Jaywalk
  uses Cmd+arrows as primary and Option+F5 / Option+Shift+F5 as alternate bindings.
- File/history navigation varies. Kaleidoscope's installed menu assigns
  Ctrl+Cmd+Up/Down to files; Sublime Merge assigns Cmd+Shift+brackets to file
  tabs and Option+Up/Down to commit ancestry. Jaywalk follows its explicit
  grouping above instead of treating either convention as universal.
- Zed's Cmd+; for line numbers and Cmd+K, Z for wrapping are useful precedents;
  Option+Z remains the VS Code-style wrap shortcut. The Cmd+K number/evolution
  chords are Jaywalk-specific choices. Less frequent placement/reset commands
  stay unbound until the user assigns them.

References:

- [Fork's official macOS shortcuts](https://github.com/fork-dev/Docs/blob/master/keyboard-shortcuts-mac.md).
- [Kaleidoscope change navigation](https://blog.kaleidoscope.app/2024/12/30/navigating-changes-and-conflicts/).
- [Sublime Merge key bindings](https://www.sublimemerge.com/docs/key_bindings), including where its packaged defaults live.
- [VS Code's default macOS keybindings](https://github.com/microsoft/vscode-docs/blob/main/build/keybindings/doc.keybindings.osx.json).
- [Zed's default macOS keymap](https://github.com/zed-industries/zed/blob/main/assets/keymaps/default-macos.json).

## Panel and context commands

These commands are unbound by default and can be assigned in a profile. File
actions use the active file from keyboard/palette; row menus retain their own
subject. See [context menus](context-menus.md).

| Profile key | Default | Meaning |
| --- | --- | --- |
| `keybindings.open_file` | `[]` | Open file diff |
| `keybindings.copy_path` | `[]` | Copy working-tree path |
| `keybindings.copy_relative_path` | `[]` | Copy relative path |
| `keybindings.copy_file_name` | `[]` | Copy file name |
| `keybindings.reveal_in_file_manager` | `[]` | Reveal working-tree location |
| `keybindings.collapse_files` | `[]` | Collapse all folders |
| `keybindings.expand_files` | `[]` | Expand all folders |
| `keybindings.reveal_file` | `[]` | Reveal active file in sidebar |
| `keybindings.file_list` | `[]` | Show file list |
| `keybindings.file_tree` | `[]` | Show directory tree |
| `keybindings.tree_changed` | `[]` | Show changed files |
| `keybindings.tree_all` | `[]` | Show all repository files |

| `keybindings.inspect_revision` | `[]` | View commit changes |
| `keybindings.show_change_evolution` | `[]` | Show change evolution |
| `keybindings.copy_commit_id` | `[]` | Copy commit ID |
| `keybindings.copy_change_id` | `[]` | Copy change ID |
| `keybindings.copy_commit_message` | `[]` | Copy commit message |
| `keybindings.copy_operation_id` | `[]` | Copy operation ID |
| `keybindings.toggle_evolution_groups` | `[]` | Toggle repeated version groups |
| `keybindings.toggle_unchanged_versions` | `[]` | Toggle unchanged versions |

| `keybindings.collapse_overview` | `[]` | Collapse all overview files |
| `keybindings.expand_overview` | `[]` | Expand all overview files |
| `keybindings.overview_context` | `[]` | Show changed lines with context |
| `keybindings.overview_full` | `[]` | Show full overview files |

| `keybindings.current_work` | `[]` | Current work |
| `keybindings.opened_comparison` | `[]` | Opened comparison |

| `keybindings.choose_review` | `[]` | Choose branch or range… |
| `keybindings.choose_review_base` | `[]` | Choose comparison base… |
| `keybindings.branch_changes` | `[]` | Review branch containing this commit… |
| `keybindings.merged_branch` | `[]` | Review merged branch changes |
| `keybindings.merge_result` | `[]` | Review merge result |

Full-file diffs show the current navigation position as “Change X of Y”. Folded
single-file diffs show “Y changes”; next/previous change buttons and commands
are inactive until Show full file is selected. Range disclosures work in both
standard modes and expand both aligned panes together.

The reference browser has a search field. Type to filter qualified local/remote
names, use Up/Down and Enter to reveal a reference, and Escape to clear the query
then close. These are focused widget navigation keys, like command-palette
navigation; the command that opens the reference browser remains remappable.
Copy and Review branch changes remain available on reference rows.

## Comparing history endpoints

Normal click inspects a revision. Cmd-click (macOS) or Ctrl-click (Linux) compares
the inspected revision with the clicked revision. From an aggregate, its right
endpoint is the anchor. Clicking that same endpoint leaves the view unchanged.
Pair ordering follows `comparison.pair_order`; explicit CLI direction is retained.

The following commands are unbound by default and can be mapped in a keybinding
profile: `compare_revision` (also in a history row's context menu),
`swap_comparison`, `reveal_comparison_left`, `reveal_comparison_right`, and
`diff_from_branch_point` (choose a base for the selected revision). L/R controls
in the comparison header reveal endpoints without changing the inspected file.
All changes restores the pair after inspecting a commit; Current work returns
to the workspace. Back/Forward restores the pair and captured contents.

### Comparison and invisible characters

These commands require a loaded comparison and are unbound by default. Add their
keys to the selected keybindings profile to assign shortcuts. Commands override
current-viewer defaults without editing config; active ignore rules appear in the
comparison caption. They preserve source bytes for copying.

| Key | Command |
| --- | --- |
| `toggle_whitespace_differences` | Toggle exact comparison / last ignore-whitespace mode |
| `whitespace_exact` | Compare whitespace exactly |
| `whitespace_trailing` | Ignore trailing whitespace |
| `whitespace_changes` | Ignore changes in whitespace amount |
| `whitespace_all` | Ignore all whitespace |
| `toggle_ignore_line_endings` | Toggle ignoring CRLF/LF differences |
| `toggle_ignore_blank_lines` | Toggle ignoring blank-line changes |
| `toggle_word_highlight` | Toggle word-level highlighting |
| `toggle_show_whitespace` | Toggle visible spaces and tabs |
| `toggle_show_line_endings` | Toggle visible line endings |
| `toggle_whitespace_errors` | Toggle whitespace error highlighting |

In the overview, single-click a changed file in the file list or tree to scroll
to its section; double-click to open its individual diff. In an individual diff,
a single click opens the selected file. Files without an overview section open
directly. The file panel highlights the file currently being read in the overview.

The command palette offers **Go to branch or bookmark…**, with fuzzy search of
the same captured local and remote references as the branch browser. Enter opens
the selected history target; Shift+Enter reviews the branch changes using the
existing comparison-base flow. Both actions preserve local checkout state.
**Remote history sources…** lists each remote with its visible/hidden state, plus
Show all / Hide all actions. Enter toggles a source without closing the picker or
clearing its query. Hidden references remain searchable and can be opened.
These pickers use the loaded reference snapshot and do not fetch from remotes.

In `/` mode, plain text searches commit messages, author names, ID prefixes and
reference labels in the captured history sources. Terms combine with AND; a
hexadecimal token of four or more characters searches Git commit/jj commit ID
prefixes, and other terms can match jj change IDs. Use quotes for phrases or
filter values with spaces, such as `/author:"Example Author" "fix crash"`.
`after:YYYY-MM-DD` is inclusive and `before:YYYY-MM-DD` is exclusive, based on the
authored calendar date shown in the metadata. Invalid filters show a message
inside the picker. Results remain in history order; Enter inspects/reveals a
commit, while typing and selecting rows leave the current diff intact. **Load
more matches…** stays in the picker. Escape or switching mode cancels the query.
Local searches stream repository metadata beyond loaded graph pages; hosted
reviews search only their available acquired PR commits. No network fetches or
checkout changes are performed.

## Setup and command-line integration

**Set up Jaywalk…** (`show_setup`), **Install or check jw command…** (`install_cli`) and **Check for updates…** (`check_updates`) are available without a repository, start unbound, and can be remapped through the normal keybinding profile. macOS also lists them in the Jaywalk menu. First-open setup is optional and can be revisited through `show_setup`; its Show settings action opens the separate Settings window without finishing Setup or granting update consent. CLI setup reports discovered commands, offers a default/custom directory and copies manual installation/PATH instructions. An explicit `check_updates` action authorizes a manual check even if automatic checks are off; unconfigured development/rehearsal builds show an explanation without contacting a server.

The separate native Settings window uses Cmd/Ctrl+, by default. An explicit saved `open_settings` binding remains the file-opening action; overlapping inherited `show_settings` shortcuts are omitted unless you explicitly bind both (which is still rejected as a conflict). Settings categories, key/title/description search, Changed from defaults and per-setting Reset all work without a repository. Edit TOML remains available; Reset removes the override rather than pinning the current default.

Visible command actions show their configured shortcut beside text labels, or
in tooltips for icon-only controls. Hints follow remaps, omitted bindings and
complete multi-stroke chords; unbound commands have no shortcut badge.

Within Settings, Cmd/Ctrl+S saves the window-local draft. The Save button displays
its active shortcut. Escape reverts an unfinished field, clears search, or asks
to close; unsaved changes prompt Save / Discard / Cancel. Close-window and Quit
commands use the same guard. Edits in the settings UI apply only after Save;
external TOML edits retain their normal live reload behavior.

Code themes: `select_code_theme`, `import_code_theme` and `inspect_code_theme`
start unbound and can be remapped normally. They open the shared Settings theme
controls, explicit local file chooser and coverage inspection respectively,
without requiring an open repository. Selection follows Settings Save/Discard.
