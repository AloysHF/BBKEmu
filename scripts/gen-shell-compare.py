#!/usr/bin/env python3
"""Build side-by-side REF / CODE RENDER comparison sheets for drawn shells.

Use blank-shell 600 px renders (bbk-emu --shell-only) for acceptance MAE. Optional higher-resolution
renders and --height affect only the displayed panels. Both the printed score
and the sheet header use the same unrounded measurement.

Run from the repository root, e.g.:
    python scripts/gen-shell-compare.py --render-dir tmp/render4 3288
    python scripts/gen-shell-compare.py --render-dir out/render4 --display-dir out/render8
"""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
REF_BG = (0xEF, 0xF1, 0xF4)
PAGE_BG = (245, 246, 248)
INK = (32, 36, 43)
HEADER_H = 44
SCORE_H = 600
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


def acceptance_mae(reference, render):
    if render.height != SCORE_H:
        raise ValueError(
            f"--render-dir requires {SCORE_H}px shell-only renders, got {render.height}px. "
            "Use --display-dir for high-resolution images."
        )
    scaled = reference.resize(render.size, Image.LANCZOS)
    return float(np.abs(
        np.asarray(scaled, dtype=np.float32) - np.asarray(render, dtype=np.float32)
    ).mean())


def build(model, res_dir, render_dir, out_dir, height, display_dir=None):
    res_path = res_dir / f"{model}.png"
    render_path = render_dir / f"{model}.png"
    if not res_path.exists():
        raise FileNotFoundError(f"missing reference image: {res_path}")
    if not render_path.exists():
        raise FileNotFoundError(f"missing render image: {render_path}")

    reference = Image.open(res_path).convert("RGBA")
    bbox = reference.getchannel("A").point(lambda v: 255 if v > 16 else 0).getbbox()
    if bbox is None:
        raise ValueError(f"{res_path}: reference image is fully transparent")
    base = Image.new("RGBA", reference.size, (*REF_BG, 255))
    base.alpha_composite(reference)
    ref_crop = base.convert("RGB").crop(bbox)

    render = Image.open(render_path).convert("RGB")
    score = f"MAE {acceptance_mae(ref_crop, render):.2f} ({SCORE_H}px)"
    if display_dir is not None:
        display_path = display_dir / render_path.name
        if display_path.exists():
            render = Image.open(display_path).convert("RGB")
    width = round(render.width / render.height * height)
    ref = ref_crop.resize((width, height), Image.LANCZOS)
    render = render.resize((width, height), Image.LANCZOS)

    page = Image.new("RGB", (width * 2 + GAP, HEADER_H + height), PAGE_BG)
    page.paste(ref, (0, HEADER_H))
    page.paste(Image.new("RGB", (GAP, height), (255, 255, 255)), (width, HEADER_H))
    page.paste(render, (width + GAP, HEADER_H))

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
        f"CODE RENDER  |  {score}",
        font=font,
        fill=INK,
    )

    out_dir.mkdir(parents=True, exist_ok=True)
    out_path = out_dir / f"{model}.png"
    page.save(out_path)
    print(f"{model}: {score} -> {out_path} ({page.width}x{page.height})")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "models",
        nargs="*",
        help="model ids such as 3288 or 759 (default: every render in the render dir)",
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
        help="directory with 600px shell-only renders for MAE",
    )
    parser.add_argument(
        "--display-dir",
        type=Path,
        help="optional HD renders for display only (missing models use --render-dir)",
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

    if args.display_dir is not None and not args.display_dir.is_dir():
        parser.error(f"missing display directory: {args.display_dir}")
    models = args.models or sorted(
        path.stem
        for path in args.render_dir.glob("*.png")
        if (args.res_dir / path.name).exists()
    )
    if not models:
        parser.error(f"no matching <model>.png found in {args.render_dir} and {args.res_dir}")
    for model in models:
        try:
            build(model, args.res_dir, args.render_dir, args.out_dir, args.height, args.display_dir)
        except ValueError as error:
            parser.error(f"{model}: {error}")


if __name__ == "__main__":
    main()
