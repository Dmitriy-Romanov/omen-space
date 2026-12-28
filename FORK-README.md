# Fork: OMEN MAX 16-ak0xxx (board 8D88)

A **small personal fork** of [OMEN Space](https://github.com/omenspace/omen-space)
for one specific laptop: **HP OMEN MAX 16-ak0xxx, board ID 8D88**, Darfon keyboard
`0d62:54bf`, German keycaps, 4-zone light bar.

It is not a competing project. Everything that started here has been merged
upstream, so this fork is the upstream release plus a few GUI lines.

## What is left here (the delta)

**`src/omen-gui/src/keyboardrgb/keyboard.rs`, ~172 lines**

1. **Settings key on the RGB canvas** — colour slot 98 of the 104-slot frame,
   drawn at `x: 17.0 * unit_size` so it lines up with the numpad columns.
   The daemon has mapped lamp → slot 98 for OMEN MAX boards since v2.4.x
   (`LAMP_SLOT_OVERRIDES_OMEN_MAX`); only the drawing is fork-only.
2. **`Copilot` label** where the key map says `Menu` — that is what is
   physically printed on 8D88.
3. **Aligned top row** — the F-row drops the 0.5-unit spacers so Del ends at
   Backspace/Enter, and Omen / Calc / Settings / Power line up with the numpad.
4. **Keycap layout picker** — `Auto` follows the system layout; an explicit
   choice (EN / DE / TR-Q / IT / ES) wins, saved as `keycap_layout` in
   `~/.config/omenspace/settings.json`. A German keyboard running a `us,ru`
   layout otherwise gets US labels.

~4 more lines: a `#[cfg(test)]` removal in `keyboardrgb/helpers.rs`, one
i18n string in each of the five languages, and a 10 px indent for the
System Monitor metric rows.

## What was merged upstream

| Feature | PR |
|---|---|
| Keycap layout auto-detection | #384 |
| Per-key presets, Effect/Color rows, Custom profile | #396 #397 #400 #401 #403 |
| Average CPU frequency in the System Monitor | #484 |
| Shared `ShapingStatus` in the daemon | #499 |
| One dashboard builder for `omen-cli fetch` and its live mode | #500 |

## Updating

```bash
git fetch origin --tags
git checkout -b fork/8d88-<version> v<version>
git cherry-pick <the four GUI commits>
git checkout <previous> -- tools/
```

Then `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test --release`, and validate the signature checks below.

## Verification

Taken from the upstream PR template, with the fork's own checks:

- [ ] `cargo test --workspace` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [ ] `cargo check --workspace --locked` succeeds
- [ ] `cargo fmt --all -- --check` is clean
- [ ] On the laptop: GUI opens, keyboard canvas draws with the Settings key,
      RGB and fans work

## Tools

- `tools/calibrate-lamps.py` — find which lamp index a key reports.
- `tools/keyboard-sprite.py` — draw sprites/text on the 6×20 lamp grid.
- `tools/update-build-info.sh` — refresh `/etc/omen-space/build_info.json`
  after a manual install (`sudo`), so the updater sees the right commit.

## Notes

Working notes and the 8D88 hardware findings live outside the repo, in
`~/omen-space-rgb-notes/` (`WORKING-RULES.md`).
