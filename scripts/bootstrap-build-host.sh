#!/usr/bin/env bash
# Install the host-side tools needed to build an Aceris OS Live ISO.
set -Eeuo pipefail

if [[ "$(uname -m)" != "x86_64" ]]; then
  echo "The first Aceris OS image targets amd64; build on an x86_64 host." >&2
  exit 1
fi

if [[ ! -r /etc/os-release ]] || ! grep -q '^ID=ubuntu$' /etc/os-release; then
  echo "Use an Ubuntu 26.04 build host for this first prototype." >&2
  exit 1
fi

if [[ "${EUID}" -ne 0 ]]; then
  if ! command -v sudo >/dev/null 2>&1; then
    echo "Run as root or install sudo." >&2
    exit 1
  fi
  exec sudo -- bash "$0" "$@"
fi

export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y --no-install-recommends \
  live-build \
  debootstrap \
  xorriso \
  squashfs-tools \
  grub-pc-bin \
  grub-efi-amd64-bin \
  mtools \
  dosfstools \
  rsync \
  cargo \
  rustc \
  rustfmt \
  ca-certificates
