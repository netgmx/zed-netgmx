# Lightweight fork

This branch (`lightweight`) is a trimmed build of Zed focused on the editor, Git and the
terminal. AI, collaboration, sign-in, the debugger UI, telemetry upload, auto-update and a
handful of developer tools are cut out of the `zed` binary.

Base: upstream `main` at `ce4f619654` ("gpui_windows: Don't draw the system border around
pop-up windows").

The removed crates are **not deleted** from `crates/`. They are only unlinked from the `zed`
binary. Keeping them avoids huge merge conflicts with upstream; `cargo build` / `cargo run`
only build `crates/zed` (the workspace `default-members`), so the unlinked crates are never
compiled. Some of them no longer compile on their own (see "Known limitations").

## Result

| | Before | After |
|---|---|---|
| Crates in the `zed` dependency graph | 1093 | 916 |
| Workspace crates in the `zed` dependency graph | 227 | 166 |

Measured with `cargo tree -p zed -e normal --prefix none | awk '{print $1}' | sort -u`.

Gone from the graph, among others: all LLM provider crates (Anthropic, OpenAI, Bedrock +
the whole AWS SDK, Google, Ollama, Mistral, DeepSeek, …), Copilot, LiveKit + `webrtc-sys`,
`cpal` / `rodio`, screen capture (`zed-scap`), LMDB (`heed`, used by the prompt store).

## What was removed

### Tier 1 — features unhooked from `crates/zed`

Their `init` calls, panels, status bar items, toolbar items, menus and URL handlers were
removed from `crates/zed`, and the crates were dropped from `crates/zed/Cargo.toml`.

| Area | Crates no longer linked |
|---|---|
| AI / agent | `agent`, `agent_ui`, `agent_servers`, `agent_settings`, `agent_skills`, `acp_thread`, `acp_tools`, `action_log`, `language_model`, `language_models`, `language_model_selector`, `prompt_store`, `web_search`, `web_search_providers`, `sidebar` (agent threads sidebar), all provider crates |
| Edit prediction | `edit_prediction`, `edit_prediction_ui`, `codestral`, `copilot`, `copilot_chat`, `copilot_ui`, `ai_onboarding` |
| Collaboration / sign-in | `collab_ui`, `call`, `channel`, `livekit_client`, `audio` |
| Debugger | `debugger_ui`, `debugger_tools`, `dap_adapters`, `debug_adapter_extension` |
| Notebooks | `repl` |
| Onboarding / feedback | `onboarding`, `feedback` |
| Telemetry / reliability | `hang_telemetry`, `input_latency_ui`, `zed::telemetry_log`, `zed::reliability` (crash/hang upload, staff build timings) |
| Developer tools | `component_preview`, `inspector_ui`, `miniprofiler_ui`, `journal` |
| Auto-update | `auto_update_ui` (the `auto_update` crate stays linked, see Tier 3) |
| Visual tests | `zed-visual-test-runner` binary and the `visual-tests` feature (built on the agent test harness) |

Files in `crates/zed`:

- `src/main.rs` — calls `title_bar::init` directly: upstream only calls it from
  `collab_ui::init`, so without this line the window has no title bar (no application menu,
  project/branch pickers or window buttons). Removed init calls for everything above, the telemetry start-up block
  (`system_id` / `installation_id`, "App Opened" events), automatic sign-in (`authenticate`),
  onboarding on first launch, `zed://agent`, `zed://skill` and channel link handling,
  `reliability` module.
- `src/zed.rs` — removed agent panel, collab panel, debug panel, the agent threads sidebar
  registration, edit prediction status button, input latency reporting, the AGENTS.md
  watcher, DAP / ACP / telemetry log toolbar items, agent diff toolbar, multibuffer hint
  (onboarding), merge-conflict "resolve with agent" status item.
- `src/zed/open_listener.rs` — removed `AgentPanel` / `InstallSkill` request kinds and
  channel links; first launch opens an empty editor instead of onboarding.
- `src/zed/app_menus.rs` — removed Collab/Debugger/Agent panel items, Debugger run items,
  Check for Updates, release notes, telemetry log, onboarding, feedback and social links.
- `src/zed/quick_action_bar.rs` — removed inline-assist button, "Add to Agent Thread" and
  the REPL menu.
- Deleted: `src/zed/edit_prediction_registry.rs`, `src/zed/telemetry_log.rs`,
  `src/zed/quick_action_bar/repl_menu.rs`, `src/reliability*`, `src/visual_test_runner.rs`,
  `src/zed/visual_tests.rs`.

Kept on purpose although marked optional in the original plan: `dev_container`,
`svg_preview`, `tabular_data_preview`, `which_key` (small, editor-related).

### Tier 2 — cuts inside core crates

The rule here was: remove only code that needs a removed crate, plus the sign-in UI, to keep
the diff against upstream small.

| Crate | Change |
|---|---|
| `client` | `Telemetry::report_event` returns early (outside unit tests), so no event is ever queued or uploaded. One-line change in `src/telemetry.rs`. |
| `title_bar` | Removed Sign In button, "Signing in…" label, connection status, collaborator list and call controls (`collab.rs`), update indicator (`update_version.rs`), plan chip (`plan_chip.rs`), Classic/Agentic layout actions. The user menu now only has Settings, Keymap, Themes, Icon Themes, Extensions. Dropped deps `agent_settings`, `auto_update`, `call`, `channel`, `livekit_client`, `cloud_api_types`, `rpc`, `semver` and the `screen-capture` gpui feature. |
| `git_ui` | Removed AI commit message generation (button, model picker, prompt building, configuration tooltip, `GenerateCommitMessage` handler), "Resolve with Agent" on conflicts, the merge conflict status item (`MergeConflictIndicator`, agent-only), "Review Diff" button in branch diff. Dropped deps `agent_settings`, `language_model`, `language_model_selector`, `prompt_store`. The optional `call` feature is no longer enabled by `zed`. |
| `settings_ui` | Removed pages AI, Collaboration (audio), Debugger; sections Privacy (telemetry) and Auto Update; the edit-prediction parts of language settings and the status bar; sub-pages LLM providers, external agents, MCP servers, skills, skill creator, tool permissions, sandbox, edit prediction providers; Ollama model picker and audio device renderers. Dropped deps `agent`, `agent_settings`, `agent_skills`, `audio`, `codestral`, `context_server`, `copilot`, `copilot_ui`, `cpal`, `edit_prediction`, `edit_prediction_ui`, `http_proxy`, `language_model`, `rodio`, `zed_credentials_provider`. |
| `workspace` | `MultiWorkspace::multi_workspace_enabled` always returns `false` (the multi-workspace sidebar comes from the agent crates; upstream behaves the same with `disable_ai: true`). Agent card and "Return to Onboarding" removed from the welcome page. Dropped dep `agent_settings`; `multi_workspace_tests.rs` deleted. |
| `diagnostics` | Removed inline-assist toolbar button. Dropped dep `agent_settings`. |
| `file_finder` | Removed channel search results (`Match::Channel`). Dropped deps `channel`, `fuzzy`. |
| `language_tools` | Removed Copilot language-server sync in the LSP log. Dropped dep `edit_prediction`. |
| `zed` / `gpui_platform` | Dropped the `screen-capture` feature (only used for collab screen sharing). |

### Keymaps

The default keymaps are loaded with `.unwrap()`; a binding to an action whose crate is not
linked crashes Zed at startup. `script/lightweight-strip-keymaps` removes:

- bindings whose action is not registered in the built binary, and
- bindings in namespaces of removed features whose actions still exist in `zed_actions` but
  have no handler: `agent`, `agents_sidebar`, `assistant`, `auto_update`, `collab`,
  `debug_panel`, `debugger`, `multi_workspace`.

Context blocks left empty are removed. Comments directly above a removed binding are removed
only when they mention a removed feature. The first run removed 619 bindings from
`assets/keymaps/**`.

### Tests removed with their features

`git_ui` commit-message prompt/diff-compression tests, `settings_ui` skills and LLM-provider
tests, `workspace/src/multi_workspace_tests.rs`, `zed` `zed://agent` / `zed://skill` URL
parsing tests, the VSCode-overlay step of `test_base_keymap` (it asserted `f5 →
debugger::Start`), and the onboarding `FIRST_OPEN` setup in startup tests.

Tests that exercise behaviour the fork switches off are kept but marked
`#[ignore = "lightweight fork: …"]`, so they merge cleanly with upstream:

- multi-workspace (several projects in one window): 5 in `workspace`
  (`persistence.rs`, `workspace.rs`) and 11 in `zed` (`zed.rs`, `open_listener.rs`);
- AI on/off: `test_disable_ai_filters_keybindings`,
  `test_disable_ai_menu_update_with_malformed_keymap`, `test_reload_keymaps_rebuilds_menus`;
- `test_action_namespaces` (snapshot of all registered action namespaces).

`git grep -n 'lightweight fork'` lists every marker and comment the fork adds.

## Added in the fork

### Commit details in the Git panel's History tab

Upstream opens a commit diff tab with every changed file when a commit is clicked in the
History tab. Here:

- History rows alternate their background (odd rows get the 5% text tint that striped
  tables use).
- Clicking a commit (or Enter) switches the History tab to a detail view: a back button
  (Escape also works), the commit message, author and date, and the list of changed files
  (up/down and Enter work in that list).
- Clicking a changed file opens that one file as a side-by-side diff of the whole file,
  not only the changed hunks.
  The scrollbar marks the changed parts in the version-control colours (added, modified,
  deleted), as in a normal file editor; the `scrollbar.git_diff` setting turns this off.
- That view has no commit header and no foldable file header. A single flat bar above the
  diff shows the file name, its directory and the short SHA, up/down arrows that jump to
  the previous or next change, and an "Open File" button that opens the file's current
  version in a new tab. The button is disabled when the file no longer exists.
- Every other place that opens one file of a commit uses the same view:
  `CommitView::open` passes its options through `showing_single_file_whole`, which turns
  on `full_file` whenever there is a `file_filter`. A commit opened for a file it changed
  (`reveal_file`: blame, commit tooltips, the Git Graph of a file's history) shows only
  that file. Clicking a file in the Git Graph's commit details is covered as well.
- Opening a whole commit (Git Graph double click, "View Diff", `git show`, blame of a file
  the commit didn't change) shows its first file the same way, and opens the Git panel's
  History tab on that commit's details with that file selected, so the other files are
  one click away (`GitPanel::show_commit_in_history`, only when the panel shows the
  commit's repository). Stashes are still shown whole.
- Single-file diffs open with the cursor on the first change, scrolled to the centre
  (`select_first_change` in `commit_view.rs`). `SoloDiffView` uses it as well, replacing
  upstream's `go_to_hunk_before_or_after_position` call, which skipped a change on the
  first line.

Code:

- `crates/git_ui/src/git_panel.rs`: `HistoryCommitDetail` state,
  `open_history_commit_detail`, `render_history_commit_detail*`, and the History branches of
  `cancel`, `select_next`, `select_previous` and `open_diff`.
- `crates/git_ui/src/commit_view.rs`: the `full_file` option of `CommitViewOptions`
  (one excerpt per file covering the whole file, always split, scrollbar diff markers
  enabled through `set_allow_git_diff_scrollbar_markers`). With `full_file` and a
  `file_filter`, the multibuffer is built `without_headers` and `render_single_file_bar`
  replaces `render_header`.

When merging upstream, conflicts here are most likely in `render_commit_history` (the
commit row's `on_click`) and in `CommitViewOptions` constructors.

### Changed files open as a single whole-file diff

`assets/settings/default.json` sets `git_panel.entry_primary_click_action` to `file_diff`
(upstream: `project_diff`). Clicking a changed file in the Changes tab therefore opens only
that file, whole and side by side, with the changes marked on the scrollbar: the same view
as a file in the History tab's commit details. This relies on the upstream defaults
`diff_view_style: "split"` and `file_diff.show_full_file: true`. A double click still opens
the project diff with all changed files. `SoloDiffGitToolbar` (`solo_diff_view.rs`) gains
an "Open File" button next to its previous/next change arrows; this view already had no
file header.

### Project panel on the left

`assets/settings/default.json` sets `project_panel.dock` to `left` (upstream: `right`), so
the project panel is on the left and the Git panel stays on the right (its upstream
default). `test_focus_follows_mouse_into_blank_area` in
`crates/project_panel/src/project_panel_tests.rs` hovers the left side of the window to match.

## Portable AppImage

`script/lightweight-appimage` builds a single-file `target/appimage/Zed-<version>-<commit>-x86_64.AppImage`
that runs on x86_64 distributions with glibc 2.31 or newer (Ubuntu 20.04, Debian 11,
Fedora 32 and later).

- It builds in an Ubuntu 20.04 container with Podman (`CONTAINER_ENGINE=docker` for
  Docker), the same base system and clang 18 as the official Linux releases. Building
  directly on a new distribution would make the binary require that distribution's glibc.
- Inside the container it runs the standard `script/bundle-linux --skip-sentry` and
  repackages the resulting `zed-dev.app` with `appimagetool`. The AppImage's `AppRun`
  starts `libexec/zed-editor` directly, because the `bin/zed` CLI exits after launching
  the editor and an AppImage is unmounted when its entry process exits.
- The Rust toolchain, cargo cache, build output and `appimagetool` are kept in
  `~/.cache/zed-lightweight-appimage` (`ZED_APPIMAGE_CACHE`), so `target/` is untouched and
  later builds are incremental.

Running the AppImage needs FUSE 2 (`libfuse2` / `fuse-libs`) on the target computer, or start
it with `--appimage-extract-and-run`. It uses its own settings directory only if started with
`--user-data-dir`.

## Behaviour changes to be aware of

- No sign-in, ever: no automatic sign-in on startup and no Sign In button. `client::Client`
  still exists because many core crates use it as a type (and for HTTP).
- No telemetry: events are dropped in `Telemetry::report_event`. `telemetry.log` stays empty.
  Crash minidumps are only written locally (and only with `ZED_GENERATE_MINIDUMPS=1`); nothing
  uploads them.
- No auto-update checks (the updater is never initialised).
- `zed://agent`, `zed://skill` and `zed.dev/channel/...` links are no longer handled.
- Settings keys for removed features (`agent`, `edit_predictions`, `collaboration_panel`, …)
  are still accepted in `settings.json` — `settings_content` is unchanged — they just do
  nothing.
- Opening a second project opens a second window (as upstream does with `disable_ai: true`);
  there is no project sidebar grouping several projects in one window.
- Breakpoints can still be toggled in the gutter (they live in `editor`/`project`), but there
  is no debugger to use them.

## Tier 3 — still linked, deliberately

| Crate | Why it stays |
|---|---|
| `client`, `rpc`, `proto`, `remote` | Core types; SSH remote editing needs them. |
| `auto_update` | `remote_connection` uses it to download the SSH remote-server binary. |
| `dap`, `context_server` | Spread through `project` / `editor`; removing them is a large refactor. |
| `extension`, `extension_host` | Languages, grammars and themes come through extensions. |
| `telemetry`, `telemetry_events` | Tiny; `telemetry::event!` calls are everywhere. Events are dropped by `client`. |
| `notifications` | Only `status_toast` is used (by `git_ui`, `project_panel`, `keymap_editor`). |
| `edit_prediction_types`, `language_model_core`, `cloud_api_types`, `cloud_llm_client`, `zeta_prompt` | Small type crates referenced by `editor`, `settings_content` and `client`. |

## Known limitations

- `cargo build --workspace` / `cargo check --workspace` fail: the unlinked `collab_ui` uses
  `title_bar::collab`, removed in Tier 2 (the other unlinked crates still compile). Build and
  test with `-p <crate>`; `cargo build` alone builds only `zed`.
- Crates that only `zed` used (`acp_tools`, `auto_update_ui`, `component_preview`,
  `edit_prediction_ui`, `feedback`, `hang_telemetry`, `input_latency_ui`, `inspector_ui`,
  `journal`, `miniprofiler_ui`, `onboarding`, `repl`, `sidebar`, `web_search_providers`) were
  removed from `[workspace.dependencies]` in the root `Cargo.toml` to silence cargo's
  `unused workspace dependency` warning; they stay workspace members. If a merge brings that
  warning back for another crate, delete its entry the same way.
- `git_ui` still contains the review-comment feature ("Send Review to Agent" appears only if
  you add review comments in a branch diff); it does not pull in any removed crate.

## Upgrading from upstream

1. Add the upstream remote once:

   ```sh
   git remote add upstream https://github.com/zed-industries/zed.git
   ```

2. Merge (rebasing replays every fork commit and is harder to redo):

   ```sh
   git fetch upstream
   git checkout lightweight
   git merge upstream/main
   ```

3. Resolve conflicts:

   - `assets/keymaps/**`: take upstream's version (`git checkout --theirs assets/keymaps`);
     they are regenerated in step 5.
   - `Cargo.lock`: take upstream's version; cargo fixes it on the next build.
   - Deleted files (`title_bar/src/collab.rs`, `settings_ui/src/pages/*`,
     `zed/src/reliability*`, …) modified upstream: keep them deleted (`git rm <path>`).
   - Everything else: keep upstream's change and re-apply the removal described in this
     file. The hot spots are `crates/zed/src/main.rs` (init list), `crates/zed/src/zed.rs`
     (panels, status bar, toolbar), `crates/settings_ui/src/page_data.rs`,
     `crates/git_ui/src/git_panel.rs` and `crates/title_bar/src/title_bar.rs`.

4. Make it compile, then remove what upstream newly wired in:

   ```sh
   cargo check -p zed
   cargo tree -p zed -e normal -i <crate>   # why is a removed crate back?
   ```

   Watch for init functions of removed crates that initialise a crate we keep (that is how
   the title bar got lost: `collab_ui::init` calls `title_bar::init`). For each removed
   crate, compare `grep -n '::init(' crates/<crate>/src/<crate>.rs` with `main.rs`.

   Check for removed crates that came back:

   ```sh
   cargo tree -p zed -e normal --prefix none | awk '{print $1}' | sort -u \
     | grep -xE 'agent.*|acp_.*|language_models?|copilot.*|edit_prediction(_ui)?|call|channel|livekit_client|audio|debugger_ui|repl|onboarding|prompt_store|web_search.*'
   ```

   This must print nothing. New upstream crates in these areas need the same treatment.

5. Regenerate the keymaps:

   ```sh
   cargo build -p zed
   ./target/debug/zed --dump-all-actions > /tmp/actions.json
   script/lightweight-strip-keymaps /tmp/actions.json
   script/lightweight-strip-keymaps /tmp/actions.json --check   # must print "total: 0"
   ```

   If upstream added a new AI/collab action namespace, add it to `REMOVED_NAMESPACES` in the
   script.

6. Verify:

   ```sh
   cargo check --tests -p zed -p workspace -p git_ui -p title_bar -p settings_ui \
     -p file_finder -p language_tools -p diagnostics -p client
   cargo test -p zed -p workspace -p git_ui -p title_bar -p settings_ui \
     -p file_finder -p language_tools -p diagnostics -p client
   ./target/debug/zed --user-data-dir /tmp/zed-light-test
   ```

   In the running app check: it starts without a panic in `logs/Zed.log`, the title bar shows
   the ☰ menu and the project name / "Open Recent Project", no Sign In button,
   Git panel commits, terminal opens, settings window shows no AI/Collaboration/Debugger
   pages.
