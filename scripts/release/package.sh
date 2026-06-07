#!/bin/sh

set -eu

# Assemble a standalone ailiance_coder release tarball with the canonical layout
# consumed by scripts/install/install.sh and the install-context runtime:
#
#   bin/ailiance_coder        main binary
#   coder-path/rg             ripgrep helper
#   coder-resources/bwrap     bubblewrap (Linux targets only)
#   coder-package.json        layout marker / manifest
#
# Produces $OUT_DIR/ailiance-coder-$TARGET.tar.gz and appends its SHA-256 to
# $OUT_DIR/ailiance-coder_SHA256SUMS (sha256sum format: "<hash>  <filename>").
#
# CI supplies a real cross-compiled binary and per-target rg/bwrap; this script
# only assembles them, so it stays verifiable in isolation.

usage() {
  cat <<EOF
Usage: package.sh --target T --version V --bin PATH --rg PATH --out DIR [--bwrap PATH]

  --target   Rust target triple (e.g. x86_64-unknown-linux-musl)
  --version  Release version (e.g. 0.1.0), embedded in the manifest
  --bin      Path to the built ailiance_coder binary
  --rg       Path to the ripgrep (rg) binary to bundle
  --out      Output directory for the tarball and SHA256SUMS
  --bwrap    Path to the bubblewrap (bwrap) binary; REQUIRED for *linux* targets
EOF
}

TARGET=""
VERSION=""
BIN=""
RG=""
OUT_DIR=""
BWRAP=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    --target) TARGET="${2:?--target requires a value}"; shift 2 ;;
    --version) VERSION="${2:?--version requires a value}"; shift 2 ;;
    --bin) BIN="${2:?--bin requires a value}"; shift 2 ;;
    --rg) RG="${2:?--rg requires a value}"; shift 2 ;;
    --out) OUT_DIR="${2:?--out requires a value}"; shift 2 ;;
    --bwrap) BWRAP="${2:?--bwrap requires a value}"; shift 2 ;;
    -h | --help) usage; exit 0 ;;
    *) echo "Unknown argument: $1" >&2; usage >&2; exit 1 ;;
  esac
done

for required in TARGET VERSION BIN RG OUT_DIR; do
  eval "value=\${$required}"
  if [ -z "$value" ]; then
    echo "Missing required --$(printf '%s' "$required" | tr '[:upper:]' '[:lower:]')." >&2
    usage >&2
    exit 1
  fi
done

if [ ! -f "$BIN" ]; then
  echo "Binary not found: $BIN" >&2
  exit 1
fi
if [ ! -f "$RG" ]; then
  echo "rg not found: $RG" >&2
  exit 1
fi

is_linux_target=false
case "$TARGET" in
  *linux*) is_linux_target=true ;;
esac

if [ "$is_linux_target" = true ]; then
  if [ -z "$BWRAP" ] || [ ! -f "$BWRAP" ]; then
    echo "Linux target $TARGET requires --bwrap pointing to a bwrap binary." >&2
    exit 1
  fi
fi

command -v tar >/dev/null 2>&1 || { echo "tar is required." >&2; exit 1; }
command -v sha256sum >/dev/null 2>&1 || { echo "sha256sum is required." >&2; exit 1; }

mkdir -p "$OUT_DIR"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT INT TERM

mkdir -p "$stage/bin" "$stage/coder-path"
cp "$BIN" "$stage/bin/ailiance_coder"
chmod 0755 "$stage/bin/ailiance_coder"
cp "$RG" "$stage/coder-path/rg"
chmod 0755 "$stage/coder-path/rg"

if [ "$is_linux_target" = true ]; then
  mkdir -p "$stage/coder-resources"
  cp "$BWRAP" "$stage/coder-resources/bwrap"
  chmod 0755 "$stage/coder-resources/bwrap"
fi

cat >"$stage/coder-package.json" <<EOF
{
  "name": "ailiance_coder",
  "version": "$VERSION",
  "target": "$TARGET"
}
EOF

archive_name="ailiance-coder-$TARGET.tar.gz"
archive_path="$OUT_DIR/$archive_name"

# Archive the whole staging tree; install.sh extracts it with `-C <release_dir>`
# and finds bin/, coder-path/, coder-resources/ (Linux), and coder-package.json
# at the root. Reproducibility hardening (mtime clamp) is left to CI.
tar -czf "$archive_path" -C "$stage" .

(cd "$OUT_DIR" && sha256sum "$archive_name" >>"ailiance-coder_SHA256SUMS")

echo "Packaged $archive_path"
