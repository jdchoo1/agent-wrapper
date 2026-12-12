#!/usr/bin/env python3
"""Render the agent-wrapper README demo GIF.

Maintainer helper, not part of the application build. Requires Pillow and the
macOS system fonts below. It composes a short, looping product demo from the
real app screenshots; it does not capture the screen.

Usage:
  python3 scripts/make-demo-gif.py --lang en --out docs/assets/demo.en.gif
  python3 scripts/make-demo-gif.py --lang zh --out docs/assets/demo.zh-CN.gif
"""

from __future__ import annotations

import argparse
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "docs" / "assets"
W, H = 1200, 720
FPS = 10
DURATION = 12.0

PAPER = (246, 244, 239, 255)
INK = (25, 24, 23, 255)
MUTED = (111, 106, 97, 255)
LINE = (226, 221, 211, 255)
PRIMARY = (79, 70, 229, 255)
PRIMARY_SOFT = (238, 240, 255, 255)
GREEN = (4, 120, 87, 255)
GREEN_SOFT = (232, 247, 239, 255)
AMBER = (180, 83, 9, 255)
CODE = (30, 29, 36, 255)
CODE_2 = (39, 38, 47, 255)
TERM_TEXT = (244, 241, 233, 255)
TERM_MUTED = (169, 164, 184, 255)

FONT_UI = "/System/Library/Fonts/SFNS.ttf"
FONT_MONO = "/System/Library/Fonts/SFNSMono.ttf"
FONT_CJK = "/System/Library/Fonts/Hiragino Sans GB.ttc"


