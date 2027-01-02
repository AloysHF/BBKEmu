# Device Shells: Adding a Model and Drawing Its Skin

This guide explains how a new model's device shell is added and drawn: the
requirements the reference photo in `res/` must satisfy, the skin module
conventions, the text legibility rules, and the acceptance gate — a
device-normalised MAE below 17 plus a visual match with the reference photo.

## Overview

Every shell is **code-drawn**: raster primitives and pre-rasterized glyphs on
a `Canvas`, no image assets. Each model is drawn in the pixel space of its own
reference photograph, so hand-measured key layouts, silk-screen labels and
body mouldings line up with the real device without rescaling the source art.

The only photo-backed shells are the legacy T800 and T900 point-reading pens,
which embed the normalised `res/` photo as a backdrop behind a handful of
drawn control-strip keys. **A new model must never use a photo backdrop.**
A shell that merely shows the photograph is not a shell — it cannot highlight
pressed keys consistently, cannot be restyled, and defeats the point of the
comparison workflow below.

Drawing spaces differ between the sister projects: BBKEmu draws each shell in
its own reference photo's pixel space (`SOURCE`), which keeps the two photo
backdrops 1:1, while WQXEmu draws every shell on one shared 1086×1448 canvas
that backs its shared keypad and glyph-size infrastructure. The choice is
internal and invisible to acceptance: the MAE comparison normalises both
sides to their device boxes, so it never depends on the drawing space.

## The reference photo: `res/<MODEL>.png`

The photo is the ground truth every shell is measured and scored against, and
the comparison script treats it as the normalisation frame. One file per
model, named exactly like the model id (`res/3288.png`, `res/A100.png`).

### Source photo requirements

Take or pick a straight-on product photo:

- the whole device is inside the frame, nothing clipped;
- no perspective tilt and no rotation — parallel device edges must stay
  parallel in the image;
- even lighting, no harsh highlights or coloured casts;
- silk-screen labels legible: the skin's key layout, colours and printed text
  are all measured from this photo, so a blurry label is unfixable later.

### Normalisation contract

Before the photo is committed, normalise it:

- **RGBA PNG.** The device silhouette is opaque, everything else fully
  transparent.
- **Tight crop.** Every image edge touches at least one opaque pixel — no
  margins around the silhouette.
- **Binary, shadow-free alpha.** A pixel is device when alpha > 16 and
  background otherwise. Drop shadows and halos must not survive in the alpha
  channel or as dark pixels outside the silhouette.
- **Natural orientation**, upright, with the panel glass unobstructed.

Two tests enforce the contract and keep the drawn device box aligned with it
in `crates/bbkemu-ui/src/lib.rs`:

- `device_box_aspect_matches_each_reference_photo` — every normalised photo is
  tightly cropped and its aspect ratio stays within 1% of the `DEVICE` box
  declared by the skin.
- `the_rendered_shell_reaches_every_edge` — the shell drawing fills the whole
  device box with no backdrop frame.

## Declare the device box

Each skin module opens with four public constants measured on the photo:

```rust
pub(super) const SOURCE: (usize, usize) = (1073, 1311); // photo pixel space
pub(super) const DEVICE: Rect = Rect { x: 0, y: 0, width: 1073, height: 1311 };
pub(super) const GLASS: Rect = Rect { x: 123, y: 117, width: 780, height: 374 };
pub(super) const COLOUR: bool = false; // panel type
```

- `SOURCE` is the reference photo's pixel size; every coordinate in the module
  lives in that space.
- `DEVICE` is the silhouette box, the crop the comparison canvas maps. Its
  aspect ratio is locked to the photo by the test above.
- `GLASS` is the active LCD area the emulator composites the panel into. It
  must cover exactly the glass, not the bezel.

Register the module in `code_skin/mod.rs`: add `mod bbk<model>;` and one
`bbk<model> => "<MODEL>",` line in the `new_shells!` table. The model id must
also exist in the `bbkemu-core` model table and the `bbkemu-ui` `spec()`
table so `DeviceSkin::code` can find it.

## Draw the skin

### Measure, never guess

All geometry and colours come from the reference photo, not from eyeballing:

- sample colour regions (cap faces, bezel, deck, hinge barrels) and fit
  gradients or quadratic surfaces to them; flat polysilicon colours read as
  plastic on metal-painted bodies;
- build a coordinate grid over the photo to locate key centres, rows and
  printed text baselines;
- check the render against the photo region by region (crop both, diff them)
  instead of staring at the full sheet.

Keep analysis scratch work in `tmp/work/` (gitignored); commit only the skin
module and the reference photo.

### Canvas primitives

