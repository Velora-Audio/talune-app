import argparse
import html
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOKENS = ROOT / "tokens" / "talune.tokens.json"
PLATFORMS = ROOT / "tokens" / "platform"
TEMPLATE = Path(__file__).resolve().parent / "preview.html.tpl"
STYLESHEET = Path(__file__).resolve().parent / "preview.css"
OUTPUT = ROOT / "docs" / "kit" / "preview" / "index.html"

COLOR_PATTERN = re.compile(r"^#[0-9A-Fa-f]{6}([0-9A-Fa-f]{2})?$")

REQUIRED_CONTRAST = [
    ("textPrimary", "background"),
    ("textSecondary", "background"),
    ("textMuted", "background"),
    ("accent", "background"),
    ("danger", "background"),
    ("qualityLow", "background"),
    ("textPrimary", "surface"),
    ("textSecondary", "surface"),
]

WARNING_CONTRAST = [
    ("textMuted", "surface"),
    ("textMuted", "surfaceRaised"),
    ("textMuted", "surfaceOverlay"),
    ("danger", "surfaceOverlay"),
]


def load():
    with TOKENS.open(encoding="utf-8") as handle:
        tokens = json.load(handle)
    platforms = []
    for path in sorted(PLATFORMS.glob("*.json")):
        with path.open(encoding="utf-8") as handle:
            platforms.append(json.load(handle))
    order = {"windows": 0, "macos": 1, "android": 2, "ios": 3}
    platforms.sort(key=lambda item: order.get(item["platform"], 99))
    return tokens, platforms


def luminance(value):
    digits = value.lstrip("#")[:6]
    channels = [int(digits[index:index + 2], 16) / 255 for index in (0, 2, 4)]
    linear = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]


def contrast(first, second):
    high, low = sorted((luminance(first), luminance(second)), reverse=True)
    return (high + 0.05) / (low + 0.05)


def check(tokens, platforms):
    problems = []
    for name, value in tokens["color"].items():
        if not COLOR_PATTERN.match(value):
            problems.append(f"cor inválida: {name}={value}")
    if tokens["meta"]["version"] != 2:
        problems.append("meta.version deve ser 2")
    for required in ("type", "space", "radius", "motion", "elevation", "breakpoints", "size", "z", "opacity"):
        if required not in tokens:
            problems.append(f"grupo ausente: {required}")
    for name, style in tokens["type"]["styles"].items():
        for field in ("size", "lineHeight", "weight", "mobileSize", "mobileLineHeight"):
            if field not in style:
                problems.append(f"estilo {name} sem {field}")
    for foreground, background in REQUIRED_CONTRAST:
        ratio = contrast(tokens["color"][foreground], tokens["color"][background])
        if ratio < 4.5:
            problems.append(f"contraste {foreground}/{background} = {ratio:.2f} < 4.5")
    for platform in platforms:
        for field in ("platform", "family", "controlHeight", "focusRing", "minWidth", "minHeight"):
            if field not in platform:
                problems.append(f"override sem {field}")
    warnings = []
    for foreground, background in WARNING_CONTRAST:
        ratio = contrast(tokens["color"][foreground], tokens["color"][background])
        if ratio < 4.5:
            warnings.append(f"{foreground}/{background} = {ratio:.2f} (uso restrito)")
    return problems, warnings


def swatches(tokens):
    items = []
    for name, value in tokens["color"].items():
        ratio = contrast(value, tokens["color"]["background"])
        items.append(
            '<div class="swatch"><div class="chip" style="background:'
            + value
            + '"></div><div class="meta"><strong>'
            + html.escape(name)
            + "</strong><span>"
            + html.escape(value)
            + f" · {ratio:.1f}:1</span></div></div>"
        )
    return '<div class="swatches">' + "".join(items) + "</div>"


def typography(tokens):
    rows = []
    for name, style in tokens["type"]["styles"].items():
        text = "Talune " + str(style["size"])
        if style.get("case") == "upper":
            text = "TALUNE " + str(style["size"])
        rows.append(
            '<div class="type-row"><span class="tag">'
            + html.escape(name)
            + '</span><span class="sample" style="font-size:'
            + str(style["size"])
            + "px;line-height:"
            + str(style["lineHeight"])
            + "px;font-weight:"
            + str(style["weight"])
            + ";letter-spacing:"
            + str(style["tracking"])
            + "em;"
            + ("text-transform:uppercase;" if style.get("case") == "upper" else "")
            + ("font-variant-numeric:tabular-nums;" if style.get("tabular") else "")
            + '">'
            + text
            + '</span><span class="use">'
            + f'{style["size"]}/{style["lineHeight"]} · mobile {style["mobileSize"]}/{style["mobileLineHeight"]}'
            + "</span></div>"
        )
    return "".join(rows)


