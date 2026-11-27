#!/usr/bin/env bash
# Static and optional archive/build-config validation for the Live image.
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
PACKAGE_LIST="$ROOT_DIR/build/live/config/package-lists/aceris-base.list.chroot"
OS_RELEASE="$ROOT_DIR/build/live/config/includes.chroot/usr/lib/os-release"
DESKTOP_FILE="$ROOT_DIR/build/live/config/includes.chroot/usr/share/applications/aceris-hardware-report.desktop"
CHECK_PACKAGES=false
CHECK_LIVE_BUILD=false

for arg in "$@"; do
  case "$arg" in
    --check-packages) CHECK_PACKAGES=true ;;
    --check-live-build) CHECK_LIVE_BUILD=true ;;
    *)
      echo "Unknown option: $arg" >&2
      echo "Usage: bash scripts/validate-live-config.sh [--check-packages] [--check-live-build]" >&2
      exit 2
      ;;
  esac
done

[[ -s "$PACKAGE_LIST" ]] || { echo "Missing package manifest: $PACKAGE_LIST" >&2; exit 1; }
[[ -s "$OS_RELEASE" ]] || { echo "Missing Aceris OS os-release overlay." >&2; exit 1; }
grep -q '^ID=acerisos$' "$OS_RELEASE"
grep -q '^ID_LIKE="ubuntu debian"$' "$OS_RELEASE"
grep -q '^UBUNTU_CODENAME=resolute

declare -A seen=()
packages=()
while IFS= read -r line || [[ -n "$line" ]]; do
  line="${line%%#*}"
  line="$(xargs <<< "$line")"
  [[ -z "$line" ]] && continue
  if [[ ! "$line" =~ ^[a-z0-9][a-z0-9.+-]*$ ]]; then
    echo "Invalid package name in manifest: $line" >&2
    exit 1
  fi
  if [[ -n "${seen[$line]+x}" ]]; then
    echo "Duplicate package in manifest: $line" >&2
    exit 1
  fi
  seen["$line"]=1
  packages+=("$line")
done < "$PACKAGE_LIST"

required=(
  xubuntu-desktop-minimal
  casper
  linux-generic
  linux-firmware
  firmware-sof-signed
  ubuntu-drivers-common
  mesa-vulkan-drivers
  pciutils
  usbutils
)
for package in "${required[@]}"; do
  if [[ -z "${seen[$package]+x}" ]]; then
    echo "Required package missing from manifest: $package" >&2
    exit 1
  fi
done

bash -n "$ROOT_DIR/scripts/configure-live-build.sh"
bash -n "$ROOT_DIR/scripts/build-live-iso.sh"
bash -n "$ROOT_DIR/scripts/bootstrap-build-host.sh"
bash -n "$ROOT_DIR/tools/collect-hardware-report.sh"

if "$CHECK_PACKAGES"; then
  for package in "${packages[@]}"; do
    if ! apt-cache show "$package" >/dev/null 2>&1; then
      echo "Package is not available from configured Ubuntu repositories: $package" >&2
      exit 1
    fi
  done
fi

if "$CHECK_LIVE_BUILD"; then
  command -v lb >/dev/null 2>&1 || { echo "live-build is not installed." >&2; exit 1; }
  TMP_DIR="$(mktemp -d)"
  trap 'rm -rf -- "$TMP_DIR"' EXIT
  cp -a "$ROOT_DIR/build/live/." "$TMP_DIR/"
  (
    cd "$TMP_DIR"
    bash "$ROOT_DIR/scripts/configure-live-build.sh"
    lb config --dump >/dev/null
  )
fi

printf 'Aceris OS Live configuration validated (%d packages).\n' "${#packages[@]}"
 "$OS_RELEASE"
[[ -s "$DESKTOP_FILE" ]] || { echo "Missing hardware report desktop launcher." >&2; exit 1; }
grep -q '^Exec=xfce4-terminal --hold --execute /usr/lib/aceris-os/collect-hardware-report.sh

declare -A seen=()
packages=()
while IFS= read -r line || [[ -n "$line" ]]; do
  line="${line%%#*}"
  line="$(xargs <<< "$line")"
  [[ -z "$line" ]] && continue
  if [[ ! "$line" =~ ^[a-z0-9][a-z0-9.+-]*$ ]]; then
    echo "Invalid package name in manifest: $line" >&2
    exit 1
  fi
  if [[ -n "${seen[$line]+x}" ]]; then
    echo "Duplicate package in manifest: $line" >&2
    exit 1
  fi
  seen["$line"]=1
  packages+=("$line")
done < "$PACKAGE_LIST"

required=(
  xubuntu-desktop-minimal
  casper
  linux-generic
  linux-firmware
  firmware-sof-signed
  ubuntu-drivers-common
  mesa-vulkan-drivers
  pciutils
  usbutils
)
for package in "${required[@]}"; do
  if [[ -z "${seen[$package]+x}" ]]; then
    echo "Required package missing from manifest: $package" >&2
    exit 1
  fi
done

bash -n "$ROOT_DIR/scripts/configure-live-build.sh"
bash -n "$ROOT_DIR/scripts/build-live-iso.sh"
bash -n "$ROOT_DIR/scripts/bootstrap-build-host.sh"
bash -n "$ROOT_DIR/tools/collect-hardware-report.sh"

if "$CHECK_PACKAGES"; then
  for package in "${packages[@]}"; do
    if ! apt-cache show "$package" >/dev/null 2>&1; then
      echo "Package is not available from configured Ubuntu repositories: $package" >&2
      exit 1
    fi
  done
