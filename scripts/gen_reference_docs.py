#!/usr/bin/env python3
"""Génère la documentation de référence par crate (Phase 4 du fork ailiance_coder).

Pour chaque crate du workspace `codex-rs/`, produit `docs/reference/<crate>.md` avec :
  - l'en-tête (nom, dossier, type lib/bin, doc de crate `//!`),
  - un tableau par fichier `.rs` : chemin, rôle (doc `//!` du module si présente),
    et interfaces publiques (items `pub` avec leur signature).

Extraction purement syntaxique (regex) — pas de compilation. Réexécutable :
  python3 scripts/gen_reference_docs.py
"""

from __future__ import annotations

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RS = ROOT / "coder-rs"
OUT = ROOT / "docs" / "reference"

# Items publics : `pub fn/struct/enum/trait/type/const/mod/union/use` (exclut pub(crate)).
PUB_RE = re.compile(
    r"^\s*pub\s+(?:(?:unsafe|async|const|default|extern\s+\"[^\"]*\")\s+)*"
    r"(fn|struct|enum|trait|type|const|static|mod|union|use)\s+([A-Za-z_][A-Za-z0-9_]*)"
)
MODULE_DOC_RE = re.compile(r"^\s*//!\s?(.*)$")


def crate_members() -> list[tuple[str, Path]]:
    """Retourne (nom_package, dossier) pour chaque Cargo.toml de membre du workspace."""
    members: list[tuple[str, Path]] = []
    for cargo in sorted(RS.rglob("Cargo.toml")):
        if "target" in cargo.parts:
            continue
        name = None
        in_pkg = False
        for line in cargo.read_text(encoding="utf-8", errors="ignore").splitlines():
            s = line.strip()
            if s.startswith("[package]"):
                in_pkg = True
                continue
            if s.startswith("[") and s != "[package]":
                in_pkg = False
            if in_pkg and s.startswith("name") and "=" in s:
                name = s.split("=", 1)[1].strip().strip('"')
                break
        if name:
            members.append((name, cargo.parent))
    return members


def module_doc(path: Path) -> str:
    """Concatène le bloc de doc `//!` en tête de fichier (rôle du module)."""
    lines: list[str] = []
    for raw in path.read_text(encoding="utf-8", errors="ignore").splitlines():
        if raw.strip() == "" and not lines:
            continue
        m = MODULE_DOC_RE.match(raw)
        if m:
            lines.append(m.group(1).rstrip())
        elif lines:
            break
        elif raw.strip().startswith("//"):
            continue
        else:
            break
    text = " ".join(x for x in lines if x).strip()
    return text


def pub_items(path: Path) -> list[str]:
    """Liste les signatures d'items publics (nom + mot-clé), dédupliquées et ordonnées."""
    items: list[str] = []
    seen: set[str] = set()
    for raw in path.read_text(encoding="utf-8", errors="ignore").splitlines():
        m = PUB_RE.match(raw)
        if not m:
            continue
        kind, ident = m.group(1), m.group(2)
        key = f"{kind} {ident}"
        if key in seen:
            continue
        seen.add(key)
        items.append(f"`{kind} {ident}`")
    return items


def md_escape(text: str) -> str:
    return text.replace("|", "\\|")


def crate_doc(path: Path) -> str:
    entry = path / "src" / "lib.rs"
    kind = "lib"
    if not entry.exists():
        entry = path / "src" / "main.rs"
        kind = "bin"
    role = module_doc(entry) if entry.exists() else ""
    return kind, role


def gen_crate_md(name: str, directory: Path) -> tuple[str, int, int]:
    rel_dir = directory.relative_to(RS)
    kind, crate_role = crate_doc(directory)
    rs_files = sorted(
        p for p in directory.rglob("*.rs") if "target" not in p.parts
    )
    lines = [
        f"# `{name}`",
        "",
        f"> Crate `{kind}` — dossier `coder-rs/{rel_dir}`.",
        "> Documentation de référence générée (Phase 4). Voir l'[index](README.md).",
        "",
    ]
    if crate_role:
        lines += ["**Rôle (doc de crate `//!`)** : " + crate_role, ""]
    lines += [
        f"## Fichiers ({len(rs_files)})",
        "",
        "| Fichier | Rôle (doc `//!`) | Interfaces publiques |",
        "|---|---|---|",
    ]
    n_pub = 0
    for f in rs_files:
        rel = f.relative_to(directory)
        is_test = f.name.endswith("_tests.rs") or "tests" in rel.parts
        role = module_doc(f)
        if is_test and not role:
            role = "_tests_"
        items = [] if is_test else pub_items(f)
        n_pub += len(items)
        # Limiter l'affichage des interfaces à 25 items par fichier pour la lisibilité.
        shown = items[:25]
        more = f" … (+{len(items) - 25})" if len(items) > 25 else ""
        iface = ", ".join(shown) + more if shown else ("—" if is_test else "—")
        lines.append(
            f"| `{md_escape(str(rel))}` | {md_escape(role) or '—'} | {md_escape(iface)} |"
        )
    lines.append("")
    return "\n".join(lines), len(rs_files), n_pub


