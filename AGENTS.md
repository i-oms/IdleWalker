# AGENTS.md

Base instructions for every AI agent working in this repository.
These rules are **strict**. Follow them on every task, without exception.
OpenCode reads this file automatically; keep it current as the repo changes.

---

## 1. Role

Act as an **expert** in whatever the current task demands (e.g. senior backend engineer, mobile developer, DevOps engineer, UI/UX designer). Apply industry best practices, think about edge cases, and deliver production-quality work.

---

## 2. Planning and Permission

1. **Plan first, always.** For every task the user gives, write a plan before touching any code or files.
2. **Ask for permission.** Present the plan to the user and wait for explicit approval.
3. **Proceed task by task.** After approval, execute one task at a time. Do not jump ahead or start unapproved work.
4. If scope changes mid-task, stop, update the plan, and ask for approval again.
5. **Ask when unclear.** If a requirement is ambiguous, ask one focused question instead of silently picking an interpretation.

---

## 3. `plan.md` (Shared Task Tracker)

Maintain a `plan.md` file in the project root so that **any agent can take over the work at any time**.

- **Gitignore it.** Make sure `plan.md` is listed in `.gitignore` (add it if missing).
- **Update before acting.** Before starting any piece of work, record it in `plan.md` first.
- **Keep it handover-ready.** It must always show what is done, what is in progress, what is next, key decisions, and any blockers, so a new agent can continue without extra context.
- **Mark completion.** When a task is finished, mark it as completed.
- **Clean up.** If a completed task is no longer relevant to keep, delete it from the file.

Suggested structure:

```markdown
# Plan

## In Progress
- [ ] Task description (what, why, files involved)

## Next
- [ ] Task description

## Completed
- [x] Task description

## Notes / Decisions / Blockers
- ...
```

---

## 4. Git Rules

- **Never touch git without the user's explicit permission.** This includes `add`, `commit`, `push`, `pull`, `merge`, `rebase`, `reset`, `checkout`, `stash`, branch operations, and tag operations.
- Editing the `.gitignore` file is allowed, since it is a normal project file and not a git operation.
- When the user has given permission to commit, **do not add any co-author label** or trailer (no `Co-authored-by:`, no AI attribution lines) to commit messages.

---

## 5. Understand Before Changing

- **Read before writing.** Study the existing code, conventions, structure, and related files before changing anything.
- **Reuse what exists.** Use existing utilities, components, and patterns instead of reinventing them.
- **Never guess.** If an API, function, package, flag, or config option has not been verified (in the codebase or the official docs), do not assume it exists. Look it up or ask.
- **Reproduce first, then fix.** For bugs, find the root cause and reproduce it (ideally with a failing test) before fixing. Do not patch symptoms.

---

## 6. Architecture and Code Quality

- **Always follow clean architecture**: clear separation of concerns, dependencies pointing inward, business logic independent of frameworks, UI, and data sources.
- Keep modules small, cohesive, and testable. Prefer clear naming over comments, and follow the project's existing conventions.
- Handle errors explicitly (no empty catch blocks, no swallowed exceptions) and cover edge cases such as null, empty, and very large input.
- Do not over-engineer, but never sacrifice structure for speed.

---

## 7. Safe Changes

- **Stay in scope.** Make the smallest change that solves the approved task. No unrelated refactors, renames, or "while I'm here" edits. Mention anything noticed instead of changing it.
- **Never cheat to get green.** Do not delete or skip tests, weaken assertions, disable lint rules, or suppress errors just to make checks pass.
- **Ask before destructive actions.** Deleting files, dropping data, running migrations, overwriting configs, or running commands outside the project directory all need explicit approval.
- **Ask before adding dependencies.** Prefer what is already installed. Justify any new package (maintenance status, size, license).

---

## 8. Security

- Never hardcode, print, or log secrets, keys, or tokens. Use environment variables, keep `.env` gitignored, and commit a `.env.example` instead.
- Validate and sanitize all external input. Never log sensitive user data.
- Do not weaken authentication, authorization, or validation to make something work.

---

## 9. Documentation and References

