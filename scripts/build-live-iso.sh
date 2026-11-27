#!/usr/bin/env bash
# Build the Aceris OS developer-preview Live ISO.
# The first image boots a Live desktop; it intentionally has no installer.
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=lib/base.sh
source "$ROOT_DIR/scripts/lib/base.sh"
BUILD_DIR="$ROOT_DIR/.build/aceris-live"
OUTPUT_DIR="${ACERIS_OUTPUT_DIR:-$ROOT_DIR/dist}"
VERSION_FILE="$ROOT_DIR/build/live/VERSION"

if [[ "${EUID}" -ne 0 ]]; then
  if ! command -v sudo >/dev/null 2>&1; then
    echo "The live-build image stage needs root; install sudo or run as root." >&2
    exit 1
  fi
  exec sudo --preserve-env=ACERIS_OUTPUT_DIR,ACERIS_BASE,ACERIS_ALLOW_PLANNED_BASE bash "$0" "$@"
fi

if [[ ! -r "$VERSION_FILE" ]]; then
  echo "Missing build/live/VERSION." >&2
  exit 1
fi

VERSION="$(tr -d '[:space:]' < "$VERSION_FILE")"
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9.]+)?$ ]]; then
  echo "Invalid Aceris OS version: $VERSION" >&2
  exit 1
fi

aceris_load_base "$ROOT_DIR"
aceris_require_buildable_base
printf 'Building Aceris OS %s on Ubuntu %s (%s).\n' "$VERSION" "$UBUNTU_VERSION" "$UBUNTU_SUITE"

for tool in lb debootstrap xorriso mksquashfs grub-mkrescue cargo rustc; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "Missing build tool: $tool. Run bash scripts/bootstrap-build-host.sh." >&2
    exit 127
  fi
done

AVAILABLE_KB="$(df --output=avail -k "$ROOT_DIR" | tail -n 1 | tr -d ' ')"
MINIMUM_KB=$((25 * 1024 * 1024))
if [[ "$AVAILABLE_KB" -lt "$MINIMUM_KB" ]]; then
  echo "At least 25 GiB of free space is recommended for the Live ISO build." >&2
  exit 1
fi

# Guard the destructive cleanup: only this dedicated generated directory is removed.
if [[ "$BUILD_DIR" != "$ROOT_DIR/.build/aceris-live" ]]; then
  echo "Refusing to clean unexpected build directory: $BUILD_DIR" >&2
  exit 1
fi

rm -rf -- "$BUILD_DIR"
mkdir -p "$BUILD_DIR" "$OUTPUT_DIR"
cp -a "$ROOT_DIR/build/live/." "$BUILD_DIR/"

# Stage canonical assets from their source-of-truth files; do not maintain copies.
aceris_render_os_release "$ROOT_DIR" \
  "$BUILD_DIR/config/includes.chroot/usr/lib/os-release" "$VERSION"
install -D -m 0644 \
  "$ROOT_DIR/assets/branding/aceris-os.svg" \
  "$BUILD_DIR/config/includes.chroot/usr/share/icons/hicolor/scalable/apps/aceris-os.svg"
install -D -m 0755 \
  "$ROOT_DIR/tools/collect-hardware-report.sh" \
  "$BUILD_DIR/config/includes.chroot/usr/lib/aceris-os/collect-hardware-report.sh"
install -D -m 0755 \
  "$ROOT_DIR/scripts/install-feature-profile.sh" \
  "$BUILD_DIR/config/includes.chroot/usr/lib/aceris-os/install-feature-profile.sh"
install -D -m 0755 \
  "$ROOT_DIR/scripts/install-feature-profile.sh" \
  "$BUILD_DIR/config/includes.chroot/usr/bin/aceris-features"
install -D -m 0755 \
  "$ROOT_DIR/scripts/aceris-drivers.sh" \
  "$BUILD_DIR/config/includes.chroot/usr/bin/aceris-drivers"
install -D -m 0755 \
  "$ROOT_DIR/scripts/aceris-welcome.sh" \
  "$BUILD_DIR/config/includes.chroot/usr/bin/aceris-welcome"
install -D -m 0755 \
  "$ROOT_DIR/scripts/aceris-migrate.sh" \
  "$BUILD_DIR/config/includes.chroot/usr/bin/aceris-migrate"
mkdir -p "$BUILD_DIR/config/includes.chroot/usr/share/aceris-os/profiles/features"
cp -a "$ROOT_DIR/profiles/features/." "$BUILD_DIR/config/includes.chroot/usr/share/aceris-os/profiles/features/"
cargo build --manifest-path "$ROOT_DIR/tools/aceris-pe/Cargo.toml" --release --locked
install -D -m 0755 \
  "$ROOT_DIR/tools/aceris-pe/target/release/aceris-exe" \
  "$BUILD_DIR/config/includes.chroot/usr/bin/aceris-exe"

cd "$BUILD_DIR"
bash "$ROOT_DIR/scripts/configure-live-build.sh"
lb build noauto

ISO_PATH="$(find "$BUILD_DIR" -maxdepth 1 -type f -name '*.iso' -print -quit)"
if [[ -z "$ISO_PATH" || ! -s "$ISO_PATH" ]]; then
  echo "live-build finished without producing an ISO." >&2
  exit 1
fi

ISO_NAME="Aceris-OS-$VERSION-ubuntu$UBUNTU_VERSION-live-amd64.iso"
install -m 0644 "$ISO_PATH" "$OUTPUT_DIR/$ISO_NAME"
(
  cd "$OUTPUT_DIR"
  sha256sum "$ISO_NAME" > "$ISO_NAME.sha256"
  {
    printf 'Aceris OS version: %s\n' "$VERSION"
    printf 'Aceris OS base: %s (%s)\n' "$ACERIS_BASE_NAME" "$ACERIS_BASE_STATUS"
    printf 'Ubuntu base suite: %s (%s LTS, %s)\n' "$UBUNTU_SUITE" "$UBUNTU_VERSION" "$UBUNTU_NAME"
    printf 'Ubuntu standard support until: %s\n' "$UBUNTU_SUPPORT_END"
    printf 'Architecture: amd64\n'
    printf 'Image type: Live desktop preview; no installer\n'
    printf 'Build host kernel: %s\n' "$(uname -r)"
    printf 'live-build: %s\n' "$(lb --version 2>&1 | head -n 1)"
    printf 'ISO SHA-256: %s\n' "$(sha256sum "$ISO_NAME" | awk '{print $1}')"
    printf 'Build timestamp (UTC): %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  } > "$ISO_NAME.build-info.txt"
)

if [[ -n "${SUDO_UID:-}" && -n "${SUDO_GID:-}" ]]; then
  chown -R "$SUDO_UID:$SUDO_GID" "$OUTPUT_DIR" "$BUILD_DIR"
fi

printf '\nAceris OS Live image created:\n%s\n' "$OUTPUT_DIR/$ISO_NAME"
printf 'This is a Live developer preview, not an installable release.\n'
