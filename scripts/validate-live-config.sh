#!/usr/bin/env bash
# Validate the Aceris OS Live image manifest, overlays and live-build configuration.
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
PACKAGE_LIST="$ROOT_DIR/build/live/config/package-lists/aceris-base.list.chroot"
OS_RELEASE="$ROOT_DIR/build/live/config/includes.chroot/usr/lib/os-release"
DESKTOP_FILE="$ROOT_DIR/build/live/config/includes.chroot/usr/share/applications/aceris-hardware-report.desktop"
PE_DESKTOP_FILE="$ROOT_DIR/build/live/config/includes.chroot/usr/share/applications/aceris-exe.desktop"
DRIVER_DESKTOP_FILE="$ROOT_DIR/build/live/config/includes.chroot/usr/share/applications/aceris-drivers.desktop"
MIME_APPS_FILE="$ROOT_DIR/build/live/config/includes.chroot/etc/xdg/mimeapps.list"
PE_DESKTOP_FILE="$ROOT_DIR/build/live/config/includes.chroot/usr/share/applications/aceris-exe.desktop"
FEATURE_DIR="$ROOT_DIR/profiles/features"

CHECK_PACKAGES=false
CHECK_LIVE_BUILD=false

fail() {
  printf 'Aceris OS validation error: %s\n' "$*" >&2
  exit 1
}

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

[[ -s "$PACKAGE_LIST" ]] || fail "Missing package manifest: $PACKAGE_LIST"
[[ -s "$OS_RELEASE" ]] || fail "Missing Aceris OS os-release overlay"
[[ -s "$DESKTOP_FILE" ]] || fail "Missing hardware report desktop launcher"
[[ -s "$PE_DESKTOP_FILE" ]] || fail "Missing Aceris PE desktop launcher"
[[ -s "$DRIVER_DESKTOP_FILE" ]] || fail "Missing Aceris driver diagnostics desktop launcher"
[[ -s "$MIME_APPS_FILE" ]] || fail "Missing Windows PE MIME association file"
[[ -d "$FEATURE_DIR" ]] || fail "Missing optional feature profiles"
[[ -s "$ROOT_DIR/assets/branding/aceris-os.svg" ]] || fail "Missing Aceris OS icon asset"

grep -Fqx 'ID=acerisos' "$OS_RELEASE" || fail "Unexpected os-release ID"
grep -Fqx 'ID_LIKE="ubuntu debian"' "$OS_RELEASE" || fail "Unexpected os-release ID_LIKE"
grep -Fqx 'UBUNTU_CODENAME=resolute' "$OS_RELEASE" || fail "Unexpected Ubuntu base codename"

grep -Fqx 'Exec=xfce4-terminal --hold --execute /usr/lib/aceris-os/collect-hardware-report.sh' "$DESKTOP_FILE" \
  || fail "Hardware report launcher has an unexpected Exec command"
grep -Fqx 'Icon=aceris-os' "$DESKTOP_FILE" \
  || fail "Hardware report launcher does not use the Aceris OS icon"
grep -Fqx 'Exec=aceris-exe run %f' "$PE_DESKTOP_FILE" \
  || fail "PE launcher does not invoke Aceris PE Runtime"
grep -Fqx 'Icon=aceris-os' "$PE_DESKTOP_FILE" \
  || fail "PE launcher does not use the Aceris OS icon"
grep -Fqx 'Exec=xfce4-terminal --hold --execute aceris-drivers status' "$DRIVER_DESKTOP_FILE" \
  || fail "Driver diagnostics launcher has an unexpected Exec command"
grep -Fqx 'Icon=aceris-os' "$DRIVER_DESKTOP_FILE" \
  || fail "Driver diagnostics launcher does not use the Aceris OS icon"
grep -Fqx 'application/vnd.microsoft.portable-executable=aceris-exe.desktop;' "$MIME_APPS_FILE" \
  || fail "Windows PE MIME association is missing"
grep -Fqx 'application/x-ms-dos-executable=aceris-exe.desktop;' "$MIME_APPS_FILE" \
  || fail "DOS executable MIME association is missing"

declare -A seen=()
packages=()

while IFS= read -r line || [[ -n "$line" ]]; do
  line="${line%%#*}"
  line="$(xargs <<< "$line")"
  [[ -z "$line" ]] && continue

  [[ "$line" =~ ^[a-z0-9][a-z0-9.+-]*$ ]] || fail "Invalid package name in manifest: $line"
  [[ -z "${seen[$line]+x}" ]] || fail "Duplicate package in manifest: $line"

  seen["$line"]=1
  packages+=("$line")
done < "$PACKAGE_LIST"

required=(
  xubuntu-desktop-minimal
  xfce4-terminal
  casper
  linux-generic
  linux-firmware
  firmware-sof-signed
  intel-microcode
  amd64-microcode
  ubuntu-drivers-common
  network-manager
  bluez
  power-profiles-daemon
  mesa-vulkan-drivers
  pciutils
  usbutils
)

for package in "${required[@]}"; do
  [[ -n "${seen[$package]+x}" ]] || fail "Required package missing from manifest: $package"
done

bash -n "$ROOT_DIR/scripts/configure-live-build.sh"
bash -n "$ROOT_DIR/scripts/build-live-iso.sh"
bash -n "$ROOT_DIR/scripts/bootstrap-build-host.sh"
bash -n "$ROOT_DIR/tools/collect-hardware-report.sh"
bash -n "$ROOT_DIR/scripts/install-feature-profile.sh"
bash -n "$ROOT_DIR/scripts/aceris-drivers.sh"

for profile in "$FEATURE_DIR"/*.list; do
  [[ -f "$profile" ]] || continue
  while IFS= read -r line || [[ -n "$line" ]]; do
    line="${line%%#*}"
    line="$(xargs <<< "$line")"
    [[ -z "$line" ]] && continue
    [[ "$line" =~ ^[a-z0-9][a-z0-9.+-]*$ ]] || fail "Invalid package in $(basename "$profile"): $line"
  done < "$profile"
done

cargo fmt --manifest-path "$ROOT_DIR/tools/aceris-pe/Cargo.toml" -- --check
cargo test --manifest-path "$ROOT_DIR/tools/aceris-pe/Cargo.toml" --locked

if "$CHECK_PACKAGES"; then
  command -v apt-cache >/dev/null 2>&1 || fail "apt-cache is not available"
  all_lists=("$PACKAGE_LIST" "$FEATURE_DIR"/*.list)
  for list in "${all_lists[@]}"; do
    [[ -f "$list" ]] || continue
    while IFS= read -r line || [[ -n "$line" ]]; do
      line="${line%%#*}"
      line="$(xargs <<< "$line")"
      [[ -z "$line" ]] && continue
      apt-cache show "$line" >/dev/null 2>&1 || fail "Package unavailable in configured Ubuntu repositories: $line ($(basename "$list"))"
    done < "$list"
  done
fi

if "$CHECK_LIVE_BUILD"; then
  command -v lb >/dev/null 2>&1 || fail "live-build (lb) is not installed"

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
