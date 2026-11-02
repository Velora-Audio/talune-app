import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOKENS = ROOT / "tokens" / "talune.tokens.json"
COLOR_PATTERN = re.compile(r"^#[0-9A-Fa-f]{6}([0-9A-Fa-f]{2})?$")


def load_tokens():
    with TOKENS.open(encoding="utf-8") as handle:
        return json.load(handle)


def luminance(value):
    digits = value.lstrip("#")[:6]
    channels = [int(digits[index:index + 2], 16) / 255 for index in (0, 2, 4)]
    linear = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]


def contrast(first, second):
    high, low = sorted((luminance(first), luminance(second)), reverse=True)
    return (high + 0.05) / (low + 0.05)


class TokenTest(unittest.TestCase):
    def setUp(self):
        self.tokens = load_tokens()

    def test_meta_version(self):
        self.assertEqual(self.tokens["meta"]["version"], 3)

    def test_color_format(self):
        for name, value in self.tokens["color"].items():
            with self.subTest(name=name):
                self.assertRegex(value, COLOR_PATTERN)

    def test_type_styles_are_complete(self):
        styles = self.tokens["type"]["styles"]
        self.assertGreaterEqual(len(styles), 11)
        for name, style in styles.items():
            with self.subTest(name=name):
                self.assertIn("size", style)
                self.assertIn("lineHeight", style)
                self.assertIn("weight", style)
                self.assertIn("mobileSize", style)
                self.assertIn("mobileLineHeight", style)

    def test_space_and_radius_are_ordered(self):
        values = [self.tokens["space"][key] for key in ("xs", "sm", "md", "lg", "xl", "xxl", "xxxl", "4xl")]
        self.assertEqual(values, sorted(values))
        radius = [self.tokens["radius"][key] for key in ("none", "sm", "md", "lg", "xl")]
        self.assertEqual(radius, sorted(radius))

    def test_text_contrast_on_background(self):
        background = self.tokens["color"]["background"]
        for name in ("textPrimary", "textSecondary", "textMuted", "qualityLow"):
            with self.subTest(name=name):
                ratio = contrast(self.tokens["color"][name], background)
                self.assertGreaterEqual(ratio, 4.5)

    def test_muted_is_documented_for_background_only(self):
        muted = self.tokens["color"]["textMuted"]
        surface = self.tokens["color"]["surface"]
        self.assertLess(contrast(muted, surface), 4.5)

    def test_breakpoints_are_ordered(self):
        values = [self.tokens["breakpoints"][key] for key in ("compactMax", "mediumMin", "expandedMin", "wideMin")]
        self.assertEqual(values, sorted(values))


if __name__ == "__main__":
    unittest.main()
