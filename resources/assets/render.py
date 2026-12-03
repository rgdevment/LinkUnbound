"""Draws the Store screenshots, the promo art and the social previews from templates/.

Usage: python resources/assets/render.py Nunito[wght].ttf [name ...]
The real app panels in sources/ui/ were cut from the 2.14 captures; the rest is drawn here.
"""

import html
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ASSETS = Path(__file__).resolve().parent
RESOURCES = ASSETS.parent
sys.path.insert(0, str(RESOURCES / "icons"))
from render import chromium  # noqa: E402

COPY = json.loads((ASSETS / "templates" / "copy.json").read_text(encoding="utf-8"))
ICON = "icons/app-windows.svg"
WORD = "assets/brand/wordmark-dark.svg"
MASCOT = "mascot/tabear-head.svg"

PANELS = {
    "picker": dict(dx=2, dy=13, w=810, h=406, r=16),
    "window": dict(dx=1, dy=1, w=1082, h=820, r=8),
    "list-dark": dict(dx=2, dy=2, w=520, h=421, r=12),
    "list-light": dict(dx=3, dy=2, w=517, h=420, r=12),
}


def esc(text):
    return html.escape(text, quote=True)


def lockup(size, extra=""):
    return (f'<div class="lockup" style="font-size:{size}px;{extra}">'
            f'<img class="icon" src="{ICON}"><img class="word" src="{WORD}"></div>')


def chips(items, size, extra=""):
    inner = "".join(f'<span class="chip">{esc(one)}</span>' for one in items)
    return f'<div class="chips" style="font-size:{size}px;{extra}">{inner}</div>'


def glow(x, y, w, h, alpha=1.0):
    return f'<div class="glow" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px;opacity:{alpha}"></div>'


def panel(source, kind, x, y, scale=1.0, inner=""):
    p = PANELS[kind]
    return (f'<div class="frame" style="left:{x}px;top:{y}px;width:{p["w"]}px;height:{p["h"]}px;--r:{p["r"]}px;'
            f'overflow:hidden;transform:scale({scale});transform-origin:0 0">'
            f'<img class="ui" src="assets/sources/ui/{source}.png" style="position:absolute;left:-{p["dx"]}px;top:-{p["dy"]}px;clip-path:none">'
            f"{inner}</div>")


TITLEBAR = f'<div class="patch titlebar" style="left:6px;top:3px;width:300px;height:36px;padding-left:8px"><img src="{ICON}">Tabear</div>'
URL = '<div class="patch urlpatch" style="left:220px;top:86px;width:370px;height:32px">www.tabear.app</div>'


def icon_mask(left, hole_inset, hole_radius):
    hole = (f'position:absolute;inset:{hole_inset}px;border-radius:{hole_radius};'
            "box-shadow:0 0 0 40px #2f3138")
    return (f'<div style="position:absolute;left:{left}px;top:184px;width:55px;height:55px;overflow:hidden">'
            f'<div style="{hole}"></div></div>')


BROWSER_SQUARES = icon_mask(38, 3, "50%") + icon_mask(298, 5, "50%") + icon_mask(558, 3, "13px")


def page(w, h, body, font):
    return f"""<!DOCTYPE html><html><head><meta charset="utf-8">
<base href="{RESOURCES.as_uri()}/">
<link rel="stylesheet" href="assets/templates/style.css">
<style>@font-face{{font-family:"Nunito";src:url("{Path(font).resolve().as_uri()}");font-weight:200 1000}}
:root{{--w:{w}px;--h:{h}px}}</style></head>
<body><div class="stage"><div class="dots"></div><div class="beam"></div><div class="rim"></div>{body}</div></body></html>"""


def text_block(x, y, width, c, title_px, body_px, top=""):
    eyebrow = f'<div class="eyebrow" style="font-size:26px;margin-bottom:26px">{esc(c["eyebrow"])}</div>' if "eyebrow" in c else ""
    return (f'<div style="position:absolute;left:{x}px;top:{y}px;width:{width}px;transform:translateY(-50%)">'
            f'{top}{eyebrow}<div class="title" style="font-size:{title_px}px">{esc(c["title"])}</div>'
            f'<div class="body" style="font-size:{body_px}px;margin-top:30px">{esc(c["body"])}</div></div>')


def bottom_chips(c):
    return f'<div style="position:absolute;left:0;right:0;top:952px;display:flex;justify-content:center">{chips(c["chips"], 29)}</div>'


