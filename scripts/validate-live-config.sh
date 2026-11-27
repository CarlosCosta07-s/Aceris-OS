#!/usr/bin/env bash
# Validate the Aceris OS Live image manifest, overlays and live-build configuration.
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
PACKAGE_LIST="$ROOT_DIR/build/live/config/package-lists/aceris-base.list.chroot"
OS_RELEASE_TEMPLATE="$ROOT_DIR/build/live/templates/os-release.in"
BASES_DIR="$ROOT_DIR/build/live/bases"
DESKTOP_FILE="$ROOT_DIR/build/live/config/includes.chroot/usr/share/applications/aceris-hardware-report.desktop"
PE_DESKTOP_FILE="$ROOT_DIR/build/live/config/includes.chroot/usr/share/applications/aceris-exe.desktop"
DRIVER_DESKTOP_FILE="$ROOT_DIR/build/live/config/includes.chroot/usr/share/applications/aceris-drivers.desktop"
MIME_APPS_FILE="$ROOT_DIR/build/live/config/includes.chroot/etc/xdg/mimeapps.list"
WELCOME_DESKTOP_FILE="$ROOT_DIR/build/live/config/includes.chroot/usr/share/applications/aceris-welcome.desktop"
WELCOME_AUTOSTART_FILE="$ROOT_DIR/build/live/config/includes.chroot/etc/xdg/autostart/aceris-welcome.desktop"
KEYBOARD_FILE="$ROOT_DIR/build/live/config/includes.chroot/etc/default/keyboard"
LOCALE_FILE="$ROOT_DIR/build/live/config/includes.chroot/etc/default/locale"
LOCALE_HOOK="$ROOT_DIR/build/live/config/hooks/normal/0900-aceris-locale.hook.chroot"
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
[[ -s "$OS_RELEASE_TEMPLATE" ]] || fail "Missing Aceris OS os-release template"
[[ ! -e "$ROOT_DIR/build/live/config/includes.chroot/usr/lib/os-release" ]] \
  || fail "os-release must be rendered from the template, not checked into includes.chroot"
[[ -s "$DESKTOP_FILE" ]] || fail "Missing hardware report desktop launcher"
[[ -s "$PE_DESKTOP_FILE" ]] || fail "Missing Aceris PE desktop launcher"
[[ -s "$DRIVER_DESKTOP_FILE" ]] || fail "Missing Aceris driver diagnostics desktop launcher"
[[ -s "$MIME_APPS_FILE" ]] || fail "Missing Windows PE MIME association file"
[[ -d "$FEATURE_DIR" ]] || fail "Missing optional feature profiles"
[[ -s "$ROOT_DIR/assets/branding/aceris-os.svg" ]] || fail "Missing Aceris OS icon asset"
[[ -s "$WELCOME_DESKTOP_FILE" ]] || fail "Missing welcome screen desktop launcher"
[[ -s "$WELCOME_AUTOSTART_FILE" ]] || fail "Missing welcome screen autostart entry"
[[ -s "$KEYBOARD_FILE" ]] || fail "Missing default keyboard configuration"
[[ -s "$LOCALE_FILE" ]] || fail "Missing default locale configuration"
[[ -x "$LOCALE_HOOK" ]] || fail "Locale chroot hook is missing or not executable"

grep -Fqx 'ID=acerisos' "$OS_RELEASE_TEMPLATE" || fail "Unexpected os-release ID"
grep -Fqx 'ID_LIKE="ubuntu debian"' "$OS_RELEASE_TEMPLATE" || fail "Unexpected os-release ID_LIKE"
grep -Fqx 'UBUNTU_CODENAME=@UBUNTU_SUITE@' "$OS_RELEASE_TEMPLATE" || fail "os-release must take the codename from the base"