def font(path: str, size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(path, size)


def ui(size: int, lang: str) -> ImageFont.FreeTypeFont:
    return font(FONT_CJK if lang == "zh" else FONT_UI, size)


def mono(size: int, lang: str) -> ImageFont.FreeTypeFont:
    return font(FONT_CJK if lang == "zh" else FONT_MONO, size)


def ease_out(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return 1 - (1 - t) ** 3


def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


def blob(size: tuple[int, int], color: tuple[int, int, int, int], blur: int) -> Image.Image:
    layer = Image.new("RGBA", size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)
    draw.ellipse((0, 0, size[0], size[1]), fill=color)
    return layer.filter(ImageFilter.GaussianBlur(blur))


def background() -> Image.Image:
    image = Image.new("RGBA", (W, H), PAPER)
    # Soft indigo / amber wash.
    image.alpha_composite(blob((620, 620), (79, 70, 229, 34), 90), (-160, -260))
    image.alpha_composite(blob((520, 520), (180, 83, 9, 22), 80), (820, 420))
    draw = ImageDraw.Draw(image)
    for y in range(0, H, 18):
        for x in range(0, W, 18):
            alpha = 9 if y < 380 else 4
            draw.ellipse((x, y, x + 1, y + 1), fill=(79, 70, 229, alpha))
    return image


def rounded_shadow(
    size: tuple[int, int],
    radius: int,
    blur: int = 24,
    color: tuple[int, int, int, int] = (35, 29, 20, 36),
) -> Image.Image:
    pad = blur * 2
    layer = Image.new("RGBA", (size[0] + pad * 2, size[1] + pad * 2), (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)
    draw.rounded_rectangle(
        (pad, pad, pad + size[0], pad + size[1]), radius=radius, fill=color
    )
    return layer.filter(ImageFilter.GaussianBlur(blur))


def paste_card(
    base: Image.Image,
    card: Image.Image,
    pos: tuple[int, int],
    radius: int,
    shadow: int = 24,
    alpha: int = 255,
) -> None:
    shadow_layer = rounded_shadow(card.size, radius, shadow)
    sx = pos[0] - shadow * 2
    sy = pos[1] - shadow * 2
    if alpha < 255:
        shadow_layer.putalpha(shadow_layer.getchannel("A").point(lambda v: v * alpha // 255))
    base.alpha_composite(shadow_layer, (sx, sy))
    if alpha < 255:
        card = card.copy()
        card.putalpha(card.getchannel("A").point(lambda v: v * alpha // 255))
    base.alpha_composite(card, pos)


def make_terminal(lang: str) -> Image.Image:
    w, h = 542, 470
    card = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(card)
    draw.rounded_rectangle((0, 0, w - 1, h - 1), radius=16, fill=CODE)
    draw.rounded_rectangle((0, 0, w - 1, 38), radius=16, fill=CODE_2)
    draw.rectangle((0, 24, w - 1, 38), fill=CODE_2)
    for i, color in enumerate(((229, 115, 115), (240, 191, 100), (140, 201, 155))):
        x = 16 + i * 15
        draw.ellipse((x, 15, x + 8, 23), fill=color)
    title = "Claude Code — aw claude" if lang == "en" else "Claude Code — aw claude"
    draw.text((78, 12), title, font=mono(11, lang), fill=TERM_MUTED)
    return card


def wrap(text: str, fnt: ImageFont.FreeTypeFont, width: int) -> list[str]:
    lines: list[str] = []
    for paragraph in text.split("\n"):
        if not paragraph:
            lines.append("")
            continue
        current = ""
        for char in paragraph:
            trial = current + char
            if fnt.getlength(trial) <= width or not current:
                current = trial
            else:
                lines.append(current)
                current = char
        lines.append(current)
    return lines


def draw_terminal_content(
    card: Image.Image,
    lang: str,
    draft: str,
    typed: str,
    injected: bool,
    cursor_on: bool,
) -> None:
    draw = ImageDraw.Draw(card)
    pad_x = 22
    y = 58
    prompt_font = mono(12, lang)
    body_font = mono(15, lang)
    small_font = mono(10, lang)

    draw.text((pad_x, y), "~/projects/agent-wrapper", font=prompt_font, fill=TERM_MUTED)
    y += 22
    draw.text((pad_x, y), "$ aw claude", font=mono(15, lang), fill=(167, 243, 208))
    y += 30

    box_top = y
    box_h = 232
    draw.rounded_rectangle(
        (pad_x, box_top, 542 - pad_x, box_top + box_h),
        radius=10,
        outline=(82, 80, 96),
        width=1,
        fill=(25, 24, 31),
    )
    inner_x = pad_x + 14
    inner_w = 542 - pad_x * 2 - 28
    draw.text((inner_x, box_top + 12), ">", font=mono(15, lang), fill=(165, 180, 252))

    if injected:
        body = injected_text(lang)
        lines = []
        for line in body.split("\n"):
            lines.extend(wrap(line, mono(11 if lang == "en" else 11, lang), inner_w - 22))
        ty = box_top + 12
        for index, line in enumerate(lines[:14]):
            color = TERM_TEXT
            if line.startswith("#"):
                color = (165, 180, 252)
            elif line.startswith("-"):
                color = (209, 213, 219)
            draw.text((inner_x + 20, ty), line, font=mono(11, lang), fill=color)
            ty += 15
        badge = "NOT SENT" if lang == "en" else "未发送"
        bf = ui(10, lang)
        bw = bf.getlength(badge) + 16
        draw.rounded_rectangle(
            (542 - pad_x - bw - 10, box_top + box_h - 28, 542 - pad_x - 10, box_top + box_h - 8),
            radius=999,
            fill=(6, 78, 59),
            outline=(16, 185, 129),
            width=1,
        )
        draw.text(
            (542 - pad_x - bw - 2, box_top + box_h - 25),
            badge,
            font=bf,
            fill=(209, 250, 229),
        )
    else:
        prefix = "> "
        lines = wrap(typed, body_font, inner_w - 22)
        ty = box_top + 12
        for index, line in enumerate(lines):
            draw.text((inner_x + 20, ty), line, font=body_font, fill=TERM_TEXT)
            ty += 24
        if cursor_on:
            last = lines[-1] if lines else ""
            cx = inner_x + 20 + body_font.getlength(last)
            cy = box_top + 12 + max(0, len(lines) - 1) * 24
            draw.rectangle((cx + 2, cy, cx + 8, cy + 17), fill=(199, 210, 254))

    footer = "? for shortcuts" if lang == "en" else "? 查看快捷键"
    draw.text((pad_x, box_top + box_h + 14), footer, font=small_font, fill=TERM_MUTED)
    status = "Esc to interrupt" if lang == "en" else "Esc 中断"
    draw.text((542 - pad_x - small_font.getlength(status), box_top + box_h + 14), status, font=small_font, fill=TERM_MUTED)


def injected_text(lang: str) -> str:
    if lang == "en":
        return """# Role: Senior Backend Architect & Developer

## Goal
- Add Redis-backed rate limits to the public API.
- Keep normal traffic and existing contracts intact.

## Rules
- Use placeholders for thresholds and windows.
- Add metrics, tests, and a rollback path.

## Workflow
1. Confirm traffic shape and storage.
2. Implement per-IP and per-key limits.
3. Test burst, boundary, and failure paths."""
    return """# Role: 资深后端架构师 & 开发者

## Goal
- 为公共 API 增加基于 Redis 的限流。
- 保持正常流量与现有接口契约不变。

## Rules
- 阈值与窗口使用占位符，不擅自假设。
- 补充指标、测试与回滚方案。

## Workflow
1. 确认流量特征与存储方式。
2. 实现按 IP 与 Key 的限流。
3. 覆盖突发、边界与失败路径。"""


def app_panel(lang: str, alpha: int = 255) -> Image.Image:
    path = ASSETS / ("screenshot-picker.en.png" if lang == "en" else "screenshot-picker.zh-CN.png")
    shot = Image.open(path).convert("RGBA")
    # Trim the left rail; keep the app header, draft, context and candidates.
    shot = shot.crop((60, 0, 1000, 960))
    target_w, target_h = 500, 511
    shot = shot.resize((target_w, target_h), Image.LANCZOS)
    mask = Image.new("L", (target_w, target_h), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, target_w - 1, target_h - 1), radius=14, fill=255)
    shot.putalpha(mask)
    if alpha < 255:
        shot.putalpha(shot.getchannel("A").point(lambda v: v * alpha // 255))
    return shot


def draw_header(base: Image.Image, lang: str, step: int) -> None:
    draw = ImageDraw.Draw(base)
    logo = Image.open(ASSETS / "logo.png").convert("RGBA").resize((34, 34), Image.LANCZOS)
    base.alpha_composite(logo, (60, 36))
    draw.text((104, 40), "agent-wrapper", font=ui(20, lang), fill=INK)
    sub = "pre-send prompt enhancer for terminal agents" if lang == "en" else "终端 Agent 预发送提示词增强器"
    draw.text((104, 63), sub, font=ui(10, lang), fill=MUTED)

    pill = "aw → app → you" if lang == "en" else "终端 → 候选 → 你"
    pf = ui(10, lang)
    pw = pf.getlength(pill) + 24
    draw.rounded_rectangle((W - 60 - pw, 42, W - 60, 68), radius=999, fill=(255, 253, 249, 255), outline=LINE, width=1)
    draw.text((W - 60 - pw + 12, 49), pill, font=pf, fill=MUTED)

    # Step dots.
    labels = ["1", "2", "3", "4"]
    for index, label in enumerate(labels):
        x = W - 60 - 150 + index * 30
        active = index + 1 <= step
        fill = PRIMARY if active else (226, 221, 211, 255)
        draw.ellipse((x, 90, x + 18, 108), fill=fill)
        draw.text(
            (x + 9 - ui(9, lang).getlength(label) / 2, 93),
            label,
            font=ui(9, lang),
            fill=(255, 255, 255, 255) if active else MUTED,
        )


def draw_caption(base: Image.Image, lang: str, step: int, title: str, subtitle: str) -> None:
    draw = ImageDraw.Draw(base)
    draw.text((60, 646), f"0{step} · " + ("DEMO" if lang == "en" else "演示"), font=ui(10, lang), fill=PRIMARY)
    draw.text((60, 664), title, font=ui(22, lang), fill=INK)
    draw.text((60, 696), subtitle, font=ui(11, lang), fill=MUTED)


def draw_keycaps(base: Image.Image, lang: str, pulse: float) -> None:
    draw = ImageDraw.Draw(base)
    keys = ["⌘", "⇧", "P"] if lang == "en" else ["⌘", "⇧", "P"]
    scale = 1.0 + 0.06 * pulse
    fnt = ui(int(15 * scale), lang)
    x, y = 360, 600
    for key in keys:
        kw = max(30, fnt.getlength(key) + 18)
        draw.rounded_rectangle(
            (x, y, x + kw, y + 28),
            radius=7,
            fill=(255, 253, 249, 255),
            outline=(PRIMARY if pulse > 0.4 else LINE),
            width=2 if pulse > 0.4 else 1,
        )
        draw.text((x + (kw - fnt.getlength(key)) / 2, y + 6), key, font=fnt, fill=PRIMARY if pulse > 0.4 else INK)
        x += kw + 7


def draw_app_highlight(base: Image.Image, app_pos: tuple[int, int], pulse: float, selected: bool) -> None:
    overlay = Image.new("RGBA", base.size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(overlay)
    ax, ay = app_pos
    # Candidate card area in the crop (screenshot coords 100..950 x 790..960).
    x0, y0 = ax + 22, ay + 420
    x1, y1 = ax + 472, ay + 508
    if selected:
        draw.rounded_rectangle((x0, y0, x1, y1), radius=12, fill=(79, 70, 229, 22), outline=(79, 70, 229, 220), width=2)
        draw.rounded_rectangle((x0 + 10, y0 - 12, x0 + 42, y0 + 14), radius=999, fill=PRIMARY)
        draw.text((x0 + 21, y0 - 9), "✓", font=ui(11, "en"), fill=(255, 255, 255, 255))
    else:
        alpha = int(70 + 115 * pulse)
        draw.rounded_rectangle((x0, y0, x1, y1), radius=12, outline=(79, 70, 229, alpha), width=2)
    # Cursor near the Use button.
    cx, cy = ax + 437, ay + 458
    draw.polygon([(cx, cy), (cx + 14, cy + 5), (cx + 7, cy + 8), (cx + 4, cy + 15)], fill=(25, 24, 23, 255))
    draw.polygon([(cx, cy), (cx + 14, cy + 5), (cx + 7, cy + 8), (cx + 4, cy + 15)], outline=(255, 255, 255, 255))
    base.alpha_composite(overlay)


def draw_end_card(base: Image.Image, lang: str, alpha: float) -> None:
    if alpha <= 0:
        return
    overlay = Image.new("RGBA", (W, H), (25, 24, 23, int(255 * alpha)))
    base.alpha_composite(overlay)
    draw = ImageDraw.Draw(base)
    logo = Image.open(ASSETS / "logo.png").convert("RGBA").resize((72, 72), Image.LANCZOS)
    base.alpha_composite(logo, (W // 2 - 36, 196))
    title = "agent-wrapper"
    tf = ui(38, lang)
    draw.text(((W - tf.getlength(title)) / 2, 292), title, font=tf, fill=(255, 253, 249, 255))
    line = "Review the prompt before you press Enter." if lang == "en" else "按下 Enter 前，先 review 你的 Prompt。"
    lf = ui(15, lang)
    draw.text(((W - lf.getlength(line)) / 2, 346), line, font=lf, fill=(201, 196, 216, 255))
    url = "jdchoo1.github.io/agent-wrapper"
    uf = mono(13, lang)
    draw.text(((W - uf.getlength(url)) / 2, 400), url, font=uf, fill=(199, 210, 254, 255))
    foot = "No auto-send · No telemetry · MIT" if lang == "en" else "不自动发送 · 无遥测 · MIT"
    ff = ui(10, lang)
    draw.text(((W - ff.getlength(foot)) / 2, 448), foot, font=ff, fill=(150, 145, 165, 255))


def render(lang: str, t: float) -> Image.Image:
    base = background()
    draw_header(base, lang, 1 if t < 3.2 else 2 if t < 4.4 else 3 if t < 7.2 else 4)

    terminal = make_terminal(lang)
    draft = (
        "Add a rate limiter to the public API with Redis, metrics, and tests"
        if lang == "en"
        else "给公共 API 增加 Redis 限流，并补充指标和测试"
    )
    type_start, type_end = 0.9, 3.1
    progress = ease_out((t - type_start) / (type_end - type_start))
    typed = draft[: int(len(draft) * progress)] if t >= type_start else ""
    injected = t >= 7.2
    cursor_on = (int(t * 10) % 8) < 5
    draw_terminal_content(terminal, lang, draft, typed, injected, cursor_on)
    tpos = (60, 128)
    paste_card(base, terminal, tpos, 16, 26)

    # Hotkey keycaps appear between typing and the app reveal.
    if 3.15 <= t < 4.9:
        pulse = 0.5 + 0.5 * math.sin((t - 3.15) * 9)
        draw_keycaps(base, lang, pulse)

    # A faint placeholder keeps the composition balanced before the app opens.
    if t < 3.35:
        ghost_alpha = int(255 * max(0.0, 1.0 - max(0.0, t - 2.6) / 0.75))
        if ghost_alpha > 0:
            ghost = Image.new("RGBA", (W, H), (0, 0, 0, 0))
            gd = ImageDraw.Draw(ghost)
            gd.rounded_rectangle(
                (650, 122, 1150, 633),
                radius=14,
                outline=(226, 221, 211, min(170, ghost_alpha)),
                width=2,
            )
            ghost_logo = Image.open(ASSETS / "logo.png").convert("RGBA").resize((44, 44), Image.LANCZOS)
            ghost_logo.putalpha(ghost_logo.getchannel("A").point(lambda v: v * ghost_alpha // 255))
            base.alpha_composite(ghost_logo, (878, 330))
            gf = ui(13, lang)
            hint = "The app opens here" if lang == "en" else "App 将在这里打开"
            gd.text((900 - gf.getlength(hint) / 2, 392), hint, font=gf, fill=(111, 106, 97, min(210, ghost_alpha)))
            kf = ui(11, lang)
            hotkey = "press  ⌘ ⇧ P" if lang == "en" else "按  ⌘ ⇧ P"
            gd.text((900 - kf.getlength(hotkey) / 2, 420), hotkey, font=kf, fill=(79, 70, 229, min(190, ghost_alpha)))
            base.alpha_composite(ghost)

    # App panel slides in after the hotkey.
    app_alpha = int(255 * ease_out((t - 3.35) / 0.9)) if t >= 3.35 else 0
    if app_alpha > 0:
        slide = ease_out((t - 3.35) / 0.9)
        app_x = int(lerp(700, 650, slide))
        app_y = 122
        panel = app_panel(lang, app_alpha)
        paste_card(base, panel, (app_x, app_y), 14, 22, alpha=app_alpha)
        if app_alpha > 200:
            draw = ImageDraw.Draw(base)
            draw.rounded_rectangle(
                (app_x, app_y, app_x + 499, app_y + 510),
                radius=14,
                outline=(226, 221, 211, 255),
                width=1,
            )
        if t >= 4.4:
            pulse = 0.5 + 0.5 * math.sin((t - 4.4) * 5)
            draw_app_highlight(base, (app_x, app_y), pulse, t >= 7.2)


    if t < 3.2:
        title = "Type the draft where you already work."
        sub = "aw claude · the wrapper mirrors the current input line, locally."
        if lang == "zh":
            title = "在原来的终端里输入草稿。"
            sub = "aw claude · wrapper 只在本地镜像当前输入行。"
        draw_caption(base, lang, 1, title, sub)
    elif t < 4.4:
        title = "Press the hotkey."
        sub = "The app reads the draft and, if enabled, recent project context."
        if lang == "zh":
            title = "按下全局热键。"
            sub = "App 读取草稿；开启时附带最近的项目上下文。"
        draw_caption(base, lang, 2, title, sub)
    elif t < 7.2:
        title = "Compare 1–9 candidates. Nothing is sent."
        sub = "Different variants: rigorous, concise, boundary-first."
        if lang == "zh":
            title = "比较 1–9 条候选，不会自动发送。"
            sub = "不同变体：严谨开发、工程简报、边界验收。"
        draw_caption(base, lang, 3, title, sub)
    elif t < 9.6:
        title = "Choose one. It fills the input."
        sub = "Review it, then press Enter yourself. The app never sends."
        if lang == "zh":
            title = "选一条，回填到输入框。"
            sub = "检查后自己按 Enter。App 不会替你发送。"
        draw_caption(base, lang, 4, title, sub)

    # Small footer.
    draw = ImageDraw.Draw(base)
    foot = "No auto-send · No telemetry · MIT" if lang == "en" else "不自动发送 · 无遥测 · MIT"
    draw.text((W - 60 - ui(9, lang).getlength(foot), 700), foot, font=ui(9, lang), fill=MUTED)

    if t >= 9.6:
        draw_end_card(base, lang, ease_out((t - 9.6) / 0.8))
    return base.convert("RGB")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--lang", choices=["en", "zh"], default="en")
    parser.add_argument("--frame", type=float)
    parser.add_argument("--out", default="/tmp/demo.gif")
    args = parser.parse_args()
    if args.frame is not None:
        image = render(args.lang, args.frame)
        image.save("/tmp/demo-frame.png")
        print("saved /tmp/demo-frame.png")
        return

    frames = []
    count = int(DURATION * FPS)
    for index in range(count):
        t = index / FPS
        frames.append(render(args.lang, t))
        if index % 10 == 0:
            print(f"{index}/{count}")
    suffix = "en" if args.lang == "en" else "zh-CN"
    poster = frames[min(len(frames) - 1, int(8.0 * FPS))]
    poster.save(ASSETS / f"demo-poster.{suffix}.png", optimize=True)

    frames[0].save(
        args.out,
        save_all=True,
        append_images=frames[1:],
        duration=int(1000 / FPS),
        loop=0,
        optimize=True,
        disposal=2,
    )
    print("saved", args.out, Path(args.out).stat().st_size, "bytes")
    print("saved", ASSETS / f"demo-poster.{suffix}.png")


if __name__ == "__main__":
    main()
