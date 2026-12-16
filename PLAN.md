# Plan

## In Progress
- [ ] (none)

## Next
- [ ] (none)

## Completed
- [x] Added agent instructions (`AGENTS.md`) and Buy Me A Coffee link to README (commit 01311d9)
- [x] Fixed Dependabot alert #1 (GHSA-wrw7-89jp-8q8g / RUSTSEC-2024-0429, glib unsound VariantStrIter): bumped `tray-icon` 0.21 -> 0.28 in `crates/ui/Cargo.toml`, refreshed `Cargo.lock` (glib now 0.22.11, single copy). Verified: `cargo test --release --workspace --lib` (28 passed), `cargo test --release --test selftest` (5 passed), `cargo build --release --locked --bin idlewalker` (ok).

## Notes / Decisions / Blockers
- Alert: `glib 0.18.5` (medium) unsound `VariantStrIter`; fixed in `glib >= 0.20.0`.
- Root cause: tray-icon 0.21.3 -> libappindicator 0.9.0 / gtk 0.18.2 -> glib 0.18.5. Bumping glib alone blocked by gtk0.18 constraint.
- Fix: upgraded tray-icon to 0.28 (pulls libappindicator 0.10 / gtk 0.19 / glib 0.22.11). No tray.rs code changes needed.
- Also added `plan.md` to `.gitignore` (was missing).
