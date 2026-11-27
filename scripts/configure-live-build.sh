#!/usr/bin/env bash
# Configure a Ubuntu-mode live-build tree from the checked-in package manifest.
set -Eeuo pipefail

if ! command -v lb >/dev/null 2>&1; then
  echo "live-build (lb) is required. Run: bash scripts/bootstrap-build-host.sh" >&2
  exit 127
fi

lb config noauto \
  --mode ubuntu \
  --distribution resolute \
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
  --iso-volume "ACERIS_OS_0_1" \
  --bootappend-live "boot=casper locale=pt_BR.UTF-8 keyboard-configuration/layoutcode=br keyboard-configuration/modelcode=abnt2 quiet splash" \
  "$@"