# shellcheck source=lib/base.sh
source "$ROOT_DIR/scripts/lib/base.sh"
REQUESTED_BASE="${ACERIS_BASE:-}"
for base_file in "$BASES_DIR"/*.env; do
  base_name="$(basename "$base_file" .env)"
  ACERIS_BASE="$base_name" aceris_load_base "$ROOT_DIR" || fail "Cannot load base $base_name"
  case "$ACERIS_BASE_STATUS" in
    active)
      [[ "$UBUNTU_SUITE" =~ ^[a-z]+$ ]] || fail "Active base $base_name needs a valid Ubuntu suite"
      rendered="$(mktemp)"
      aceris_render_os_release "$ROOT_DIR" "$rendered" "0.0.0-check"
      grep -Fqx "UBUNTU_CODENAME=$UBUNTU_SUITE" "$rendered" || fail "os-release rendering failed for $base_name"
      ! grep -q '@[A-Z_]*@' "$rendered" || fail "Unrendered placeholder left in os-release for $base_name"
      rm -f -- "$rendered"
      ;;
    planned) ;;
    *) fail "Base $base_name has unknown status: $ACERIS_BASE_STATUS" ;;
  esac
  [[ "$UBUNTU_VERSION" == "${base_name#ubuntu-}" ]] || fail "Base $base_name declares version $UBUNTU_VERSION"
done
ACERIS_BASE="$REQUESTED_BASE"
[[ -n "$ACERIS_BASE" ]] || unset ACERIS_BASE
aceris_load_base "$ROOT_DIR" || fail "Cannot load the selected base"
aceris_require_buildable_base || fail "The selected base (ACERIS_BASE or build/live/BASE) is not buildable"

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
grep -Fqx 'Exec=aceris-welcome' "$WELCOME_DESKTOP_FILE" \
  || fail "Welcome launcher has an unexpected Exec command"
grep -Fqx 'Exec=aceris-welcome --autostart' "$WELCOME_AUTOSTART_FILE" \
  || fail "Welcome autostart must respect the dismissed state (--autostart)"
grep -Fqx 'XKBLAYOUT="br"' "$KEYBOARD_FILE" || fail "Default keyboard layout must be br"
grep -Fqx 'XKBMODEL="abnt2"' "$KEYBOARD_FILE" || fail "Default keyboard model must be abnt2"
grep -Fqx 'LANG=pt_BR.UTF-8' "$LOCALE_FILE" || fail "Default locale must be pt_BR.UTF-8"
grep -Fq 'locale=pt_BR.UTF-8' "$ROOT_DIR/scripts/configure-live-build.sh" \
  || fail "Live boot parameters must select the pt_BR.UTF-8 locale"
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
  locales
  language-pack-pt
  zenity
  ufw
  apparmor
  unattended-upgrades
  ntfs-3g
  cryptsetup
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
bash -n "$ROOT_DIR/scripts/lib/base.sh"
bash -n "$ROOT_DIR/scripts/build-live-iso.sh"
bash -n "$ROOT_DIR/scripts/bootstrap-build-host.sh"
bash -n "$ROOT_DIR/tools/collect-hardware-report.sh"
bash -n "$ROOT_DIR/scripts/install-feature-profile.sh"
bash -n "$ROOT_DIR/scripts/aceris-drivers.sh"
bash -n "$ROOT_DIR/scripts/aceris-welcome.sh"
bash -n "$ROOT_DIR/scripts/aceris-migrate.sh"
bash "$ROOT_DIR/tests/test-aceris-migrate.sh"
for hook in "$ROOT_DIR"/build/live/config/hooks/normal/*.hook.chroot; do
  [[ -x "$hook" ]] || fail "Chroot hook is not executable: ${hook##*/}"
  sh -n "$hook"
done
[[ -x "$ROOT_DIR/build/live/config/hooks/normal/0910-aceris-security.hook.chroot" ]] \
  || fail "Security hook (firewall and automatic security updates) is missing"

if command -v shellcheck >/dev/null 2>&1; then
  shellcheck --severity=warning \
    "$ROOT_DIR"/scripts/*.sh \
    "$ROOT_DIR"/scripts/lib/*.sh \
    "$ROOT_DIR"/tests/*.sh \
    "$ROOT_DIR"/tools/collect-hardware-report.sh \
    "$ROOT_DIR"/build/live/config/hooks/normal/*.hook.chroot
fi

# The installer allowlist and the profile files must describe the same set.
mapfile -t allowed_profiles < <(bash "$ROOT_DIR/scripts/install-feature-profile.sh" --list)
declare -A allowed=()
for profile in "${allowed_profiles[@]}"; do
  allowed["$profile"]=1
  [[ -s "$FEATURE_DIR/$profile.list" ]] || fail "Allowlisted profile has no package list: $profile"
done
for profile_file in "$FEATURE_DIR"/*.list; do
  name="$(basename "$profile_file" .list)"
  [[ -n "${allowed[$name]+x}" ]] || fail "Profile file is not in the aceris-features allowlist: $name"
done

# Every profile offered by the welcome screen must be installable.
while IFS= read -r welcome_profile; do
  [[ -n "${allowed[$welcome_profile]+x}" ]] || fail "Welcome screen offers an unknown profile: $welcome_profile"
done < <(sed -nE 's/^  "([a-z0-9-]+)\|.*/\1/p' "$ROOT_DIR/scripts/aceris-welcome.sh")

for profile in "$FEATURE_DIR"/*.list; do
  [[ -f "$profile" ]] || continue
  while IFS= read -r line || [[ -n "$line" ]]; do
    line="${line%%#*}"
    line="$(xargs <<< "$line")"
    [[ -z "$line" ]] && continue
    [[ "$line" =~ ^[a-z0-9][a-z0-9.+-]*(:i386)?$ ]] || fail "Invalid package in ${profile##*/}: $line"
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
      apt-cache show "$line" >/dev/null 2>&1 || fail "Package unavailable in configured Ubuntu repositories: $line (${list##*/})"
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

printf 'Aceris OS Live configuration validated for %s (%s, %d packages).\n' "$ACERIS_BASE_NAME" "$UBUNTU_SUITE" "${#packages[@]}"