def store_picker(c, lang):
    head = lockup(52, "margin-bottom:44px")
    bear = f'<img src="{MASCOT}" style="position:absolute;left:{1000 + 405 - 125}px;top:208px;width:250px">'
    return (glow(900, 120, 1100, 820) + glow(-200, 200, 900, 700, 0.6)
            + text_block(110, 500, 820, c, 96, 36, head) + bear
            + panel(f"picker-{lang}", "picker", 1000, 330, inner=URL + BROWSER_SQUARES) + bottom_chips(c))


def store_window(c, lang, source, ui_left):
    window_x, text_x = (60, 1230) if ui_left else (778, 110)
    return (glow(window_x - 100, 60, 1280, 940) + glow(text_x - 200, 180, 900, 700, 0.55)
            + text_block(text_x, 500, 600, c, 88, 34)
            + panel(f"{source}-{lang}", "window", window_x, 100, inner=TITLEBAR) + bottom_chips(c))


def store_closing(c):
    return (glow(460, 60, 1000, 900)
            + f'<img src="{MASCOT}" style="position:absolute;left:{960 - 200}px;top:150px;width:400px">'
            + '<div style="position:absolute;left:0;right:0;top:530px;display:flex;flex-direction:column;align-items:center">'
            + lockup(92)
            + f'<div class="body" style="font-size:44px;margin-top:40px;color:#c3cbe0">{esc(c["body"])}</div>'
            + f'<div style="font-size:32px;font-weight:800;margin-top:30px;color:#e9eefb">{esc(c["channels"])}</div>'
            + '<div style="font-size:42px;font-weight:900;margin-top:30px;color:var(--blue-soft)">tabear.app</div></div>')


def social_dark(c):
    return (glow(560, -40, 800, 700) + glow(-160, 160, 700, 500, 0.5)
            + '<div style="position:absolute;left:88px;top:320px;width:540px;transform:translateY(-50%)">'
            + lockup(40, "margin-bottom:34px")
            + f'<div class="title" style="font-size:62px">{esc(c["title"])}</div>'
            + chips(c["chips"], 21, "margin-top:34px") + "</div>"
            + panel("list-dark", "list-dark", 680, 108))


def social_blue(c):
    return ('<div style="position:absolute;inset:0;z-index:-4;background:radial-gradient(ellipse 90% 90% at 20% 100%,#4f8bff,transparent 60%),linear-gradient(160deg,#2f6bff,#1e4fd6)"></div>'
            + '<div style="position:absolute;left:88px;top:320px;width:560px;transform:translateY(-50%)">'
            + '<div style="display:inline-flex;padding:14px 22px;border-radius:22px;background:rgba(10,14,26,0.55);box-shadow:inset 0 0 0 1px rgba(255,255,255,0.18);margin-bottom:34px">'
            + lockup(34) + "</div>"
            + f'<div style="font-size:62px;font-weight:900;letter-spacing:-0.025em;line-height:1.02;color:#fff">{esc(c["title"])}</div>'
            + f'<div style="font-size:23px;font-weight:600;line-height:1.45;margin-top:26px;color:rgba(255,255,255,0.9)">{esc(c["body"])}</div></div>'
            + panel("list-light", "list-light", 690, 110))


def points(rows, size, columns):
    cells = "".join(
        f'<div style="display:flex;gap:0.6em;align-items:baseline"><span style="width:0.45em;height:0.45em;border-radius:50%;flex:none;background:var(--blue-soft);box-shadow:0 0 10px var(--blue);transform:translateY(-0.12em)"></span>'
        f'<span><b style="color:#eef2fb;font-weight:800">{esc(a)}</b> <span style="color:var(--muted);font-weight:600">{esc(b)}</span></span></div>'
        for a, b in rows)
    return f'<div style="display:grid;grid-template-columns:repeat({columns},auto);gap:0.9em 2.2em;font-size:{size}px">{cells}</div>'


def big_icon(x, y, size):
    return (glow(x - size * 0.6, y - size * 0.6, size * 2.2, size * 2.2)
            + f'<img src="{ICON}" style="position:absolute;left:{x}px;top:{y}px;width:{size}px;height:{size}px;'
            f'filter:drop-shadow(0 40px 80px rgba(47,107,255,0.55)) drop-shadow(0 0 1px rgba(255,255,255,0.4))">')


def promo_boxart(p):
    return (big_icon(390, 230, 300)
            + '<div style="position:absolute;left:0;right:0;top:620px;display:flex;flex-direction:column;align-items:center">'
            + f'<img src="{WORD}" style="height:112px">'
            + f'<div class="eyebrow" style="font-size:26px;margin-top:30px">{esc(p["kind"])}</div>'
            + chips(p["badges"][1:], 24, "margin-top:40px;justify-content:center") + "</div>")


