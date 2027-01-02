#!/usr/bin/env python3
"""Build side-by-side REF / CODE RENDER comparison sheets for drawn shells.

The score is the device-normalised MAE: the reference photo in res/<MODEL>.png
is cropped to its alpha bounding box (alpha > 16) and composited on the
uniform background #F0F0F0; the render from --render-dir is cropped to its
non-background bounding box (any channel differs from #F0F0F0 by more than 4).
The scoring canvas is SCORE_H (1200) pixels high and as wide as the reference
box's aspect ratio: the reference box fills it, while the render box is
contained (never stretched) and centred. MAE is the mean absolute RGB error
over that canvas. The render box must be at least SCORE_H pixels high, so use
a large enough --scale; the printed score and the sheet header use the same
unrounded value, and --height only resizes the displayed panels.

Run from the repository root, e.g.:
    python scripts/gen-shell-compare.py --render-dir tmp/work/render 3288
    python scripts/gen-shell-compare.py --render-dir tmp/work/render --height 2000
"""
import argparse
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


def build(model, res_dir, render_dir, out_dir, height):
    res_path = find_image(res_dir, model)
    render_path = find_image(render_dir, model)
    if res_path is None:
        raise FileNotFoundError(f"missing reference image for {model} in {res_dir}")
    if render_path is None:
        raise FileNotFoundError(f"missing render image for {model} in {render_dir}")

    mae, ref_canvas, render_canvas = compare(
        crop_reference(res_path), crop_render(render_path)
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
    draw.text((13, 9), f"BA{model}  REF (res)", font=font, fill=INK)
    draw.text(
        (width + GAP + 13, 9),
        f"CODE RENDER  |  MAE {mae:.2f}",
        font=font,
        fill=INK,
    )

    out_dir.mkdir(parents=True, exist_ok=True)
    out_path = out_dir / f"{model}.png"
    page.save(out_path)
    print(f"{model}: MAE {mae:.2f} -> {out_path} ({page.width}x{page.height})")
    return mae


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "models",
        nargs="*",
        help="model ids such as 3288 (default: every render in the render dir)",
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
        required=True,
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

    models = args.models or sorted(
        path.stem
        for path in args.render_dir.glob("*.png")
        if find_image(args.res_dir, path.stem) is not None
    )
    if not models:
        parser.error(f"no matching <MODEL>.png found in {args.render_dir} and {args.res_dir}")
    for model in models:
        try:
            build(model, args.res_dir, args.render_dir, args.out_dir, args.height)
        except (FileNotFoundError, ValueError) as error:
            parser.error(f"{model}: {error}")


if __name__ == "__main__":
    main()
