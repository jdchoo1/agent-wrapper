#!/usr/bin/env python3
"""Generate the pixel-art owl app icon and the frontend logo."""
from __future__ import annotations

import shutil
import struct
import subprocess
import tempfile
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ICON_DIR = ROOT / "app" / "src-tauri" / "icons"
ASSET_DIR = ROOT / "app" / "src" / "assets"

W = H = 32
TRANSPARENT = (0, 0, 0, 0)

# Palette
BORDER = (199, 185, 171, 255)
BG = (255, 255, 255, 255)
BG_SHADE = (245, 241, 236, 255)
LEAF_DARK = (48, 103, 54, 255)
LEAF = (91, 154, 91, 255)
LEAF_LIGHT = (143, 206, 126, 255)
BRANCH_DARK = (72, 49, 37, 255)
BRANCH = (122, 80, 53, 255)
BRANCH_LIGHT = (164, 112, 74, 255)
OUTLINE = (38, 27, 22, 255)
BROWN_DARK = (91, 58, 41, 255)
BROWN = (139, 89, 58, 255)
BROWN_LIGHT = (178, 120, 79, 255)
CREAM = (244, 230, 205, 255)
CREAM_LIGHT = (255, 247, 232, 255)
GOLD = (242, 181, 69, 255)
GOLD_LIGHT = (255, 218, 120, 255)
GOLD_DARK = (194, 126, 38, 255)
PUPIL = (34, 25, 22, 255)
BEAK = (232, 143, 56, 255)
BEAK_DARK = (176, 94, 32, 255)
FEET = (211, 151, 75, 255)

def put(canvas, x, y, color):
    if 0 <= x < W and 0 <= y < H:
        canvas[y][x] = color


def blend(canvas, x, y, color):
    if not (0 <= x < W and 0 <= y < H):
        return
    sr, sg, sb, sa = color
    dr, dg, db, da = canvas[y][x]
    a = sa / 255.0
    na = a + da / 255.0 * (1 - a)
    if na <= 0:
        canvas[y][x] = TRANSPARENT
        return
    nr = (sr * a + dr * (da / 255.0) * (1 - a)) / na
    ng = (sg * a + dg * (da / 255.0) * (1 - a)) / na
    nb = (sb * a + db * (da / 255.0) * (1 - a)) / na
    canvas[y][x] = (round(nr), round(ng), round(nb), round(na * 255))


def rect(canvas, x0, y0, x1, y1, color):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            put(canvas, x, y, color)


def rounded_rect(canvas, x0, y0, x1, y1, radius, color):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            dx = max(x0 + radius - x, 0, x - (x1 - radius))
            dy = max(y0 + radius - y, 0, y - (y1 - radius))
            if dx * dx + dy * dy <= radius * radius:
                put(canvas, x, y, color)


def circle(canvas, cx, cy, radius, color, alpha=False):
    rr = radius * radius
    for y in range(cy - int(radius) - 1, cy + int(radius) + 2):
        for x in range(cx - int(radius) - 1, cx + int(radius) + 2):
            dx = x - cx
            dy = y - cy
            if dx * dx + dy * dy <= rr:
                if alpha:
                    blend(canvas, x, y, color)
                else:
                    put(canvas, x, y, color)


def ring(canvas, cx, cy, outer, inner, color):
    oo = outer * outer
    ii = inner * inner
    for y in range(cy - int(outer) - 1, cy + int(outer) + 2):
        for x in range(cx - int(outer) - 1, cx + int(outer) + 2):
            d = (x - cx) ** 2 + (y - cy) ** 2
            if ii < d <= oo:
                put(canvas, x, y, color)


def line(canvas, x0, y0, x1, y1, color, width=1):
    dx = abs(x1 - x0)
    dy = -abs(y1 - y0)
    sx = 1 if x0 < x1 else -1
    sy = 1 if y0 < y1 else -1
    err = dx + dy
    while True:
        for ox in range(width):
            for oy in range(width):
                put(canvas, x0 + ox, y0 + oy, color)
        if x0 == x1 and y0 == y1:
            break
        e2 = 2 * err
        if e2 >= dy:
            err += dy
            x0 += sx
        if e2 <= dx:
            err += dx
            y0 += sy