def spacing(tokens):
    rows = []
    for name, value in tokens["space"].items():
        rows.append(
            '<div class="space-row"><span class="name">'
            + html.escape(name)
            + '</span><span class="bar" style="width:'
            + str(max(value, 2))
            + 'px"></span><span class="name">'
            + str(value)
            + "</span></div>"
        )
    return "".join(rows)


def radius(tokens):
    boxes = []
    for name, value in tokens["radius"].items():
        boxes.append(
            '<div class="radius-box" style="border-radius:'
            + str(min(value, 32))
            + 'px">'
            + html.escape(name)
            + " "
            + str(value)
            + "</div>"
        )
    return '<div class="radius-row">' + "".join(boxes) + "</div>"


def elevation(tokens):
    boxes = []
    for name, value in tokens["elevation"].items():
        boxes.append(
            '<div class="elevation-box" style="box-shadow:'
            + value
            + '">elevation '
            + html.escape(name)
            + "</div>"
        )
    return '<div class="elevation-row">' + "".join(boxes) + "</div>"


def sizes(tokens):
    rows = []
    for name, value in tokens["size"].items():
        rows.append(
            "<tr><td>"
            + html.escape(name)
            + "</td><td>"
            + str(value)
            + "</td></tr>"
        )
    return (
        '<table class="table"><thead><tr><th>Token</th><th>Valor</th></tr></thead><tbody>'
        + "".join(rows)
        + "</tbody></table>"
    )


def platform_table(platforms):
    headers = ["item", "windows", "macos", "android", "ios"]
    keys = [("family", "família"), ("controlHeight", "altura de controle"), ("focusRing", "anel de foco"), ("minWidth", "largura mínima"), ("minHeight", "altura mínima")]
    rows = []
    for key, label in keys:
        cells = "".join("<td>" + html.escape(str(platform[key])) + "</td>" for platform in platforms)
        rows.append("<tr><td>" + html.escape(label) + "</td>" + cells + "</tr>")
    head = "".join("<th>" + html.escape(item) + "</th>" for item in headers)
    return '<table class="table"><thead><tr>' + head + "</tr></thead><tbody>" + "".join(rows) + "</tbody></table>"


def buttons():
    return (
        '<div class="buttons">'
        '<span class="btn primary">Reproduzir</span>'
        '<span class="btn secondary">Adicionar à fila</span>'
        '<span class="btn ghost">Cancelar</span>'
        '<span class="btn danger">Remover</span>'
        '<span class="btn icon">♡</span>'
        "</div>"
    )


def badges():
    return (
        '<div class="buttons">'
        '<span class="badge lossless">Lossless</span>'
        '<span class="badge hires">Hi-Res</span>'
        '<span class="badge master">Max</span>'
        '<span class="badge bitperfect">Bit-perfect</span>'
        "</div>"
    )


TRACKS = [
    ("1", "Black Water", "Talune Sessions", "4:12", False),
    ("2", "Night Drive", "Talune Sessions", "3:48", True),
    ("3", "Cyan Lines", "Talune Sessions", "5:03", False),
]


def tracks():
    rows = []
    for index, title, artist, duration, playing in TRACKS:
        classes = "track playing" if playing else "track"
        rows.append(
            '<div class="'
            + classes
            + '"><span class="index">'
            + index
            + '</span><span class="mini-art"></span><span><span class="title">'
            + html.escape(title)
            + '</span><br><span class="sub">'
            + html.escape(artist)
            + '</span></span><span class="time">'
            + duration
            + "</span></div>"
        )
    return "".join(rows)


def album_cards(count=4):
    cards = []
    names = ["Blue Hours", "Static Bloom", "After Rain", "Low Tide"]
    for name in names[:count]:
        cards.append(
            '<div class="album-card"><div class="art">♪</div><div class="name">'
            + html.escape(name)
            + '</div><div class="artist">Talune</div></div>'
        )
    return "".join(cards)


def rail():
    items = [("Início", "⌂", True), ("Busca", "⌕", False), ("Biblioteca", "▤", False), ("Favoritos", "♡", False)]
    rows = []
    for label, glyph, active in items:
        rows.append(
            '<div class="nav-item'
            + (" active" if active else "")
            + '"><span class="glyph">'
            + glyph
            + "</span>"
            + label
            + "</div>"
        )
    return "".join(rows)


def player_bar():
    return (
        '<div class="player-bar">'
        '<div class="player-left"><span class="art"></span><span><span class="tt">Night Drive</span><br><span class="aa">Talune Sessions</span></span></div>'
        '<div class="player-center"><div class="controls"><span class="ctl">⏮</span><span class="ctl play">▶</span><span class="ctl">⏭</span></div>'
        '<div class="progress"><span>1:34</span><span class="track-line"><span></span></span><span>3:48</span></div></div>'
        '<div class="player-right"><span class="badge bitperfect">Bit-perfect</span><span class="badge lossless">24/96</span></div>'
        "</div>"
    )


