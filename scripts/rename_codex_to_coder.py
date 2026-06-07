#!/usr/bin/env python3
"""Rename cohérent du fork : codex -> coder (code) / ailiance_coder (marque).

Applique, dans un ORDRE précis, les règles de remplacement sur tous les fichiers
`.rs` et `.toml` de `codex-rs/`, puis renomme les fichiers et dossiers concernés.
L'ordre évite que les règles génériques n'écrasent les règles de marque.

Règles (dans l'ordre) :
  1. CHATGPT_CODEX_BASE_URL        -> AILIANCE_CODER_BASE_URL   (avant CODEX_)
  2. `.codex` littéral de chemin   -> `.ailiance_coder`          (précédé de " ou /)
  3. CODEX_  (env/const screaming) -> AILIANCE_CODER_
  4. codex_  (snake)               -> coder_
  5. codex-  (crates/deps/dirs)    -> coder-
  6. Codex   (CamelCase)           -> Coder
  7. codex   (bare: champ, marque) -> coder

NB : `openai -> ailiance` n'est PAS fait ici (préservation du protocole) ; il est
appliqué manuellement aux seules constantes de provider.

Réexécution déconseillée (non idempotent sur la marque). Restauration : backup tgz.
"""

from __future__ import annotations

import re
from pathlib import Path

RS = Path(__file__).resolve().parent.parent / "codex-rs"

# (motif compilé, remplacement) appliqués dans l'ordre.
RULES = [
    (re.compile(r"CHATGPT_CODEX_BASE_URL"), "AILIANCE_CODER_BASE_URL"),
    (re.compile(r'(?<=["/])\.codex\b'), ".ailiance_coder"),
    (re.compile(r"CODEX_"), "AILIANCE_CODER_"),
    (re.compile(r"\bcodex_"), "coder_"),
    (re.compile(r"\bcodex-"), "coder-"),
    (re.compile(r"\bCodex"), "Coder"),
    (re.compile(r"\bcodex\b"), "coder"),
]


def transform(text: str) -> str:
    for pat, repl in RULES:
        text = pat.sub(repl, text)
    return text


def main() -> None:
    files = [
        p
        for p in RS.rglob("*")
        if p.is_file()
        and p.suffix in {".rs", ".toml"}
        and "target" not in p.parts
    ]
    changed = 0
    for p in files:
        src = p.read_text(encoding="utf-8", errors="ignore")
        out = transform(src)
        if out != src:
            p.write_text(out, encoding="utf-8")
            changed += 1
    print(f"Contenu : {changed}/{len(files)} fichiers modifiés")

    # Renommage des fichiers `codex*.rs` -> `coder*.rs`.
    renamed_files = 0
    for p in list(RS.rglob("codex*.rs")):
        if "target" in p.parts:
            continue
        new = p.with_name(p.name.replace("codex", "coder", 1))
        p.rename(new)
        renamed_files += 1
    print(f"Fichiers renommés : {renamed_files}")

    # Renommage des dossiers de crate `codex-*` -> `coder-*` (plus profonds d'abord).
    renamed_dirs = 0
    for d in sorted(
        (p for p in RS.rglob("*codex*") if p.is_dir() and "target" not in p.parts),
        key=lambda p: len(p.parts),
        reverse=True,
    ):
        new = d.with_name(d.name.replace("codex", "coder"))
        if new != d:
            d.rename(new)
            renamed_dirs += 1
    print(f"Dossiers renommés : {renamed_dirs}")


if __name__ == "__main__":
    main()
