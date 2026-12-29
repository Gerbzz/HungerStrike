"""Live real-binary E2E visual capture & pixel-integrity gate for HungerStrike.

Launches the real compiled HungerStrike desktop binary against isolated temporary
SQLite profiles across Dark Studio & Light daylight themes at both 1440x900 and
minimum 1000x700 resolutions, writes fresh captures into `docs/screenshots/` and
refreshes `docs/assets/`, and asserts PNG integrity, exact dimensions, theme
luminance separation, and non-blank Light-mode text legibility.
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import zlib
from pathlib import Path


def read_png_rgba(path: Path) -> tuple[int, int, bytearray]:
    data = path.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", f"invalid PNG header: {path}"
    at = 8
    width = height = 0
    color_type = bit_depth = 0
    idat = bytearray()
    while at < len(data):
        length = struct.unpack_from(">I", data, at)[0]
        kind = data[at + 4 : at + 8]
        body = data[at + 8 : at + 8 + length]
        if kind == b"IHDR":
            width, height, bit_depth, color_type, comp, filt, interlace = struct.unpack_from(
                ">IIBBBBB", body
            )
            assert bit_depth == 8 and comp == 0 and filt == 0 and interlace == 0, (
                f"unsupported PNG format in {path}: depth={bit_depth}, color={color_type}"
            )
        elif kind == b"IDAT":
            idat.extend(body)
        at += length + 12

    channels = {2: 3, 6: 4}.get(color_type)
    assert channels is not None, f"expected RGB/RGBA PNG in {path}, got color_type={color_type}"
    raw = zlib.decompress(bytes(idat))
    stride = width * channels
    assert len(raw) == (stride + 1) * height, f"PNG byte count mismatch in {path}"

    rgba = bytearray(width * height * 4)
    prev = bytearray(stride)
    for y in range(height):
        mode = raw[y * (stride + 1)]
        row = bytearray(raw[y * (stride + 1) + 1 : (y + 1) * (stride + 1)])
        for i in range(stride):
            left = row[i - channels] if i >= channels else 0
            up = prev[i]
            ul = prev[i - channels] if i >= channels else 0
            if mode == 1:
                row[i] = (row[i] + left) & 255
            elif mode == 2:
                row[i] = (row[i] + up) & 255
            elif mode == 3:
                row[i] = (row[i] + ((left + up) // 2)) & 255
            elif mode == 4:
                p = left + up - ul
                da, db, dc = abs(p - left), abs(p - up), abs(p - ul)
                pred = left if (da <= db and da <= dc) else (up if db <= dc else ul)
                row[i] = (row[i] + pred) & 255
        prev = row
        dst_row = y * width * 4
        if channels == 4:
            rgba[dst_row : dst_row + width * 4] = row
        else:
            for x in range(width):
                s = x * 3
                d = dst_row + x * 4
                rgba[d] = row[s]
                rgba[d + 1] = row[s + 1]
                rgba[d + 2] = row[s + 2]
                rgba[d + 3] = 255
    return width, height, rgba


def mean_luma(rgba: bytearray, width: int, height: int, box: tuple[int, int, int, int] | None = None) -> float:
    x0, y0, x1, y1 = box if box else (0, 0, width, height)
    total = 0.0
    count = 0
    for y in range(y0, y1, 2):
        row = y * width * 4
        for x in range(x0, x1, 2):
            idx = row + x * 4
            r, g, b = rgba[idx], rgba[idx + 1], rgba[idx + 2]
            total += 0.2126 * r + 0.7152 * g + 0.0722 * b
            count += 1
    return total / max(1, count)


def dark_ink_pixel_ratio(rgba: bytearray, width: int, box: tuple[int, int, int, int]) -> float:
    """Measure fraction of crisp dark ink pixels (luma < 90) inside a Light-mode region."""
    x0, y0, x1, y1 = box
    dark = 0
    total = 0
    for y in range(y0, y1):
        row = y * width * 4
        for x in range(x0, x1):
            idx = row + x * 4
            luma = 0.2126 * rgba[idx] + 0.7152 * rgba[idx + 1] + 0.0722 * rgba[idx + 2]
            if luma < 90.0:
                dark += 1
            total += 1
    return dark / max(1, total)


def capture_one(
    exe: Path,
    assets_dir: Path,
    out_path: Path,
    demo: str,
    theme: str,
    size: str,
    delay: str = "2.5",
    timeout_s: int = 90,
) -> dict:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    if out_path.exists():
        out_path.unlink()

    expected_w, expected_h = [int(v) for v in size.split("x")]
    with tempfile.TemporaryDirectory(prefix="hs-e2e-profile-") as tmp:
        env = os.environ.copy()
        env["HUNGERSTRIKE_DATA_DIR"] = tmp
        env["HUNGERSTRIKE_ASSETS_DIR"] = str(assets_dir)
        env["HUNGERSTRIKE_CAPTURE_DEMO"] = demo
        env["HUNGERSTRIKE_CAPTURE_THEME"] = theme
        env["HUNGERSTRIKE_CAPTURE_SIZE"] = size
        env["HUNGERSTRIKE_CAPTURE_PATH"] = str(out_path)
        env["HUNGERSTRIKE_CAPTURE_DELAY"] = delay
        env["HUNGERSTRIKE_CAPTURE_EXIT"] = "1"

        t0 = time.monotonic()
        proc = subprocess.run(
            [str(exe)],
            env=env,
            capture_output=True,
            text=True,
            timeout=timeout_s,
            check=False,
        )
        elapsed = round(time.monotonic() - t0, 2)
        if proc.returncode != 0:
            raise RuntimeError(
                f"Capture failed for {demo}/{theme}/{size} (rc={proc.returncode}):\n"
                f"STDOUT: {proc.stdout[-800:]}\nSTDERR: {proc.stderr[-800:]}"
            )
        if not out_path.is_file() or out_path.stat().st_size < 4096:
            raise RuntimeError(f"Capture missing or tiny: {out_path}")

    width, height, rgba = read_png_rgba(out_path)
    if (width, height) != (expected_w, expected_h):
        raise AssertionError(
            f"{out_path.name}: expected {expected_w}x{expected_h}, got {width}x{height}"
        )
    luma = round(mean_luma(rgba, width, height), 1)
    if theme == "dark" and luma > 170.0:
        raise AssertionError(f"{out_path.name}: dark capture unexpectedly bright (luma={luma})")
    if theme == "light" and luma < 140.0:
        raise AssertionError(f"{out_path.name}: light capture unexpectedly dark (luma={luma})")

    # Regression check for Light-mode ink legibility across Kitchen, Spending, and Data:
    inspector_ink = None
    if theme == "light" and demo == "selected":
        box = (width - 290, 64, width - 20, height - 60)
        inspector_ink = round(dark_ink_pixel_ratio(rgba, width, box), 4)
        if inspector_ink < 0.015:
            raise AssertionError(
                f"{out_path.name}: Light-mode inspector has too few dark ink pixels ({inspector_ink})"
            )
    elif theme == "light" and demo in ("spending", "data"):
        box = (40, 72, width - 40, height - 40)
        inspector_ink = round(dark_ink_pixel_ratio(rgba, width, box), 4)
        if inspector_ink < 0.010:
            raise AssertionError(
                f"{out_path.name}: Light-mode {demo} view has too few dark ink pixels ({inspector_ink})"
            )

    return {
        "file": str(out_path),
        "demo": demo,
        "theme": theme,
        "size": f"{width}x{height}",
        "elapsed_s": elapsed,
        "mean_luma": luma,
        "inspector_dark_ink_ratio": inspector_ink,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="HungerStrike live visual capture & regression gate")
    parser.add_argument("--exe", required=True, help="Path to compiled hungerstrike-rust-desktop.exe")
    parser.add_argument("--repo", default=".", help="Path to HungerStrike repo root")
    parser.add_argument(
        "--sync-docs-assets",
        action="store_true",
        help="Also refresh docs/assets/hungerstrike-*.png from fresh captures",
    )
    args = parser.parse_args()

    repo = Path(args.repo).resolve()
    exe = Path(args.exe).resolve()
    assets_dir = repo / "assets"
    shots_dir = repo / "docs" / "screenshots"
    docs_assets = repo / "docs" / "assets"

    if not exe.is_file():
        print(f"ERROR: executable not found: {exe}", file=sys.stderr)
        return 2

    plan = [
        ("kitchen-dark-1440x900.png", "selected", "dark", "1440x900", "2.5"),
        ("kitchen-light-1440x900.png", "selected", "light", "1440x900", "2.5"),
        ("kitchen-compact-1000x700.png", "selected", "dark", "1000x700", "2.5"),
        ("receipt-photo-dark-1440x900.png", "receipt-photo", "dark", "1440x900", "3.0"),
        ("meals-dark-1440x900.png", "plan-added", "dark", "1440x900", "2.0"),
        ("spending-dark-1440x900.png", "spending", "dark", "1440x900", "2.0"),
        ("spending-light-1440x900.png", "spending", "light", "1440x900", "2.0"),
        ("data-dark-1440x900.png", "data", "dark", "1440x900", "2.0"),
        ("data-light-1440x900.png", "data", "light", "1440x900", "2.0"),
        ("about-dark-1440x900.png", "about", "dark", "1440x900", "2.0"),
        ("shortcuts-dark-1440x900.png", "shortcuts", "dark", "1440x900", "2.0"),
        ("recovery-dark-1440x900.png", "recovery", "dark", "1440x900", "2.0"),
        ("empty-first-run-dark-1440x900.png", "empty", "dark", "1440x900", "2.0"),
    ]

    results = []
    for filename, demo, theme, size, delay in plan:
        res = capture_one(exe, assets_dir, shots_dir / filename, demo, theme, size, delay=delay)
        results.append(res)
        print(
            f"OK  {filename:<36} {res['size']}  luma={res['mean_luma']:<5}  {res['elapsed_s']}s",
            flush=True,
        )

    if args.sync_docs_assets:
        mapping = {
            "kitchen-dark-1440x900.png": "hungerstrike-kitchen-dark.png",
            "kitchen-light-1440x900.png": "hungerstrike-kitchen-light.png",
            "receipt-photo-dark-1440x900.png": "hungerstrike-receipt-ocr.png",
            "meals-dark-1440x900.png": "hungerstrike-meals-planner.png",
            "spending-dark-1440x900.png": "hungerstrike-spending-dark.png",
            "about-dark-1440x900.png": "hungerstrike-about.png",
            "recovery-dark-1440x900.png": "hungerstrike-recovery.png",
        }
        docs_assets.mkdir(parents=True, exist_ok=True)
        for src_name, dst_name in mapping.items():
            shutil.copy2(shots_dir / src_name, docs_assets / dst_name)
        print(f"Synced {len(mapping)} fresh captures into {docs_assets}")

    print(json.dumps({"passed": True, "captures": len(results), "results": results}, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