def desktop_frame():
    body = (
        '<div class="frame desktop"><div class="chrome"><i></i><i></i><i></i><span class="title">Talune</span></div>'
        '<div class="demo-shell"><div class="demo-rail">'
        '<div class="demo-brand"><span class="mark">T</span><span><strong>Talune</strong><small>lossless player</small></span></div>'
        + rail()
        + '</div><div class="demo-main"><div class="demo-topbar"><h3>Início</h3><span class="badge lossless">Lossless</span></div>'
        '<div class="demo-content"><div class="cards">'
        + album_cards()
        + "</div>"
        + tracks()
        + "</div></div></div>"
        + player_bar()
        + "</div>"
    )
    return body


def mobile_frame():
    body = (
        '<div class="frame mobile"><div class="chrome"><i></i><i></i><i></i><span class="title">Talune mobile</span></div>'
        '<div class="mobile-shell"><div class="mobile-header"><strong>Início</strong><span class="badge master">Max</span></div>'
        '<div class="mobile-content"><div class="mobile-cards">'
        + album_cards(2)
        + "</div>"
        '<div class="mini-player"><span class="art"></span><span><span class="tt">Night Drive</span><br><span class="aa">Talune Sessions</span></span>'
        '<span class="mini-line"><span></span></span></div>'
        "</div>"
        '<div class="tabbar"><span class="active"><span class="glyph">⌂</span>Início</span><span><span class="glyph">⌕</span>Busca</span>'
        '<span><span class="glyph">▤</span>Biblioteca</span><span><span class="glyph">♡</span>Favoritos</span><span><span class="glyph">☰</span>Perfil</span></div>'
        "</div></div>"
    )
    return body


def body(tokens, platforms):
    title = "Talune UI Kit"
    meta = tokens["meta"]
    parts = [
        '<div class="page-header"><h1>'
        + title
        + '</h1><p>v'
        + str(meta["version"])
        + " · "
        + html.escape(meta["updated"])
        + " · desktop e mobile</p></div>",
        '<div class="note"><strong>Fonte de verdade:</strong> tokens/talune.tokens.json. Página gerada por generators/preview/build.py. Não edite o HTML.</div>',
        "<section><h2>Cor</h2><p class=\"hint\">Razão de contraste contra o fundo. textMuted só vale sobre background.</p>",
        swatches(tokens),
        "</section>",
        "<section><h2>Tipografia</h2><p class=\"hint\">11 estilos. Valores em px lógicos; mobile ao lado.</p>",
        typography(tokens),
        "</section>",
        "<section><h2>Espaço</h2><p class=\"hint\">Escala fixa, sem valor intermediário.</p>",
        spacing(tokens),
        "</section>",
        "<section><h2>Raio</h2>",
        radius(tokens),
        "</section>",
        "<section><h2>Elevação</h2>",
        elevation(tokens),
        "</section>",
        "<section><h2>Medidas</h2>",
        sizes(tokens),
        "</section>",
        "<section><h2>Plataformas</h2><p class=\"hint\">Só família, controle, foco e mínimo mudam.</p>",
        platform_table(platforms),
        "</section>",
        "<section><h2>Botões e badges</h2>",
        buttons(),
        '<div style="height:16px"></div>',
        badges(),
        "</section>",
        "<section><h2>Desktop</h2><p class=\"hint\">Rail 236 · top bar 56 · player 88 · linha 48.</p>",
        '<div class="frames">' + desktop_frame() + "</div>",
        "</section>",
        "<section><h2>Mobile</h2><p class=\"hint\">Header 56 · mini player 64 · tab bar 56.</p>",
        '<div class="frames">' + mobile_frame() + "</div>",
        "</section>",
    ]
    return "\n".join(parts)


def render(tokens, platforms):
    template = TEMPLATE.read_text(encoding="utf-8")
    css = STYLESHEET.read_text(encoding="utf-8")
    return (
        template.replace("{{TITLE}}", "Talune UI Kit")
        .replace("{{CSS}}", css)
        .replace("{{BODY}}", body(tokens, platforms))
    )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    arguments = parser.parse_args()
    tokens, platforms = load()
    problems, warnings = check(tokens, platforms)
    for warning in warnings:
        print("aviso: " + warning)
    if problems:
        for problem in problems:
            print("erro: " + problem)
        return 1
    print("ok: tokens válidos, contraste mínimo atendido, " + str(len(platforms)) + " plataformas")
    if arguments.check:
        return 0
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(render(tokens, platforms), encoding="utf-8")
    print("gerado: " + str(OUTPUT.relative_to(ROOT)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