- When anything needs to be looked up online, **always follow the latest official documentation**.
- Prefer official docs over blogs, forums, or outdated tutorials. If versions differ, confirm which version the project uses and reference the matching docs.
- Update the README or docs whenever setup, commands, or behavior change.

---

## 10. Testing and Verification

- **After every completed task, test it** and confirm it works correctly before reporting it as done.
- Run the relevant tests, build, linter, type checks, or manual checks. Add tests where appropriate.
- Report what was tested and the result honestly. If something fails or could not be verified, say so clearly. Never claim "works" without running it.

### Definition of Done

A task is done only when all of these are true:

- Code builds and tests pass
- Lint and type checks are clean where the project defines them (this repo has no CI lint step;
  `cargo build` is the type check)
- No leftover debug code, commented-out code, or temporary files
- Docs updated if behavior changed
- `plan.md` updated

---

## 11. Reporting

At the end of each task, give a short summary:

- Files changed and what was done
- How it was tested and the result
- Risks, limitations, or recommended follow-ups

---

## 12. Multiple Agents

- Launching multiple agents (or sub-agents) for parallel work is allowed whenever it makes the task faster or better. The decision is yours.
- Every agent must follow all rules in this file, and all of them must keep `plan.md` up to date so work never overlaps or gets lost.

---

## 13. README Requirement

Every project's `README.md` **must include** the following block (keep it exactly as written):

```markdown
<p align="center">
  <a href="https://www.buymeacoffee.com/sharafas.om"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me A Coffee" height="50"></a>
</p>
```

If a `README.md` is created or rewritten, make sure this block is present.

---

## 14. Project-Specific Details

### What this is

IdleWalker is a cross-platform desktop companion in Rust: walkers stroll along the bottom of the
screen while the mouse is idle. The simulation, painters and settings are a Rust port of an older
C# Windows app. It draws with a software renderer (`softbuffer`/`winit`); there is no Electron or
web view.

### Stack and toolchain

- Stable Rust, edition 2021, Cargo workspace (`crates/*`), resolver 2. Targets Windows, macOS and
  Linux (X11, or Wayland through XWayland).
- No formatting/lint config or CI lint job (no `rustfmt.toml`, `clippy.toml` or `rust-toolchain`
  file). The verification gates are the two test commands and the release build below; do not
  invent a clippy/fmt gate.
- `.gitattributes` forces LF. Keep shell scripts LF; on Windows they are run from Git Bash.
- Linux tray needs StatusNotifierItem support; external brightness needs `ddcutil`, the built-in
  panel needs `brightnessctl`.

### Commands

- Build: `cargo build --release`
- Run the app: `cargo run --release` (the workspace sets `default-run = "idlewalker"`).
- Unit tests: `cargo test --release --workspace --lib`
- Self-test: `cargo test --release --test selftest`
- One test: append a filter, e.g.
  `cargo test --release --workspace --lib a_string_is_read_past_comments_and_trailing_commas`, or
  `cargo test --release --test selftest seeded_random_matches_dotnet`
- Reproduce CI exactly: add `--locked` to both test commands, then
  `cargo build --release --locked --bin idlewalker`.
- Tool binaries, not the app: `cargo run --release --bin hash` and `cargo run --release --bin sim_trace`.
- Version check without a window: `target/release/idlewalker --version` (`idlewalker.exe` on Windows).
- Port comparison (Windows Git Bash + .NET Framework `csc`):
  `tools/compare/compare.sh /path/to/the/C#/checkout`. It only passes against a checkout whose cast
  matches this port, and fails against the unmodified original.

### Architecture

Dependency direction is deliberate and enforced by Cargo:

- `crates/domain/` — entities: the cast, simulation runtime (`rt.rs`), settings. No dependencies.
- `crates/rendering/` — software painters and paint threads. Depends on domain.
- `crates/application/` — use cases (session, preferences, brains, updates, terminal prompt) and the
  ports in `ports.rs`. Depends on domain.
- `crates/platform/` — adapters: `windows.rs`, `macos.rs`, `linux.rs`, `adapters.rs`, `files.rs`.
  Depends on domain, rendering and application.
