# Fork: OMEN MAX 16-ak0xxx (board 8D88)

This is a **small personal fork** of [yunusemreyl/omen-space](https://github.com/yunusemreyl/omen-space)
for one specific laptop: **HP OMEN MAX 16-ak0xxx, board ID 8D88**, Darfon keyboard
`0d62:54bf`, German keycaps, 4-zone light bar.

It is not a competing project. Almost everything that started here has been
merged upstream — this fork is now **one GUI commit** on top of the latest
release, plus documentation and tooling.

## What is left here (the delta)

**One file, ~32 lines: `src/omen-gui/src/keyboardrgb/keyboard.rs`**

1. **Settings key on the RGB canvas** — colour slot 98 of the 104-slot frame,
   drawn at `x: 17.0 * unit_size` so it lines up with the numpad columns.
   The daemon has mapped lamp → slot 98 for OMEN MAX boards since v2.4.x
   (`LAMP_SLOT_OVERRIDES_OMEN_MAX`); only the drawing is fork-only.
2. **`Copilot` label** where the key map says `Menu` — that is what is
   physically printed on 8D88.
3. **Top row aligned to the numpad columns** — `Del` spans 2 units and the
   `("", 0.5)` spacers are dropped, so the function row sits over the number
   row instead of drifting.

Everything else in `git diff origin/main` is docs and `tools/`.

## What was contributed upstream (no longer needed here)

| Work | Where it landed |
| --- | --- |
| HID LampArray per-key backend | #379, upstream |
| Physical lamp calibration API | #379, upstream |
| EN/DE keyboard layout selector | #378, upstream |
| Lazy construction of secondary pages (startup) | #384, v2.4.0 |
| Per-key colour presets (`Save as preset`) | #397, v2.6.0 |
| Power-profile failures reported instead of hidden | #396, v2.6.0 |
| Firmware `custom` profile read back as balanced | #400 |
| Hardware-native LampArray grid rendering | #401, v2.6.2 |
| GUI hardware-specs cache (18 s → 2 s startup) | #403, v2.6.3 |

## Kept for reference

- `FORK-8D88.md` — what this fork is and why
- `INSTALL-8D88.md` — install from scratch on a fresh Linux
- `UPDATE-8D88.md` — how to update safely
- `SYNC-UPSTREAM.md` — how to rebuild this fork on a newer upstream
- `tools/update-build-info.sh` — **run this after every manual install**, or
  the updater will report a phantom update
- `tools/calibrate-lamps.py` — interactive 120-lamp calibration (drives the
  daemon's `StartLampCalibration` / `SetLampColors` / `GetLampMap`)
- `tools/keyboard-sprite.py` — draws sprites and a scroller on the keyboard
  as a 6×20 display (`walk`, `text`, `show`)

## Current state

- Base: upstream **v2.8.1** (`dd9080c`), branch `fork/8d88-v281`
- Branch `main` tracks the latest rebuilt fork
- Tags `checkpoint-YYYY-MM-DD[-vX.Y.Z]` mark each rebuild

## Rebuilding on a newer upstream

```bash
git fetch origin                       # upstream
git switch -c fork/8d88 origin/main
git cherry-pick <settings-key-commit>  # expect a conflict in keyboard.rs
git checkout <old-fork> -- tools/ FORK-8D88.md INSTALL-8D88.md UPDATE-8D88.md \
    SYNC-UPSTREAM.md install-8d88.sh
# KeyGeom gained a 'zone' field in v2.6.1 - the extra Settings key needs it:
#   zone: get_zone_for_key("Settings"),
cargo fmt --all && cargo clippy --all-targets -- -D warnings
cargo test --release
```

Upstream reformats `keyboard.rs` with rustfmt and lays `layout_def` out one key
per line, so the top-row hunk will always conflict. Re-apply the three changes
listed at the top.

## Credit

All the real work is [@yunusemreyl](https://github.com/yunusemreyl)'s. This fork
only holds what is specific to one board.
