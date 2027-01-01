#!/usr/bin/env python3
"""Places the gantry signs of the tutorial on a plan of the road."""
import io
import itertools
import pathlib
import re

import uharfbuzz as hb
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

FONTS = pathlib.Path(__file__).resolve().parent.parent / "docs/fonts"
BASE = pathlib.Path(__file__).resolve().parent.parent / "docs/tutoriales/senales-en-puente/img"
W, STEP, SIGN_W = 900, 170, 570
ROAD_X, ROAD_W = 150, 600


def sign(name, y):
    src = (BASE / f"{name}.svg").read_text()
    body = src[src.index("<svg") :]
    vb = re.search(r'viewBox="0 0 ([\d.]+) ([\d.]+)"', body)
    w, h = float(vb[1]), float(vb[2])
    sh = SIGN_W * h / w
    inner = body[body.index(">") + 1 : body.rindex("</svg>")]
    inner = re.sub(r"<title>.*?</title>", "", inner, flags=re.S)
    x = ROAD_X + (ROAD_W - SIGN_W) / 2
    post = (
        f'<path d="M{ROAD_X + 4} {y + sh + 8}V{y + sh / 2}H{ROAD_X + ROAD_W - 4}V{y + sh + 8}" '
        'fill="none" stroke="#f0efee" stroke-width="7" stroke-linejoin="round"/>'
    )
    return post + (
        f'<svg x="{x}" y="{y}" width="{SIGN_W}" height="{sh}" viewBox="0 0 {w} {h}">{inner}</svg>'
    )


def load(path, weight=None):
    """A web font as (fontTools font, HarfBuzz font), at one weight if variable."""
    font = TTFont(path)
    if weight:
        font = instancer.instantiateVariableFont(font, {"wght": weight})
    font.flavor = None  # HarfBuzz does not read WOFF2.
    data = io.BytesIO()
    font.save(data)
    return font, hb.Font(hb.Face(data.getvalue()))


def faces(weight):
    """Estedad at one weight, then DejaVu Sans for the arrows (needs brotli)."""
    name = "bold" if weight >= 700 else "regular"
    return [
        load(FONTS / "estedad-latin-wght-normal.woff2", weight),
        load(FONTS / "estedad-latin-ext-wght-normal.woff2", weight),
        load(FONTS / f"dejavu-sans-simbolos-{name}.woff2"),
    ]


FACES = {400: faces(400), 700: faces(700)}


def face_for(ch, weight):
    *words, symbols = FACES[weight]
    # Arrows and triangles never come from Estedad, as in the style sheet.
    if 0x2190 <= ord(ch) <= 0x25FF:
        return symbols
    return next(face for face in words if ord(ch) in face[0].getBestCmap())


def text(x, y, s, size=22, anchor="middle", color="#241f31", bold=True):
    """Label as paths: an SVG shown with <img> cannot load web fonts.

    HarfBuzz shapes each run, because Estedad builds letters such as the "i"
    through its substitution tables.
    """
    weight = 700 if bold else 400
    glyphs, advance = [], 0.0
    for _, run in itertools.groupby(s, lambda ch: id(face_for(ch, weight))):
        run = "".join(run)
        font, shaper = face_for(run[0], weight)
        buffer = hb.Buffer()
        buffer.add_str(run)
        buffer.guess_segment_properties()
        hb.shape(shaper, buffer)
        scale = size / font["head"].unitsPerEm
        for info, at in zip(buffer.glyph_infos, buffer.glyph_positions):
            glyphs.append((font, info.codepoint, scale, advance + at.x_offset * scale, at.y_offset * scale))
            advance += at.x_advance * scale
    left = x - advance / 2 if anchor == "middle" else x
    paths = []
    for font, glyph, scale, dx, dy in glyphs:
        shapes = font.getGlyphSet()
        pen = SVGPathPen(shapes, ntos=lambda v: f"{v:.1f}".removesuffix(".0"))
        shapes[font.getGlyphName(glyph)].draw(TransformPen(pen, (scale, 0, 0, -scale, left + dx, y - dy)))
        paths.append(pen.getCommands())
    return f'<path fill="{color}" d="{"".join(paths)}"/>'


def plan(name, exits, label):
    height = STEP * 8 + 110
    out = [f'<rect width="{W}" height="{height}" fill="#fafafa"/>']
    out.append(f'<rect x="{ROAD_X}" y="0" width="{ROAD_W}" height="{height}" fill="#b9bbbe"/>')
    # Gantry i (travel order 1..8) is drawn from the bottom up.
    top = lambda i: 30 + (8 - i) * STEP
    for n, (letter, place, side) in enumerate(exits):
        # Each exit leaves just past its decision gantry (gantries 1, 3, 5, 7).
        y = top(2 * n + 1) - 42
        right = side == "r"
        edge = ROAD_X + ROAD_W if right else ROAD_X
        end = W if right else 0
        if name == "autopista":
            out.append(f'<path d="M{edge - 1} {y + 30}L{end} {y - 45}V{y - 5}L{edge - 1} {y + 70}Z" fill="#b9bbbe"/>')
        else:
            out.append(f'<path d="M{edge - 1} {y}H{end}V{y + 48}H{edge - 1}Z" fill="#b9bbbe"/>')
        cx = (edge + end) / 2
        arrow = "→" if right else "←"
        ty = y - 24 if name == "autopista" else y + 32
        out.append(text(cx, ty, f"{arrow} {letter}", 30))
        for k, word in enumerate(place):
            out.append(text(cx, y + 92 + 22 * k, word, 19, bold=False))
    for i in range(1, 9):
        out.append(sign(f"{name}-{i}", top(i)))
    out.append(text(W / 2, height - 18, "▲ Sentido de circulación", 20))
    svg = (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {height}" role="img">'
        f"<title>{label}</title>{''.join(out)}</svg>\n"
    )
    (BASE / f"esquema-{name}.svg").write_text(svg)


plan(
    "autopista",
    [("A", ["Celaya"], "r"), ("B", ["Salamanca"], "r"), ("C", ["Irapuato"], "r"), ("D", ["Silao"], "r")],
    "Señales en puente de Querétaro hacia Aguascalientes, con salidas a la derecha",
)
plan(
    "giros",
    [("A", ["Jesús", "María"], "l"), ("B", ["Asientos"], "r"), ("C", ["San José", "de Gracia"], "l"), ("D", ["Tepezalá"], "r")],
    "Señales en puente de Aguascalientes hacia Zacatecas, con giros a ambos lados",
)