def promo_poster(p):
    return (big_icon(250, 150, 220)
            + '<div style="position:absolute;left:0;right:0;top:450px;display:flex;flex-direction:column;align-items:center">'
            + f'<img src="{WORD}" style="height:84px">'
            + f'<div class="body" style="font-size:24px;margin-top:22px">{esc(p["tagline"])}</div>'
            + '<div style="width:60px;height:2px;margin:44px 0;background:linear-gradient(90deg,transparent,var(--blue-soft),transparent)"></div>'
            + points(p["points"], 21, 1)
            + chips(p["badges"][1:], 18, "margin-top:56px;justify-content:center") + "</div>")


def promo_hero(p):
    badges = " · ".join(esc(one) for one in p["badges"])
    return (big_icon(300, 360, 360) + glow(1100, 200, 900, 700, 0.5)
            + '<div style="position:absolute;left:1040px;top:540px;width:800px;transform:translateY(-50%)">'
            + f'<div class="eyebrow" style="font-size:18px;letter-spacing:0.16em">{badges}</div>'
            + f'<img src="{WORD}" style="height:136px;margin-top:34px;display:block">'
            + f'<div class="body" style="font-size:34px;margin-top:22px">{esc(p["tagline"])}</div>'
            + '<div style="width:520px;height:1px;margin:46px 0;background:linear-gradient(90deg,var(--blue-soft),transparent)"></div>'
            + points(p["points"], 22, 2)
            + f'<div style="font-size:20px;font-style:italic;color:#7b86a3;margin-top:56px">{esc(p["motto"])}</div></div>'
            + '<div style="position:absolute;left:60px;bottom:38px;display:flex;align-items:center;gap:24px;font-size:17px;color:#6e7894">'
            + lockup(22) + f'<span>{esc(p["repo"])}</span></div>')


def promo_banner(p):
    return (glow(150, 80, 900, 560) + glow(700, 250, 600, 400, 0.6)
            + panel("rules-en", "window", 50, 70, 0.6, TITLEBAR)
            + panel("list-dark", "list-dark", 690, 190, 0.82)
            + lockup(30, "position:absolute;right:60px;top:52px"))


def jobs():
    out = []
    for lang, store in COPY["store"].items():
        d = store["dir"]
        out.append((f"{d}/{store['picker']['file']}", 1920, 1080, store_picker(store["picker"], lang)))
        out.append((f"{d}/{store['rules']['file']}", 1920, 1080, store_window(store["rules"], lang, "rules", False)))
        out.append((f"{d}/{store['browsers']['file']}", 1920, 1080, store_window(store["browsers"], lang, "browsers", True)))
        out.append((f"{d}/{store['settings']['file']}", 1920, 1080, store_window(store["settings"], lang, "settings", False)))
        out.append((f"{d}/{store['closing']['file']}", 1920, 1080, store_closing(store["closing"])))
    for social in COPY["social"].values():
        out.append((social["dark"]["file"], 1280, 640, social_dark(social["dark"])))
        out.append((social["blue"]["file"], 1280, 640, social_blue(social["blue"])))
    p = COPY["promo"]
    out += [
        ("promo/boxart-1080x1080.png", 1080, 1080, promo_boxart(p)),
        ("promo/poster-720x1080.png", 720, 1080, promo_poster(p)),
        ("promo/hero-1920x1080.png", 1920, 1080, promo_hero(p)),
        ("promo/hero-1200x620-en.png", 1200, 620, promo_banner(p)),
    ]
    return out


def shoot(target, w, h, body, font, work):
    page_path = Path(work) / (target.replace("/", "_") + ".html")
    page_path.write_text(page(w, h, body, font), encoding="utf-8")
    subprocess.run(
        [chromium(), "--headless", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
         "--virtual-time-budget=5000", f"--screenshot={ASSETS / target}", f"--window-size={w},{h}",
         f"--user-data-dir={work}", "--allow-file-access-from-files", page_path.as_uri()],
        check=True, capture_output=True,
    )


def main():
    if len(sys.argv) < 2:
        sys.exit("uso: render.py Nunito[wght].ttf [nombre ...]")
    font, only = sys.argv[1], sys.argv[2:]
    work = tempfile.mkdtemp()
    for target, w, h, body in jobs():
        if only and not any(one in target for one in only):
            continue
        shoot(target, w, h, body, font, work)
        print(target)


if __name__ == "__main__":
    main()
