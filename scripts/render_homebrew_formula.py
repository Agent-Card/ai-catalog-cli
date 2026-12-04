#!/usr/bin/env python3
# Copyright AI-Catalog Contributors (https://github.com/Agent-Card/ai-catalog-cli)
# Copyright AGNTCY Contributors (https://github.com/agntcy)
# SPDX-License-Identifier: Apache-2.0

from __future__ import annotations

import argparse
import hashlib
import re
import textwrap
import tomllib
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "Cargo.toml"
FORMULA_DIR = ROOT / "Formula"

TAG_PATTERN = re.compile(r"^v(?P<version>[0-9A-Za-z.+-]+)$")
MINOR_PATTERN = re.compile(r"^(?P<major>[0-9]+)\.(?P<minor>[0-9]+)\.")
BINARY_NAME = "ai-catalog"
FORMULA_NAME = "ai-catalog"
CLASS_NAME = "AiCatalog"
USER_AGENT = "ai-catalog-cli-release-automation"

# Homebrew on_<os>/on_<cpu> block to release archive name. The gnu Linux
# archives are used rather than musl: Homebrew targets glibc distributions.
ARCHIVES = {
    "macos": {"arm": "darwin-arm64", "intel": "darwin-amd64"},
    "linux": {"arm": "linux-arm64-gnu", "intel": "linux-amd64-gnu"},
}

HEADER = textwrap.dedent(
    """\
    # Copyright AI-Catalog Contributors (https://github.com/Agent-Card/ai-catalog-cli)
    # Copyright AGNTCY Contributors (https://github.com/agntcy)
    # SPDX-License-Identifier: Apache-2.0

    """
)
VERSIONED_HEADER = textwrap.dedent(
    """\
    # Copyright AI-Catalog Contributors (https://github.com/Agent-Card/ai-catalog-cli)
    # SPDX-License-Identifier: Apache-2.0

    """
)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Render the Homebrew formula for a released CLI tag."
    )
    parser.add_argument("--tag", required=True, help="Release tag, e.g. v0.2.2")
    parser.add_argument(
        "--versioned",
        action="store_true",
        help="Render the versioned formula ai-catalog@<major>.<minor> instead.",
    )
    parser.add_argument(
        "--output",
        type=Path,
        help="Formula output path (default: Formula/<formula name>.rb).",
    )
    return parser.parse_args()


def parse_version(tag: str) -> str:
    match = TAG_PATTERN.match(tag)
    if not match:
        raise SystemExit(f"expected {TAG_PATTERN.pattern} tag, got: {tag}")
    return match.group("version")


def version_key(version: str) -> tuple[int, ...] | None:
    match = re.match(r"^([0-9]+)\.([0-9]+)\.([0-9]+)", version)
    return tuple(int(part) for part in match.groups()) if match else None


def existing_version(path: Path) -> str | None:
    if not path.exists():
        return None
    match = re.search(r'^\s*version "([^"]+)"', path.read_text(encoding="utf-8"), re.M)
    return match.group(1) if match else None


def formula_names(version: str, versioned: bool) -> tuple[str, str]:
    """Return the formula file name and Ruby class name."""
    if not versioned:
        return FORMULA_NAME, CLASS_NAME
    match = MINOR_PATTERN.match(version)
    if not match:
        raise SystemExit(f"cannot derive a major.minor from version: {version}")
    major, minor = match.group("major", "minor")
    return f"{FORMULA_NAME}@{major}.{minor}", f"{CLASS_NAME}AT{major}{minor}"


def fetch(url: str) -> urllib.request.addinfourl:
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    return urllib.request.urlopen(request, timeout=60)


def hash_archive(url: str) -> str:
    digest = hashlib.sha256()
    with fetch(url) as response:
        while chunk := response.read(1024 * 1024):
            digest.update(chunk)
    return digest.hexdigest()


def archive_sha256(base_url: str, archive: str) -> str:
    """Prefer the digest the release published over re-hashing the archive."""
    try:
        with fetch(f"{base_url}/{BINARY_NAME}-{archive}.sha256") as response:
            fields = response.read().decode("utf-8").split()
        if fields:
            return fields[0]
    except OSError:
        pass
    return hash_archive(f"{base_url}/{BINARY_NAME}-{archive}.tar.gz")


def ruby_string(value: str) -> str:
    return value.replace("\\", "\\\\").replace('"', '\\"')


def arch_blocks(base_url: str, targets: dict[str, str]) -> str:
    blocks = []
    for cpu, archive in targets.items():
        url = f"{base_url}/{BINARY_NAME}-{archive}.tar.gz"
        blocks.append(
            f"    on_{cpu} do\n"
            f'      url "{ruby_string(url)}"\n'
            f'      sha256 "{archive_sha256(base_url, archive)}"\n'
            f"    end"
        )
    return "\n\n".join(blocks)


def render_formula(tag: str, versioned: bool = False) -> str:
    version = parse_version(tag)
    _, class_name = formula_names(version, versioned)

    with MANIFEST.open("rb") as handle:
        package = tomllib.load(handle)["package"]

    homepage = package["repository"].rstrip("/")
    base_url = f"{homepage}/releases/download/{tag}"
    git_url = homepage if homepage.endswith(".git") else f"{homepage}.git"

    trailer = (
        "keg_only :versioned_formula"
        if versioned
        else f'head "{ruby_string(git_url)}", branch: "main"'
    )

    body = textwrap.dedent(
        f"""\
        class {class_name} < Formula
          desc "{ruby_string(package["description"])}"
          homepage "{ruby_string(homepage)}"
          version "{version}"
          license "{ruby_string(package["license"])}"
          __TRAILER__

        __MACOS__

        __LINUX__

          def install
            bin.install "{BINARY_NAME}"
          end

          test do
            assert_match "{BINARY_NAME}", shell_output("#{{bin}}/{BINARY_NAME} --help")
          end
        end
        """
    )

    body = body.replace("__TRAILER__", trailer)

    for placeholder, os_name in (("__MACOS__", "macos"), ("__LINUX__", "linux")):
        blocks = arch_blocks(base_url, ARCHIVES[os_name])
        body = body.replace(placeholder, f"  on_{os_name} do\n{blocks}\n  end")

    return f"{VERSIONED_HEADER if versioned else HEADER}{body}"


def main() -> int:
    args = parse_args()
    name, _ = formula_names(parse_version(args.tag), args.versioned)
    output = args.output or FORMULA_DIR / f"{name}.rb"

    current = existing_version(output)
    new_key = version_key(parse_version(args.tag))
    current_key = version_key(current) if current else None
    if new_key and current_key and current_key > new_key:
        print(f"{output.name} is already at {current}; leaving it unchanged")
        return 0

    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(render_formula(args.tag, args.versioned), encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
