import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TOKENS = ROOT / "tokens" / "talune.tokens.json"
PLATFORM = ROOT / "tokens" / "platform"

HEX = re.compile(r"^#([0-9a-fA-F]{6}|[0-9a-fA-F]{8})$")

REQUIRED = {
    "color": ["background", "surface", "surfaceRaised", "surfaceOverlay",
              "textPrimary", "textSecondary", "textMuted", "border",
              "accent", "accentBright", "accentPressed", "focus", "danger",
              "glass", "qualityLossless", "qualityHiRes", "qualityMaster",
              "qualityLow", "nowPlayingTint", "lyricsInactive"],
    "type": ["displayFont", "bodyFont", "fallback", "sizeDisplay",
             "sizeTitle", "sizeHeading", "sizeBody", "sizeCaption",
             "sizeMicro", "weightRegular", "weightMedium", "weightDemi",
             "weightBold", "trackingLabel", "lineHeightBody",
             "lineHeightDisplay"],
    "space": ["xs", "sm", "md", "lg", "xl", "xxl", "xxxl", "page", "gap"],
    "radius": ["art", "sm", "md", "lg", "pill"],
    "size": ["artistHero", "collectionHero", "queueHeader", "lyricsPanel",
             "contextMenu", "visualizer"],
    "motion": ["fast", "base", "slow", "cover", "tint", "backdrop",
               "easingStandard", "easingExit"],
}


def channel(c):
    c /= 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def luminance(rgb):
    r, g, b = (channel(v) for v in rgb)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def parse_hex(value):
    value = value.lstrip("#")
    if len(value) == 8:
        value = value[2:]
    return tuple(int(value[i:i + 2], 16) for i in (0, 2, 4))


def contrast(fg, bg):
    lf, lb = luminance(parse_hex(fg)), luminance(parse_hex(bg))
    hi, lo = max(lf, lb), min(lf, lb)
    return (hi + 0.05) / (lo + 0.05)


def main():
    errors = []
    warnings = []
    data = json.loads(TOKENS.read_text(encoding="utf-8"))
    for group, keys in REQUIRED.items():
        if group not in data:
            errors.append(f"grupo ausente: {group}")
            continue
        for key in keys:
            if key not in data[group]:
                errors.append(f"token ausente: {group}.{key}")
    for key, value in data.get("color", {}).items():
        if not isinstance(value, str) or not HEX.match(value):
            errors.append(f"cor invalida: color.{key} = {value!r}")
    for group in ("space", "radius", "size"):
        for key, value in data.get(group, {}).items():
            if not isinstance(value, int) or value < 0:
                errors.append(f"tamanho invalido: {group}.{key} = {value!r}")
    bg = data["color"]["background"]
    for key in ("textPrimary", "textSecondary", "textMuted"):
        ratio = contrast(data["color"][key], bg)
        if ratio < 4.5:
            errors.append(f"contraste {key}/background = {ratio:.2f} < 4.5")
    surface = data["color"]["surface"]
    for key in ("textPrimary", "textSecondary", "textMuted"):
        ratio = contrast(data["color"][key], surface)
        if ratio < 4.5:
            warnings.append(f"contraste {key}/surface = {ratio:.2f} < 4.5 (decisao aberta)")
    base_version = data.get("meta", {}).get("version")
    flat_platform_keys = {
        "platform", "family", "displayFamily", "monoFamily", "controlHeight",
        "focusRing", "minWidth", "minHeight", "tabBar", "notes",
    }
    for override in sorted(PLATFORM.glob("*.json")):
        extra = json.loads(override.read_text(encoding="utf-8"))
        base = extra.get("meta", {}).get("base")
        if base is not None and base != base_version:
            errors.append(f"{override.name}: base diverge de meta.version {base_version}")
        for group, values in extra.items():
            if group == "meta" or group in flat_platform_keys:
                continue
            if group not in data:
                errors.append(f"{override.name}: grupo desconhecido {group}")
                continue
            if not isinstance(values, dict):
                continue
            for key in values:
                if key not in data[group]:
                    errors.append(f"{override.name}: override de token inexistente {group}.{key}")
    for line in warnings:
        print(f"aviso: {line}")
    if errors:
        for line in errors:
            print(f"erro: {line}")
        return 1
    print(f"tokens ok: {TOKENS.name} meta {base_version}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
