import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TOKENS = ROOT / "tokens" / "talune.tokens.json"
OUT = ROOT / "generated"


def load():
    data = json.loads(TOKENS.read_text(encoding="utf-8"))
    for path in sorted((ROOT / "tokens" / "platform").glob("*.json")):
        extra = json.loads(path.read_text(encoding="utf-8"))
        for group, values in extra.items():
            if group == "meta" or group not in data or not isinstance(values, dict):
                continue
            data[group] = {**data[group], **values}
    return data


def color_argb(value):
    value = value.lstrip("#")
    if len(value) == 6:
        return f"#FF{value}"
    return f"#{value[6:8]}{value[0:6]}"


def swift_color(value):
    value = value.lstrip("#")
    if len(value) == 8:
        alpha, value = value[6:8], value[0:6]
    else:
        alpha = "FF"
    r, g, b = (int(value[i:i + 2], 16) / 255.0 for i in (0, 2, 4))
    return f"Color(red: {r:.4f}, green: {g:.4f}, blue: {b:.4f}, opacity: {int(alpha, 16) / 255.0:.4f})"


def kt_color(value):
    value = value.lstrip("#")
    if len(value) == 6:
        value = "FF" + value
    else:
        value = value[6:8] + value[0:6]
    return f"Color(0x{value})"


def pascal(name):
    return name[0].upper() + name[1:]


def write_xaml(data):
    lines = [
        '<ResourceDictionary xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"',
        '                    xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml">',
    ]
    for key in sorted(data["color"]):
        lines.append(f'    <Color x:Key="Talune{pascal(key)}">{color_argb(data["color"][key])}</Color>')
    for group in ("space", "radius", "size"):
        for key in sorted(data[group]):
            lines.append(f'    <x:Double x:Key="Talune{pascal(group)}{pascal(key)}">{data[group][key]}</x:Double>')
    for group in ("type", "motion"):
        for key in sorted(data[group]):
            value = data[group][key]
            lines.append(f'    <x:String x:Key="Talune{pascal(group)}{pascal(key)}">{value}</x:String>')
    lines.append("</ResourceDictionary>")
    (OUT / "Tokens.xaml").write_text("\n".join(lines) + "\n", encoding="utf-8")


def write_swift(data):
    lines = ["import SwiftUI", "", "enum TaluneTokens {"]
    for key in sorted(data["color"]):
        lines.append(f"    static let {key} = {swift_color(data['color'][key])}")
    for group in ("space", "radius", "size"):
        for key in sorted(data[group]):
            lines.append(f"    static let {group}{pascal(key)}: CGFloat = {data[group][key]}")
    for key in sorted(data["type"]):
        value = data["type"][key]
        rendered = f'"{value}"' if isinstance(value, str) else str(value)
        lines.append(f"    static let {key} = {rendered}")
    for key in sorted(data["motion"]):
        value = data["motion"][key]
        rendered = f'"{value}"' if isinstance(value, str) else str(value)
        lines.append(f"    static let {key} = {rendered}")
    lines.append("}")
    (OUT / "Tokens.swift").write_text("\n".join(lines) + "\n", encoding="utf-8")


def write_kt(data):
    lines = [
        "package audio.velora.talune.design",
        "",
        "import androidx.compose.ui.graphics.Color",
        "import androidx.compose.ui.unit.dp",
        "import androidx.compose.ui.unit.sp",
        "",
        "object TaluneTokens {",
    ]
    for key in sorted(data["color"]):
        lines.append(f"    val {key} = {kt_color(data['color'][key])}")
    for group in ("space", "radius", "size"):
        for key in sorted(data[group]):
            lines.append(f"    val {group}{pascal(key)} = {data[group][key]}.dp")
    for key in sorted(data["type"]):
        value = data["type"][key]
        if isinstance(value, (int, float)) and "size" in key.lower():
            lines.append(f"    val {key} = {value}.sp")
        elif isinstance(value, (int, float)):
            lines.append(f"    val {key} = {value}")
        else:
            lines.append(f'    const val {key} = "{value}"')
    for key in sorted(data["motion"]):
        value = data["motion"][key]
        if isinstance(value, (int, float)):
            lines.append(f"    val {key} = {value}")
        else:
            lines.append(f'    const val {key} = "{value}"')
    lines.append("}")
    (OUT / "Tokens.kt").write_text("\n".join(lines) + "\n", encoding="utf-8")


def main():
    OUT.mkdir(exist_ok=True)
    data = load()
    write_xaml(data)
    write_swift(data)
    write_kt(data)
    print(f"artefatos em {OUT}: Tokens.xaml Tokens.swift Tokens.kt")


if __name__ == "__main__":
    main()