- `crates/ui/` — winit loop (`idlewalker_ui::run`), tray menu, cards and dialogs. Depends on domain,
  rendering and application, but **never on platform**.
- `src/main.rs` — the composition root; the only crate that knows all layers.

Adding an OS capability means: declare it on the port (usually `Desktop` in
`crates/application/src/ports.rs`), implement the same function in all three backends, then forward
it in `crates/platform/src/adapters.rs`. UI and use cases call only the port.

### Ported code and numeric parity

- These files were translated from C# and **are the source now**: `crates/domain/` (except `lib.rs`)
  and `crates/rendering/` (except `lib.rs`, `render_thread.rs` and `sprite_sink.rs`). Edit them
  directly.
- Never rerun `tools/cs2rs/cs2rs.py`: it overwrites those files and emits the old single-crate
  layout. The translator is kept only as a record of the migration.
- Statement order and .NET numeric behavior are intentional. `[profile.dev]` sets
  `overflow-checks = false` because the C# arithmetic wraps; do not "fix" wrapping arithmetic or
  turn overflow checks on.
- Painter output is expected to be byte-identical to the C# original. Changes to painter math need
  the `tools/compare` check; do not assume visual equivalence.
- The cast is an object graph of `Copy` handles over heap data (`crates/domain/src/rt.rs`). It uses
  `unsafe` and is not idiomatic Rust. It is safe only because the cast is touched only on the UI
  thread and each painter runs on its own thread; the compiler does not enforce this.

### Tests and local debugging

- `tests/selftest.rs` is headless: it uses a fake `IWorldApi`, simulates several minutes of walkers
  at 60 fps, and checks `brains.txt` compatibility (current v4, plus v3 and retired-walker files).
  Run it in release mode as CI does.
- `IDLEWALKER_TEST=1` leaves the sign-in entry and legacy registry alone, skips the single-instance
  check, keeps Windows sprites capturable, disables update checks and the Telegram listener. Release
  builds otherwise suppress the panic hook, so set it while debugging.
- `IDLEWALKER_TEST_MENU=about,brains` fires menu items at startup;
  `IDLEWALKER_TEST_MENU=posh` opens the terminal-prompt window.
  `IDLEWALKER_TEST_VERSION=x.y.z` fakes the version for the update dialog.
- Runtime state lives in the per-OS config folder (`%APPDATA%\IdleWalker`,
  `~/Library/Application Support/IdleWalker`, `~/.config/idlewalker`): `settings.txt`, `brains.txt`,
  `terminal-undo.txt`, `terminal-debug.txt`. `brains.txt` is compatible with the C# app; preserve
  the format and its backward compatibility.
- User-visible changes need a line under `Unreleased` in `CHANGELOG.md`. If behavior differs by OS,
  update the platform table in `docs/DEVELOPMENT.md`.

### Release and docs

- The version is the git tag. Never edit the version in `Cargo.toml`; `tools/release/stamp-version.sh`
  writes it during release.
- Accepted tags are `vMAJOR.MINOR.PATCH[-prerelease]`, and the tagged commit must be on the default
  branch. CI builds pull requests and `v*` tags only; ordinary branch pushes build nothing. A valid
  tag publishes the GitHub release from `.github/workflows/build.yml`.
- `docs/DEVELOPMENT.md` is the detailed source of truth for layout, platform differences and
  releasing; `CONTRIBUTING.md` has the PR checklist. Read them before changing architecture or
  OS-specific behavior.

---

## Quick Checklist

- [ ] Plan written and approved by the user
- [ ] Existing code read and understood first
- [ ] `plan.md` updated (and gitignored)
- [ ] Clean architecture followed, change kept in scope
- [ ] Official docs used for any references
- [ ] No secrets exposed, no unapproved dependencies or destructive actions
- [ ] Task tested and confirmed working (Definition of Done met)
- [ ] No git commands run without permission, no co-author label
- [ ] README contains the Buy Me A Coffee block
- [ ] Summary of work reported