"""Draws the tabear wordmark as outlines, with a bear paw for the a.

Usage: python wordmark.py Nunito[wght].ttf OUT_DIR  (needs fonttools; Nunito is OFL)
"""
import sys
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
font = instantiateVariableFont(TTFont(sys.argv[1]), {"wght": 900})
gs, cmap, hmtx = font.getGlyphSet(), font.getBestCmap(), font["hmtx"]
upm = font["head"].unitsPerEm
xh = font["OS/2"].sxHeight
asc = font["OS/2"].sCapHeight
TRACK = -10
def glyph(ch, x):
    name = cmap[ord(ch)]
    pen = SVGPathPen(gs)
    gs[name].draw(TransformPen(pen, (1, 0, 0, -1, x, 0)))
    return pen.getCommands(), hmtx[name][0]
paths, x = [], 0
d, adv = glyph("T", x); paths.append(d); x += adv + TRACK
PAW_SIZE = 700
PAW_GAP = 50
PAW_PAD_BOTTOM = 0.95
PAW_BLUE = (
    '<path d="M50 46C74 46 90 62 88 78C86 94 70 96 50 92C30 96 14 94 12 78C10 62 26 46 50 46Z"/>'
    '<circle cx="17" cy="36" r="12"/><circle cx="39" cy="18" r="12.5"/>'
    '<circle cx="61" cy="18" r="12.5"/><circle cx="83" cy="36" r="12"/>'
)
PAW_INNER_EAR_BLUE = (
    '<ellipse cx="50" cy="72" rx="20" ry="13"/>'
    '<circle cx="17" cy="35" r="5"/><circle cx="39" cy="17" r="5.5"/>'
    '<circle cx="61" cy="17" r="5.5"/><circle cx="83" cy="35" r="5"/>'
)
x += PAW_GAP
paw_svg = (
    f'<g transform="translate({x} {-PAW_SIZE * PAW_PAD_BOTTOM:.0f}) scale({PAW_SIZE / 100})">'
    f'<g fill="#3D7BFF">{PAW_BLUE}</g><g fill="#A9C8FF">{PAW_INNER_EAR_BLUE}</g></g>'
)
x += PAW_SIZE + PAW_GAP + TRACK
for ch in "Bear":
    d, adv = glyph(ch, x); paths.append(d); x += adv + TRACK
x -= TRACK
pad = 20
W, top_y, H = x + 2 * pad, -asc - pad, asc + 2 * pad + 20
def svg(ink):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{-pad} {top_y} {W:.0f} {H:.0f}" width="{W/4:.0f}" height="{H/4:.0f}" role="img" aria-label="Tabear">'
            f'<title>Tabear</title><path fill="{ink}" d="{" ".join(paths)}"/>{paw_svg}</svg>\n')
open(sys.argv[2] + "/wordmark-dark.svg", "w", newline="\n").write(svg("#F4F6FA"))
open(sys.argv[2] + "/wordmark-light.svg", "w", newline="\n").write(svg("#0F1623"))
print(upm, xh, asc, W, H)
