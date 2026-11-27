#!/usr/bin/env bash
# Install only a reviewed Aceris OS feature profile.
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE="${1:-}"

[[ -n "$PROFILE" ]] || {
  echo "Usage: sudo bash scripts/install-feature-profile.sh <bluetooth|printing|scanning|media-acceleration|windows-compat|windows-compat-32bit|intel-thermal>" >&2
  exit 2
}

case "$PROFILE" in
  bluetooth|printing|scanning|media-acceleration|windows-compat|windows-compat-32bit|intel-thermal) ;;
  *)
    echo "Unknown feature profile: $PROFILE" >&2
    exit 2
    ;;
esac

PROFILE_DIR="${ACERIS_PROFILE_DIR:-/usr/share/aceris-os/profiles/features}"
if [[ ! -d "$PROFILE_DIR" ]]; then
  PROFILE_DIR="$ROOT_DIR/profiles/features"
fi
PROFILE_FILE="$PROFILE_DIR/$PROFILE.list"
[[ -s "$PROFILE_FILE" ]] || {
  echo "Feature profile is missing: $PROFILE_FILE" >&2
  exit 1
}

if [[ "${EUID}" -ne 0 ]]; then
  if ! command -v sudo >/dev/null 2>&1; then
    echo "Run as root or install sudo." >&2
    exit 1
  fi
  exec sudo -- bash "$0" "$PROFILE"
fi

if [[ "$PROFILE" == "windows-compat-32bit" ]]; then
  if ! dpkg --print-foreign-architectures | grep -qx i386; then
    dpkg --add-architecture i386
    apt-get update
  fi
fi

mapfile -t PACKAGES < <(
  sed 's/#.*//' "$PROFILE_FILE" |
    awk 'NF { print $1 }'
)

if [[ "$PROFILE" == "windows-compat-32bit" ]]; then
  PACKAGES=("wine" "wine32:i386")
fi

if [[ "${#PACKAGES[@]}" -eq 0 ]]; then
  echo "Feature profile is empty: $PROFILE" >&2
  exit 1
fi

export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install --no-install-recommends -y "${PACKAGES[@]}"

printf 'Aceris OS feature profile installed: %s\\n' "$PROFILE"
