# Zenith

## Agent skills

### Issue tracker

Issues live in GitHub Issues for CPT-Dawn/Zenith, managed via the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Default vocabulary: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.

## Commands

- Build: `cargo build --release` (binary: `target/release/zenith-bar`)
- Test: `cargo test --all-targets` (headless; no compositor needed)
- Lint: `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`
- Config check: `target/release/zenith-bar check` / `zenith-bar init` (see `docs/configuration.md`)
- Run on the desktop: the user's bar is `/usr/bin/zenith-bar` started by Hyprland (Lua config) and is single-instance, so stop it first, run `target/release/zenith-bar`, then restore it with `hyprctl eval 'hl.exec_cmd("zenith-bar")'`.
- Isolated live runs (crash repros, hotplug): headless Sway (`WLR_BACKENDS=headless`) on a private `dbus-run-session` whose config has **no** service dirs, with a private short `XDG_RUNTIME_DIR` (socket paths max 108 bytes) and `GDK_DEBUG=no-portals NO_AT_BRIDGE=1`; otherwise activated portals/AT-SPI clobber the user's session sockets in `/run/user/1000`. `bench/` (`zenith-bench --smoke`) does the same in CI.
- Release: nothing to do. `security-release.yml` releases security fixes the same day and everything else weekly, and merging the release PR (`release-pr.yml` keeps it current) releases that day. A major version waits for the owner to merge that PR: never merge it for them. Never bump the version on `main` yourself: an untagged version there is released at once. `docs/releasing.md` has the undo, the dry run and the way to release by hand. AUR `zenith-bar-git` is separate: run `aur-git.yml` (`publish=true`) only when `packaging/aur-git/PKGBUILD` changes.

<!-- gantry:begin: gantry init writes this section; edit outside it -->
## Gantry

- Agent-first: agents write, review, land and maintain the code here. The owner decides what the product does and does not read the code, so what no check proves, nobody has checked. A rule that matters is a check whose failure says the fix, and prose holds only what a check can't.
- The next agent starts cold and copies the code it finds. Keep one way to do each thing: a change moves every caller, deletes the path it replaces, and corrects the docs and comments that describe it. Keep an old path only for released builds, saved data or outside users that need it, and say which.
- Tests: take the expected value from the spec, never from what the code returns, and see each new test fail without its change. Loosening, skipping or deleting a check to get to green needs a reason from the spec, in the commit.
- Gate: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
- Verify: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
- Work is done when the gate passes. The verify is the full run: once, after review, before the push.
- Hooks: Gantry's hooks watch every tool call. A command they refuse says why: do what it says, never work around it.
- Lab: this repo declares no stacks or devices, so it takes no devlab lease.
<!-- gantry:end -->