def build_icon():
    canvas = [[TRANSPARENT for _ in range(W)] for _ in range(H)]

    # White rounded tile
    rounded_rect(canvas, 1, 1, 30, 30, 6, BORDER)
    rounded_rect(canvas, 2, 2, 29, 29, 5, BG)
    # Owl body
    rounded_rect(canvas, 7, 7, 25, 26, 8, OUTLINE)
    rounded_rect(canvas, 8, 8, 24, 25, 7, BROWN)

    # Ear tufts
    left_tuft = [
        (9, 4), (10, 4),
        (8, 5), (9, 5), (10, 5), (11, 5),
        (8, 6), (9, 6), (10, 6), (11, 6), (12, 6),
        (8, 7), (9, 7), (10, 7), (11, 7), (12, 7), (13, 7),
        (9, 8), (10, 8), (11, 8), (12, 8), (13, 8),
    ]
    right_tuft = [(32 - x, y) for x, y in left_tuft]
    for x, y in left_tuft + right_tuft:
        put(canvas, x, y, OUTLINE)
    left_fill = [
        (9, 5), (10, 5),
        (9, 6), (10, 6), (11, 6),
        (9, 7), (10, 7), (11, 7), (12, 7),
        (10, 8), (11, 8), (12, 8),
    ]
    right_fill = [(32 - x, y) for x, y in left_fill]
    for x, y in left_fill + right_fill:
        put(canvas, x, y, BROWN)
    put(canvas, 9, 5, BROWN_LIGHT)
    put(canvas, 22, 5, BROWN_LIGHT)

    # Wings
    rounded_rect(canvas, 8, 15, 10, 24, 2, BROWN_DARK)
    rounded_rect(canvas, 22, 15, 24, 24, 2, BROWN_DARK)
    for y in (17, 20, 23):
        put(canvas, 9, y, BROWN_LIGHT)
        put(canvas, 23, y, BROWN_LIGHT)
    put(canvas, 10, 16, BROWN_LIGHT)
    put(canvas, 22, 16, BROWN_LIGHT)

    # Facial discs
    for cx in (12, 20):
        circle(canvas, cx, 13, 4.6, OUTLINE)
        circle(canvas, cx, 13, 4.0, CREAM)
    for y in range(10, 17):
        put(canvas, 16, y, BROWN_DARK)

    # Eyes
    for cx in (12, 20):
        circle(canvas, cx, 13, 2.8, OUTLINE)
        circle(canvas, cx, 13, 2.2, GOLD)
        put(canvas, cx + 1, 14, GOLD_DARK)
        put(canvas, cx, 15, GOLD_DARK)
        put(canvas, cx - 1, 13, PUPIL)
        put(canvas, cx, 13, PUPIL)
        put(canvas, cx - 1, 14, PUPIL)
        put(canvas, cx, 14, PUPIL)
        put(canvas, cx - 1, 12, CREAM_LIGHT)

    # Beak
    for x in range(14, 19):
        put(canvas, x, 17, OUTLINE)
    put(canvas, 14, 18, OUTLINE)
    put(canvas, 15, 18, BEAK)
    put(canvas, 16, 18, BEAK)
    put(canvas, 17, 18, BEAK)
    put(canvas, 18, 18, OUTLINE)
    put(canvas, 15, 19, OUTLINE)
    put(canvas, 16, 19, BEAK_DARK)
    put(canvas, 17, 19, OUTLINE)
    put(canvas, 16, 20, OUTLINE)
    put(canvas, 16, 18, BEAK)

    # Chest
    rounded_rect(canvas, 12, 20, 20, 25, 3, CREAM)
    for x in (13, 15, 17, 19):
        put(canvas, x, 22, BROWN_LIGHT)
        put(canvas, x, 25, BROWN_LIGHT)
    for x in (14, 16, 18):
        put(canvas, x, 23, BROWN)
        put(canvas, x, 24, BROWN_LIGHT)
    put(canvas, 15, 21, CREAM_LIGHT)

    # Head highlights
    for x, y in [(9, 9), (10, 9), (9, 10), (23, 9), (22, 9), (23, 10)]:
        put(canvas, x, y, BROWN_LIGHT)
    put(canvas, 8, 12, BROWN_LIGHT)
    put(canvas, 24, 12, BROWN_LIGHT)

    return canvas

def write_png(path: Path, width: int, rows):
    raw = b"".join(b"\x00" + bytes(channel for px in row for channel in px) for row in rows)
    compressed = zlib.compress(raw, 9)

    def chunk(kind, data):
        return (
            struct.pack(">I", len(data))
            + kind
            + data
            + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
        )

    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, width, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", compressed)
        + chunk(b"IEND", b"")
    )
    path.write_bytes(png)


def scale_canvas(canvas, size):
    if size == W:
        return canvas
    rows = []
    for y in range(size):
        sy = min(H - 1, y * H // size)
        row = []
        for x in range(size):
            sx = min(W - 1, x * W // size)
            row.append(canvas[sy][sx])
        rows.append(row)
    return rows


def write_icons(canvas):
    ICON_DIR.mkdir(parents=True, exist_ok=True)
    ASSET_DIR.mkdir(parents=True, exist_ok=True)

    for name, size in {
        "32x32.png": 32,
        "128x128.png": 128,
        "128x128@2x.png": 256,
        "icon.png": 512,
    }.items():
        write_png(ICON_DIR / name, size, scale_canvas(canvas, size))

    # A 128px copy for the in-app rail / loading screen
    write_png(ASSET_DIR / "app-icon.png", 128, scale_canvas(canvas, 128))

    # ICNS via the native macOS iconutil
    if shutil.which("iconutil"):
        with tempfile.TemporaryDirectory() as tmp:
            iconset = Path(tmp) / "icon.iconset"
            iconset.mkdir()
            for size in (16, 32, 128, 256, 512):
                write_png(iconset / f"icon_{size}x{size}.png", size, scale_canvas(canvas, size))
                write_png(
                    iconset / f"icon_{size}x{size}@2x.png",
                    size * 2,
                    scale_canvas(canvas, size * 2),
                )
            subprocess.run(
                ["iconutil", "-c", "icns", str(iconset), "-o", str(ICON_DIR / "icon.icns")],
                check=True,
            )

    # ICO with embedded PNG images (PNG-compressed entries are supported by Windows)
    sizes = [256, 128, 64, 48, 32]
    images = [(size, make_png_bytes(size, scale_canvas(canvas, size))) for size in sizes]
    header = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    entries = b""
    for size, data in images:
        entries += struct.pack("<BBBBHHII", 0 if size == 256 else size, 0 if size == 256 else size, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    (ICON_DIR / "icon.ico").write_bytes(header + entries + b"".join(data for _, data in images))


def make_png_bytes(size, rows):
    raw = b"".join(b"\x00" + bytes(channel for px in row for channel in px) for row in rows)
    compressed = zlib.compress(raw, 9)

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", compressed)
        + chunk(b"IEND", b"")
    )


if __name__ == "__main__":
    write_icons(build_icon())
    print(f"generated app icons in {ICON_DIR}")
