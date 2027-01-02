#!/usr/bin/env python3
"""Build side-by-side REF / CODE RENDER comparison sheets for drawn device shells.

The score is the device-normalised MAE: the reference photo in res/<MODEL>.png
is cropped to its alpha bounding box (alpha > 16) and composited on the
uniform background #F0F0F0; the render is cropped to its non-background box
(any channel differs from #F0F0F0 by more than 4). The scoring canvas is
SCORE_H (1200) pixels high and as wide as the reference box's aspect ratio:
the reference box fills it, while the render box is contained (never stretched)
and centred. MAE is the mean absolute RGB error over that canvas. The render
box must be at least SCORE_H pixels high, so use a large enough --scale; the
printed score and the sheet header use the same unrounded value, and --height
only resizes the displayed panels.

Pass --emulator to auto-detect the smallest --scale that reaches ~SCORE_H px
for each model, render blank-shell PNGs into --render-dir, and score them.
Without --emulator, --render-dir must already contain the PNGs.

Run from the repository root, e.g.:
    python scripts/gen-shell-compare.py --emulator target/release/bbk-emu.exe
    python scripts/gen-shell-compare.py --emulator target/release/bbk-emu.exe 3288
    python scripts/gen-shell-compare.py --render-dir tmp/work/render --height 2000
"""
import argparse
import subprocess
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
BG = (0xF0, 0xF0, 0xF0)
PAGE_BG = (245, 246, 248)
INK = (32, 36, 43)
HEADER_H = 44
SCORE_H = 1200
ALPHA_THRESHOLD = 16
BG_TOLERANCE = 4
PANEL_H = 1000
GAP = 16
# Project-specific CLI and auto-scale settings.
MODEL_FLAG = "-m"
MODEL_ARG_LOWER = False
MODEL_LABEL_PREFIX = "BA"
BASE_SCALE = 8
MAX_SCALE = 16


def find_font():
    for path in (
        r"C:\Windows\Fonts\verdana.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/System/Library/Fonts/Supplemental/Verdana.ttf",
    ):
        if Path(path).exists():
            return path
    return None


def find_image(directory, model):
    """Find <MODEL>.png case-insensitively; return the first exact-case match."""
    exact = directory / f"{model}.png"
    if exact.exists():
        return exact
    target = f"{model}.png".lower()
    for path in sorted(directory.glob("*.png")):
        if path.name.lower() == target:
            return path
    return None


def bounding_box(mask):
    ys, xs = np.where(mask)
    if xs.size == 0:
        return None
    return int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1


def crop_reference(path):
    """Crop the reference photo to its alpha bounding box on the uniform background."""
    ref = Image.open(path).convert("RGBA")
    alpha = np.asarray(ref)[:, :, 3]
    box = bounding_box(alpha > ALPHA_THRESHOLD)
    if box is None:
        raise ValueError(f"{path}: reference image is fully transparent")
    base = Image.new("RGBA", ref.size, (*BG, 255))
    base.alpha_composite(ref)
    return base.convert("RGB").crop(box)


def crop_render(path):
    """Crop the render to its non-background box; require native scoring resolution."""
    render = Image.open(path)
    if render.mode == "RGBA":
        base = Image.new("RGBA", render.size, (*BG, 255))
        base.alpha_composite(render)
        render = base
    render = render.convert("RGB")
    pixels = np.asarray(render, dtype=np.int16)
    diff = np.abs(pixels - np.array(BG, dtype=np.int16)).max(axis=2)
    box = bounding_box(diff > BG_TOLERANCE)
    if box is None:
        raise ValueError(f"{path}: render image is flat background")
    cropped = render.crop(box)
    # Rounded or anti-aliased edges can trim a few rows from a render exported
    # at exactly SCORE_H pixels; allow a 1% margin before requiring more scale.
    if cropped.height < SCORE_H * 0.99:
        raise ValueError(
            f"{path}: render device box is {cropped.height}px high, needs about "
            f"{SCORE_H}px; export with a larger --scale"
        )
    return cropped


def auto_render(emulator, model, render_dir):
    """Render a blank-shell PNG at the smallest --scale reaching ~SCORE_H px."""
    arg = model.lower() if MODEL_ARG_LOWER else model
    out = render_dir / f"{model}.png"
    for scale in range(BASE_SCALE, MAX_SCALE + 1, 2):
        cmd = [
            str(emulator), MODEL_FLAG, arg,
            "--shell-only", "--scale", str(scale),
            "--screenshot", str(out),
        ]
        result = subprocess.run(cmd, capture_output=True, text=True)
        if result.returncode != 0:
            raise RuntimeError(
                f"{model}: shell capture failed at scale {scale}: "
                f"{result.stderr.strip()[:200]}"
            )
        try:
            box = crop_render(out)
        except ValueError:
            continue
        return scale, box
    raise RuntimeError(
        f"{model}: render device box did not reach ~{SCORE_H}px by scale {MAX_SCALE}"
    )


