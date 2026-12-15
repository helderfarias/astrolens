"""Generate an offline inventory for both release platforms, using locked crate sources."""

import json
import subprocess
from collections import defaultdict
from pathlib import Path


def license_files(package):
    root = Path(package["manifest_path"]).parent
    for path in sorted(root.iterdir()):
        if path.is_file() and path.name.lower().startswith(
            ("license", "licence", "copying", "notice", "copyright", "authors")
        ):
            yield path.read_text(encoding="utf-8-sig")


def sources(package):
    name = package["name"]
    version = package["version"]
    url = f"https://static.crates.io/crates/{name}/{name}-{version}.crate"

    return f"- [{name} {version}]({url})"


def render(report):
    groups = defaultdict(set)
    covered = set()
    mpl = set()

    for license in report["licenses"]:
        for entry in license["used_by"]:
            package = entry["crate"]
            if not package["source"]:
                continue

            link = sources(package)
            covered.add(package["id"])
            if license["id"] == "MPL-2.0":
                mpl.add(link)

            files = list(license_files(package))
            text = license["text"]
            if "<year>" in text:
                if files:
                    text = ""
                elif license["id"] == "MIT" and package["authors"]:
                    # Retain the published authors without inventing a copyright year.
                    text = text.replace("Copyright (c) <year> <copyright holders>",
                                        "Authors: " + ", ".join(package["authors"]))
                else:
                    raise ValueError(f"Missing attribution for {link}")

            # Supplemental upstream notices for crates published without a license file.
            filename = f"{package['name']}-{package['version']}.txt"
            extra = Path(__file__).parent / "attributions" / filename
            if extra.exists():
                files.append(extra.read_text(encoding="utf-8"))

            for body in [text, *files]:
                if body.strip():
                    normalized = "\n".join(line.rstrip() for line in body.strip().splitlines())
                    groups[normalized].add(link)

    expected = {c["package"]["id"] for c in report["crates"] if c["package"]["source"]}
    if not expected or expected != covered:
        raise ValueError(f"Missing licenses: {expected - covered}")

    lines = [
        "# AstroLens — avisos de terceiros", "",
        "A licença MIT do AstroLens se aplica ao código próprio. As dependências",
        "mantêm suas licenças. Os links apontam para os arquivos de código-fonte",
        "das versões utilizadas no macOS ARM64 e Windows x64. Alguns componentes",
        "oferecem alternativas de licença ou incluem avisos complementares.",
        "As licenças das bibliotecas nativas acompanham os pacotes de cada plataforma.",
        "", "## MPL-2.0", "",
        "Código-fonte integral dos componentes MPL-2.0, distribuídos sem modificações:",
        "", *sorted(mpl), "", "## Licenças e atribuições", "",
    ]
    for index, (body, links) in enumerate(sorted(groups.items()), 1):
        lines.extend([f"### {index}", "", *sorted(links), "", "~~~~~~", body, "~~~~~~", ""])

    return "\n".join(lines)


if __name__ == "__main__":
    report = subprocess.check_output(
        ["cargo", "about", "generate", "--frozen", "--format", "json"]
    )
    Path("THIRD_PARTY_NOTICES.md").write_bytes(render(json.loads(report)).encode())
