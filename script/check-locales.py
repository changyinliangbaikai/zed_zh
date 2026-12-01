"""Verify the English and Simplified Chinese translations used by the editor."""

import pathlib
import re
import tomllib


ROOT = pathlib.Path(__file__).resolve().parents[1]
LOCALES = ROOT / "crates/zed_i18n/locales"
TRANSLATION = re.compile(r'\bt!\(\s*"([\w.\-]+)"')


def flatten(table, prefix=""):
    for name, value in table.items():
        if isinstance(value, dict):
            yield from flatten(value, f"{prefix}{name}.")
        elif name != "_version" or prefix:
            yield prefix + name


def load_catalog(locale):
    keys = set()
    for path in sorted(LOCALES.glob(f"{locale}.toml")) + sorted(
        (LOCALES / locale).glob(f"*.{locale}.toml")
    ):
        with path.open("rb") as source:
            for key in flatten(tomllib.load(source)):
                if key in keys:
                    raise ValueError(f"{path.relative_to(ROOT)} duplicates {key}")
                keys.add(key)
    return keys


def main():
    english = load_catalog("en")
    chinese = load_catalog("zh-CN")
    missing_english = chinese - english
    missing_chinese = english - chinese
    for key in sorted(missing_english):
        print(f"en is missing {key}")
    for key in sorted(missing_chinese):
        print(f"zh-CN is missing {key}")

    references = {}
    for path in (ROOT / "crates").rglob("*.rs"):
        source = re.sub(r"(?m)^[ \t]*//[^\n]*", "", path.read_text(encoding="utf-8"))
        for match in TRANSLATION.finditer(source):
            references.setdefault(match[1], path.relative_to(ROOT))

    undefined = references.keys() - (english | chinese)
    for key in sorted(undefined):
        print(f"{references[key]} uses undefined translation {key}")

    print(f"{len(references)} referenced keys, {len(english)} en, {len(chinese)} zh-CN")
    return bool(missing_english or missing_chinese or undefined)


if __name__ == "__main__":
    raise SystemExit(main())
