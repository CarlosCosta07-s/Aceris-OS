#!/usr/bin/env bash
# Configure a Ubuntu-mode live-build tree from the checked-in package manifest.
# The Ubuntu suite comes from the selected base (build/live/BASE or $ACERIS_BASE).
set -Eeuo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd)"
# shellcheck source=lib/base.sh
source "$SCRIPT_DIR/lib/base.sh"

aceris_load_base "$ROOT_DIR"
aceris_require_buildable_base

if ! command -v lb >/dev/null 2>&1; then
  echo "live-build (lb) is required. Run: bash scripts/bootstrap-build-host.sh" >&2
  exit 127
fi

VOLUME_VERSION="${UBUNTU_VERSION//./_}"

lb config noauto \
  --mode ubuntu \
  --distribution "$UBUNTU_SUITE" \
  --architectures amd64 \
  --binary-images iso-hybrid \
  --bootloader grub \
  --archive-areas "main restricted universe multiverse" \
  --system live \
  --apt-secure true \
  --apt-recommends true \
  --apt-source-archives false \
  --checksums sha256 \
  --iso-application "Aceris OS Live" \
  --iso-publisher "Aceris OS Project" \
  --iso-volume "ACERIS_OS_U${VOLUME_VERSION}" \
  --bootappend-live "boot=casper locale=pt_BR.UTF-8 keyboard-configuration/layoutcode=br keyboard-configuration/modelcode=abnt2 quiet splash" \
  "$@"
