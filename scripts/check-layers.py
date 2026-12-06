#!/usr/bin/env python3
"""Trava as arestas do workspace (R1-R8 do ADR 0005).

protocol, engine-pipe e audio-* agora sao deps externas git por tag; a
checagem continua por nome de crate, entao as arestas proibidas valem
para deps externas e internas. O workspace local tem so taluned-win e
talune-client.
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
METADATA = ROOT / "Cargo.toml"

DOMAIN = {"talune-api", "talune-player", "talune-library", "talune-playback"}
DOMAIN_DEPENDENTS = DOMAIN | {"talune-cli", "talune-engine-dispatch", "taluned-win"}

AUDIO = {
    "talune-audio-interface",
    "talune-audio-linux",
    "talune-audio-linux-secret",
    "talune-audio-session",
    "talune-audio-sidecar",
    "talune-audio-secret",
    "talune-audio-apple",
    "talune-audio-secret-apple",
}
AUDIO_DEPENDENTS = AUDIO | {"taluned-win"}

WINDOWS_OBJC_ALLOWED = AUDIO | {"talune-client", "taluned-win"}
SRC_TAURI_INTERNAL_ALLOWED = {"talune-protocol", "talune-engine-pipe", "taluned-win"}


def fail(message: str) -> None:
    print(f"ERRO: {message}", file=sys.stderr)
    sys.exit(1)


def workspace_packages() -> dict[str, dict]:
    output = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--manifest-path", str(METADATA)],
        cwd=ROOT,
        text=True,
    )
    metadata = json.loads(output)
    packages = {
        package["name"]: package
        for package in metadata["packages"]
        if package.get("source") is None
    }
    return packages


def direct_dependencies(package: dict) -> set[str]:
    return {dependency["name"] for dependency in package["dependencies"]}


def main() -> None:
    packages = workspace_packages()
    if not packages:
        fail("nenhum pacote de workspace encontrado")

    internal = set(packages)
    for name, package in packages.items():
        dependencies = direct_dependencies(package) & internal

        if name == "talune-client":
            extra = dependencies - SRC_TAURI_INTERNAL_ALLOWED
            if extra:
                fail(f"talune-client depende de {sorted(extra)}; só protocol, engine-pipe e root")

        for dependency in dependencies & DOMAIN:
            if name not in DOMAIN_DEPENDENTS:
                fail(f"{name} depende do domínio {dependency}; aresta proibida")

        for dependency in dependencies & AUDIO:
            if name not in AUDIO_DEPENDENTS:
                fail(f"{name} depende do áudio {dependency}; aresta proibida")

        for dependency in dependencies:
            if (dependency == "windows" or dependency.startswith("objc2-")) and name not in WINDOWS_OBJC_ALLOWED:
                fail(f"{name} depende de {dependency}; só áudio, root e src-tauri")

    print(f"grafo de camadas ok: {len(packages)} pacotes do workspace")


if __name__ == "__main__":
    main()