fi

if "$CHECK_LIVE_BUILD"; then
  command -v lb >/dev/null 2>&1 || { echo "live-build is not installed." >&2; exit 1; }
  TMP_DIR="$(mktemp -d)"
  trap 'rm -rf -- "$TMP_DIR"' EXIT
  cp -a "$ROOT_DIR/build/live/." "$TMP_DIR/"
  (
    cd "$TMP_DIR"
    bash "$ROOT_DIR/scripts/configure-live-build.sh"
    lb config --dump >/dev/null
  )
fi

printf 'Aceris OS Live configuration validated (%d packages).\n' "${#packages[@]}"
 "$DESKTOP_FILE"
grep -q '^Icon=aceris-os

declare -A seen=()
packages=()
while IFS= read -r line || [[ -n "$line" ]]; do
  line="${line%%#*}"
  line="$(xargs <<< "$line")"
  [[ -z "$line" ]] && continue
  if [[ ! "$line" =~ ^[a-z0-9][a-z0-9.+-]*$ ]]; then
    echo "Invalid package name in manifest: $line" >&2
    exit 1
  fi
  if [[ -n "${seen[$line]+x}" ]]; then
    echo "Duplicate package in manifest: $line" >&2
    exit 1
  fi
  seen["$line"]=1
  packages+=("$line")
done < "$PACKAGE_LIST"

required=(
  xubuntu-desktop-minimal
  casper
  linux-generic
  linux-firmware
  firmware-sof-signed
  ubuntu-drivers-common
  mesa-vulkan-drivers
  pciutils
  usbutils
)
for package in "${required[@]}"; do
  if [[ -z "${seen[$package]+x}" ]]; then
    echo "Required package missing from manifest: $package" >&2
    exit 1
  fi
done

bash -n "$ROOT_DIR/scripts/configure-live-build.sh"
bash -n "$ROOT_DIR/scripts/build-live-iso.sh"
bash -n "$ROOT_DIR/scripts/bootstrap-build-host.sh"
bash -n "$ROOT_DIR/tools/collect-hardware-report.sh"

if "$CHECK_PACKAGES"; then
  for package in "${packages[@]}"; do
    if ! apt-cache show "$package" >/dev/null 2>&1; then
      echo "Package is not available from configured Ubuntu repositories: $package" >&2
      exit 1
    fi
  done
fi

if "$CHECK_LIVE_BUILD"; then
  command -v lb >/dev/null 2>&1 || { echo "live-build is not installed." >&2; exit 1; }
  TMP_DIR="$(mktemp -d)"
  trap 'rm -rf -- "$TMP_DIR"' EXIT
  cp -a "$ROOT_DIR/build/live/." "$TMP_DIR/"
  (
    cd "$TMP_DIR"
    bash "$ROOT_DIR/scripts/configure-live-build.sh"
    lb config --dump >/dev/null
  )
fi

printf 'Aceris OS Live configuration validated (%d packages).\n' "${#packages[@]}"
 "$DESKTOP_FILE"
[[ -s "$ROOT_DIR/assets/branding/aceris-os.svg" ]] || { echo "Missing Aceris OS icon source asset." >&2; exit 1; }

declare -A seen=()
packages=()
while IFS= read -r line || [[ -n "$line" ]]; do
  line="${line%%#*}"
  line="$(xargs <<< "$line")"
  [[ -z "$line" ]] && continue
  if [[ ! "$line" =~ ^[a-z0-9][a-z0-9.+-]*$ ]]; then
    echo "Invalid package name in manifest: $line" >&2
    exit 1
  fi
  if [[ -n "${seen[$line]+x}" ]]; then
    echo "Duplicate package in manifest: $line" >&2
    exit 1
  fi
  seen["$line"]=1
  packages+=("$line")
done < "$PACKAGE_LIST"

required=(
  xubuntu-desktop-minimal
  casper
  linux-generic
  linux-firmware
  firmware-sof-signed
  ubuntu-drivers-common
  mesa-vulkan-drivers
  pciutils
  usbutils
)
for package in "${required[@]}"; do
  if [[ -z "${seen[$package]+x}" ]]; then
    echo "Required package missing from manifest: $package" >&2
    exit 1
  fi
done

bash -n "$ROOT_DIR/scripts/configure-live-build.sh"
bash -n "$ROOT_DIR/scripts/build-live-iso.sh"
bash -n "$ROOT_DIR/scripts/bootstrap-build-host.sh"
bash -n "$ROOT_DIR/tools/collect-hardware-report.sh"

if "$CHECK_PACKAGES"; then
  for package in "${packages[@]}"; do
    if ! apt-cache show "$package" >/dev/null 2>&1; then
      echo "Package is not available from configured Ubuntu repositories: $package" >&2
      exit 1
    fi
  done
fi

if "$CHECK_LIVE_BUILD"; then
  command -v lb >/dev/null 2>&1 || { echo "live-build is not installed." >&2; exit 1; }
  TMP_DIR="$(mktemp -d)"
  trap 'rm -rf -- "$TMP_DIR"' EXIT
  cp -a "$ROOT_DIR/build/live/." "$TMP_DIR/"
  (
    cd "$TMP_DIR"
    bash "$ROOT_DIR/scripts/configure-live-build.sh"
    lb config --dump >/dev/null
  )
fi

printf 'Aceris OS Live configuration validated (%d packages).\n' "${#packages[@]}"