# Familles de crates (ordre = ordre d'affichage). Chaque entrée : (titre, [motifs]).
# Un crate est rangé dans la première famille dont un motif est sous-chaîne du dossier.
FAMILIES = [
    ("Pivots (cœur & points d'entrée)", ["core", "cli", "tui", "exec", "protocol", "coder-api", "coder-client"]),
    ("Serveur d'application & intégrations", ["app-server", "coder-mcp", "mcp-server", "rmcp-client", "code-mode", "connectors", "stdio-to-uds", "uds"]),
    ("Fournisseurs de modèles", ["model-provider", "models-manager", "ollama", "lmstudio", "chatgpt", "backend-client", "responses-api-proxy", "coder-backend-openapi-models"]),
    ("Sécurité & exécution sandboxée", ["sandboxing", "linux-sandbox", "bwrap", "windows-sandbox", "execpolicy", "exec-server", "shell-command", "shell-escalation", "process-hardening", "network-proxy", "secrets", "keyring-store"]),
    ("État, mémoire & sessions", ["state", "thread-store", "thread-manager", "message-history", "rollout", "memories", "context-fragments"]),
    ("Agents, skills & extensions", ["agent-graph-store", "agent-identity", "skills", "prompts", "collaboration-mode-templates", "ext/", "core-plugins", "plugin", "hooks", "feedback"]),
    ("Cloud & tâches distantes", ["cloud-tasks", "cloud-config", "external-agent", "aws-auth"]),
    ("Auth, fichiers & Git", ["login", "apply-patch", "file-search", "file-system", "file-watcher", "git-utils"]),
    ("Observabilité & divers", ["analytics", "otel", "features", "install-context", "realtime-webrtc", "response-debug-context", "terminal-detection", "v8-poc"]),
    ("Utilitaires", ["utils/", "async-utils", "ansi-escape", "arg0", "test-binary-support", "experimental-api-macros"]),
]


def family_of(rel_dir: str) -> int:
    """Range un crate par famille via correspondance par segment de chemin.

    Un motif `p` correspond si : `rel_dir` commence par `p` (motifs en `/`), ou si
    un segment du chemin égale `p`, commence par `p-`, ou finit par `-p`.
    Évite les faux positifs de sous-chaîne (ex. `cli` ne matche pas `client`).
    """
    segs = rel_dir.split("/")
    for i, (_title, patterns) in enumerate(FAMILIES):
        for p in patterns:
            if p.endswith("/"):
                if rel_dir.startswith(p):
                    return i
                continue
            for seg in segs:
                if seg == p or seg.startswith(p + "-") or seg.endswith("-" + p):
                    return i
    return len(FAMILIES)  # « Autres »


def gen_index(stats: list[tuple[str, str, int, int]]) -> str:
    total_files = sum(s[2] for s in stats)
    total_pub = sum(s[3] for s in stats)
    buckets: dict[int, list[tuple[str, str, int, int]]] = {}
    for s in stats:
        buckets.setdefault(family_of(s[1]), []).append(s)
    lines = [
        "# Référence — rôle des crates et fichiers",
        "",
        "> Documentation de référence du projet (fork `ailiance_coder`, ex-Codex).",
        "> **Mode Reference** (Diátaxis). Générée par `scripts/gen_reference_docs.py`.",
        "> Pour l'API modèle, voir [model-api.md](model-api.md) ; pour le renommage des",
        "> crates, voir [crate-rename-map.md](crate-rename-map.md) ; pour l'architecture",
        "> d'ensemble, voir [../architecture-analyse.md](../architecture-analyse.md).",
        "",
        f"**{len(stats)} crates · {total_files} fichiers `.rs` · {total_pub} interfaces publiques recensées.**",
        "",
        "Chaque crate dispose d'une page `docs/reference/<crate>.md` listant, par fichier,",
        "son rôle (doc `//!`) et ses interfaces publiques.",
        "",
    ]
    titles = [t for t, _ in FAMILIES] + ["Autres"]
    for i, title in enumerate(titles):
        rows = sorted(buckets.get(i, []))
        if not rows:
            continue
        lines += [f"## {title}", "", "| Crate | Dossier | Fichiers | Interfaces |", "|---|---|---:|---:|"]
        for name, rel, nf, npub in rows:
            lines.append(f"| [`{name}`]({name}.md) | `{rel}` | {nf} | {npub} |")
        lines.append("")
    return "\n".join(lines)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    members = crate_members()
    stats = []
    for name, directory in members:
        md, nf, npub = gen_crate_md(name, directory)
        (OUT / f"{name}.md").write_text(md, encoding="utf-8")
        stats.append((name, str(directory.relative_to(RS)), nf, npub))
    (OUT / "README.md").write_text(gen_index(stats), encoding="utf-8")
    print(f"Généré {len(stats)} docs de crate + README.md dans docs/reference/")
    total_files = sum(s[2] for s in stats)
    total_pub = sum(s[3] for s in stats)
    print(f"Total : {total_files} fichiers .rs, {total_pub} interfaces publiques recensées")


if __name__ == "__main__":
    main()