`code_skin/mod.rs` and `code_skin/kit.rs` provide the shared vocabulary:
`rounded`, `rounded_corners_vgrad`, `rounded_ring`, `ellipse`, `ellipse_vgrad`,
`ellipse_arc`, `poly`, `line`, the key-cap helpers `cap` / `round_cap`, and
text helpers `text`, `text_centered`, `text_centered_bold`,
`text_centered_bold_stretched`, `text_vertical_centered`,
`superscript_label`. Reuse them; a shape drawn by hand-rolled pixel loops is
hard to review and easy to break.

### Key regions and input

Register every clickable key with `add_key` (or `add_key_code` when the
device uses matrix codes). The key rectangle is the clickable area, so it must
cover the printed cap and must not overlap a neighbouring key's rectangle.

### Text legibility rules

These are hard requirements, checked on the comparison sheet at the default
window size:

- **Every legend must be clearly readable.** Enough contrast against its cap
  face, and large enough that the glyph does not dissolve at 600-pixel window
  height. If a legend needs a bolder stamp, use `text_centered_bold` rather
  than a bigger size that overflows the cap.
- **Text must never overlap text.** A key's main glyph, its small suffix and
  any superscript sit in their own area; neighbouring keys' legends never
  touch. Use `superscript_label` for raised exponents — it reserves the
  horizontal space instead of drawing over the base glyph.
- **Small print beside keys** (function labels above rows, side captions,
  brand marks) keeps at least a pixel of clear space from key outlines and
  other captions. If space is tight, shrink the text or move it; never let it
  collide.
- **Text stays inside its key.** A legend wider than its cap spills onto the
  deck and both breaks the look and makes the printed positions ambiguous.

## Acceptance: MAE below 17 and a visual match

A shell is accepted when **both** hold:

1. **MAE < 17** on the device-normalised comparison canvas, and
2. **Visual parity** — at a glance the render matches the reference photo:
   silhouette, hinge, panel glass position and size, key grid, brand marks
   and every silk-screen label.

### Measure the MAE

Pass the built emulator to the comparison script (Pillow and NumPy required);
it auto-detects the smallest `--scale` giving a device box of about 1200
pixels for each model, renders blank-shell PNGs into `tmp/work/render`, writes
the sheets into `tmp/work/shell-compare`, and prints every MAE:

```sh
cargo build --workspace --release
python scripts/gen-shell-compare.py --emulator target/release/bbk-emu.exe 3288
```

Omit the model id to score every `res/*.png` at once (with a summary line);
`--render-dir` and `--out-dir` default to `tmp/work/render` and
`tmp/work/shell-compare`. You can also render manually at a chosen `--scale`
and omit `--emulator` to score existing PNGs:

```sh
bbk-emu -m 3288 --scale 8 --shell-only --screenshot tmp/work/render/3288.png
python scripts/gen-shell-compare.py 3288
```

The score is the mean absolute RGB error over a 1200-pixel-high canvas whose
width follows the reference box's aspect ratio: the reference is cropped to
its alpha bounding box and fills the canvas; the render is cropped to its
non-background bounding box and contained, never stretched. The sheet header
and terminal print the same value.

### If the MAE is 17 or above

Do not nudge pixels at random — measure where the error lives:

- split the canvas into a coarse grid and rank the blocks by error;
- crop the worst blocks from photo and render side by side and compare;
- typical causes: wrong hue on large surfaces, a hinge band drawn too bright,
  key rows off by a few pixels, missing printed marks, or a mispositioned
  glass.

Fix the measured cause, re-render, re-score. Iterate until the score drops
below 17; every iteration is cheap (one `--shell-only` capture plus one
script run).

### Before opening the PR

Run the CI commands exactly as `.github/workflows/ci.yml` does:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --release
cargo test --workspace
```

Note clippy runs **without** `--all-features`: the libretro Switch feature
gates fail to compile on the host target. Relevant tests include
`every_model_renders_a_distinct_shell` (no two shells share a drawing),
`default_device_size_matches_each_device_aspect`,
`device_box_aspect_matches_each_reference_photo` and the key hit-region
reachability tests.

## Checklist for a new model

1. Obtain a straight-on product photo; normalise it (tight crop, binary
   shadow-free alpha) and commit it as `res/<MODEL>.png`.
2. Add the model id to the core model table and the ui `spec()` table.
3. Create `crates/bbkemu-ui/src/code_skin/bbk<model>.rs` with `SOURCE`,
   `DEVICE`, `GLASS`, `COLOUR` and `draw()`.
4. Register it in `new_shells!`.
5. Draw from measurements; register every clickable key.
6. Run the comparison script with `--emulator`, iterate until MAE < 17 and
   the sheet reads as a visual match.
7. Verify every legend and caption is readable and non-overlapping.
8. Run the four CI commands; commit the skin and the reference photo.
