import html
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOKENS = ROOT / "tokens" / "talune.tokens.json"
KIT = ROOT / "docs" / "kit"
OUT = KIT / "preview" / "index.html"

COMPONENTS = [
    ("track-row", "Track row"),
    ("tabs", "Tabs"),
    ("queue", "Queue"),
    ("artist-header", "Artist header"),
    ("collection-header", "Collection header"),
    ("lyrics-panel", "Lyrics panel"),
    ("credits-panel", "Credits panel"),
    ("context-menu", "Context menu"),
    ("sidebar-item", "Sidebar item"),
    ("collection-menu", "Collection menu"),
    ("playlist-row", "Playlist row"),
    ("home-tabs", "Home tabs"),
    ("explore-section", "Explore section"),
    ("entity-header", "Entity header"),
    ("player-bar", "Player bar"),
    ("equalizer", "Equalizer"),
    ("visualizer", "Visualizer"),
    ("overlay", "Overlay"),
    ("search-results", "Search results"),
]


def swatches(colors):
    parts = []
    for key in sorted(colors):
        value = html.escape(colors[key])
        parts.append(
            f'<div class="sw"><i style="background:{value}"></i>'
            f"<b>{html.escape(key)}</b><span>{value}</span></div>"
        )
    return "\n".join(parts)


def rows(mapping, suffix=""):
    parts = []
    for key in sorted(mapping):
        parts.append(
            f"<tr><td>{html.escape(key)}</td>"
            f"<td>{html.escape(str(mapping[key]))}{suffix}</td></tr>"
        )
    return "\n".join(parts)


def links():
    parts = []
    for slug, label in COMPONENTS:
        target = f"../components/{slug}.md"
        parts.append(f'<li><a href="{target}">{html.escape(label)}</a></li>')
    return "\n".join(parts)


def main():
    data = json.loads(TOKENS.read_text(encoding="utf-8"))
    version = data.get("meta", {}).get("version", "?")
    page = f"""<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Talune Design — preview {html.escape(str(version))}</title>
<style>
:root {{ color-scheme: dark; }}
body {{ background: #000; color: #fff; font-family: Inter, sans-serif; margin: 0; padding: 20px; }}
h1, h2 {{ letter-spacing: -0.03em; }}
.grid {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 12px; }}
.sw i {{ display: block; height: 48px; border-radius: 8px; border: 1px solid #ffffff14; }}
.sw b {{ display: block; margin-top: 8px; font-size: 14px; }}
.sw span {{ color: #afafb6; font-size: 12px; }}
table {{ border-collapse: collapse; margin-bottom: 24px; }}
td, th {{ border: 1px solid #ffffff14; padding: 6px 12px; font-size: 14px; text-align: left; }}
th {{ color: #afafb6; font-weight: 500; }}
a {{ color: #33ffee; }}
ul {{ columns: 2; }}
</style>
</head>
<body>
<h1>Talune Design — {html.escape(str(version))}</h1>
<h2>Cor</h2>
<div class="grid">
{swatches(data["color"])}
</div>
<h2>Espaço e raio (px)</h2>
<table><tr><th>token</th><th>valor</th></tr>
{rows({**data["space"], **data["radius"]})}
</table>
<h2>Tamanhos de layout (px)</h2>
<table><tr><th>token</th><th>valor</th></tr>
{rows(data["size"])}
</table>
<h2>Tipografia</h2>
<table><tr><th>token</th><th>valor</th></tr>
{rows(data["type"])}
</table>
<h2>Componentes</h2>
<ul>
{links()}
</ul>
</body>
</html>
"""
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(page, encoding="utf-8")
    print(f"preview em {OUT}")


if __name__ == "__main__":
    main()