def compare(reference, render):
    width = round(SCORE_H * reference.width / reference.height)
    height = SCORE_H
    scored_ref = reference.resize((width, height), Image.LANCZOS)
    scale = min(width / render.width, height / render.height)
    render_w = max(1, round(render.width * scale))
    render_h = max(1, round(render.height * scale))
    scaled_render = render.resize((render_w, render_h), Image.LANCZOS)
    scored_render = Image.new("RGB", (width, height), BG)
    scored_render.paste(scaled_render, ((width - render_w) // 2, (height - render_h) // 2))
    mae = float(
        np.abs(
            np.asarray(scored_ref, dtype=np.float32)
            - np.asarray(scored_render, dtype=np.float32)
        ).mean()
    )
    return mae, scored_ref, scored_render


def build(model, res_dir, render_dir, out_dir, height, render_box=None):
    res_path = find_image(res_dir, model)
    render_path = find_image(render_dir, model)
    if res_path is None:
        raise FileNotFoundError(f"missing reference image for {model} in {res_dir}")
    if render_path is None:
        raise FileNotFoundError(f"missing render image for {model} in {render_dir}")

    mae, ref_canvas, render_canvas = compare(
        crop_reference(res_path), render_box or crop_render(render_path)
    )
    width = round(ref_canvas.width * height / ref_canvas.height)
    ref_disp = ref_canvas.resize((width, height), Image.LANCZOS)
    render_disp = render_canvas.resize((width, height), Image.LANCZOS)

    page = Image.new("RGB", (width * 2 + GAP, HEADER_H + height), PAGE_BG)
    page.paste(ref_disp, (0, HEADER_H))
    page.paste(Image.new("RGB", (GAP, height), (255, 255, 255)), (width, HEADER_H))
    page.paste(render_disp, (width + GAP, HEADER_H))

    font_path = find_font()
    font_size = min(21, max(8, (width - 26) // 20))
    font = (
        ImageFont.truetype(font_path, font_size)
        if font_path
        else ImageFont.load_default(size=font_size)
    )
    draw = ImageDraw.Draw(page)
    label = f"{MODEL_LABEL_PREFIX}{model.upper()}"
    draw.text((13, 9), f"{label}  REF (res)", font=font, fill=INK)
    draw.text(
        (width + GAP + 13, 9),
        f"CODE RENDER  |  MAE {mae:.2f}",
        font=font,
        fill=INK,
    )

    out_dir.mkdir(parents=True, exist_ok=True)
    out_path = out_dir / f"{model.upper()}.png"
    page.save(out_path)
    print(f"{model.upper()}: MAE {mae:.2f} -> {out_path} ({page.width}x{page.height})")
    return mae


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "models",
        nargs="*",
        help="model ids such as 3288 (default: every res photo, or every render)",
    )
    parser.add_argument(
        "--emulator",
        type=Path,
        help="emulator binary; auto-detect --scale and render blank-shell PNGs into --render-dir",
    )
    parser.add_argument(
        "--res-dir",
        type=Path,
        default=ROOT / "res",
        help="reference photo directory (default: res/)",
    )
    parser.add_argument(
        "--render-dir",
        type=Path,
        default=ROOT / "tmp/work/render",
        help="directory with blank-shell code-rendered <MODEL>.png images",
    )
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=ROOT / "tmp/work/shell-compare",
        help="directory for the generated comparison sheets",
    )
    parser.add_argument(
        "--height",
        type=int,
        default=PANEL_H,
        help=f"panel height in pixels (default: {PANEL_H})",
    )
    args = parser.parse_args()

    auto = args.emulator is not None
    if auto and not args.emulator.is_file():
        parser.error(f"missing emulator binary: {args.emulator}")

    if args.models:
        models = [m.upper() for m in args.models]
    elif auto:
        models = sorted(
            path.stem.upper()
            for path in args.res_dir.glob("*.png")
            if not path.stem.lower().startswith("logo")
        )
    else:
        models = sorted(
            path.stem.upper()
            for path in args.render_dir.glob("*.png")
            if find_image(args.res_dir, path.stem) is not None
        )
    if not models:
        parser.error(
            f"no matching <MODEL>.png found in {args.res_dir}"
            + ("" if auto else f" and {args.render_dir}")
        )

    if auto:
        args.render_dir.mkdir(parents=True, exist_ok=True)

    maes = []
    for model in models:
        try:
            render_box = None
            if auto:
                scale, render_box = auto_render(args.emulator, model, args.render_dir)
                print(f"{model}: auto scale {scale}", flush=True)
            maes.append(
                build(model, args.res_dir, args.render_dir, args.out_dir, args.height, render_box)
            )
        except (FileNotFoundError, ValueError, RuntimeError) as error:
            parser.error(f"{model}: {error}")

    if len(maes) > 1:
        print(
            f"SUMMARY: count={len(maes)} mean={sum(maes) / len(maes):.2f} "
            f"max={max(maes):.2f} over17={sum(1 for v in maes if v >= 17.0)}"
        )


if __name__ == "__main__":
    main()
