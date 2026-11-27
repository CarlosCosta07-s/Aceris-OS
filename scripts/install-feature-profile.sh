#!/usr/bin/env bash
# Install only a reviewed Aceris OS feature profile.
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

# Reviewed profiles. Adding a profile requires adding its name here on purpose.
ALLOWED_PROFILES=(
  bluetooth
  printing
  scanning
  media-acceleration
  intel-thermal
  windows-compat
  windows-compat-32bit
  development
  gaming
  gaming-steam
  office
  multimedia
  backup
  phone-link
  remote-desktop
  fingerprint
  flathub
)

# Profiles whose packages carry a license the user must read and accept.
# They keep the normal debconf frontend so the license prompt is shown.
INTERACTIVE_PROFILES=(
  gaming-steam
)

usage() {
  local IFS='|'
  echo "Usage: aceris-features <${ALLOWED_PROFILES[*]}>" >&2
  echo "       aceris-features --list" >&2
}

contains() {
  local needle="$1"
  shift
  local item
  for item in "$@"; do
    [[ "$item" == "$needle" ]] && return 0
  done
  return 1
}

PROFILE="${1:-}"

if [[ "$PROFILE" == "--list" ]]; then
  printf '%s\n' "${ALLOWED_PROFILES[@]}"
  exit 0
fi

[[ -n "$PROFILE" ]] || {
  usage
  exit 2
}

contains "$PROFILE" "${ALLOWED_PROFILES[@]}" || {
  echo "Unknown feature profile: $PROFILE" >&2
  usage
  exit 2
}

PROFILE_DIR="${ACERIS_PROFILE_DIR:-/usr/share/aceris-os/profiles/features}"
if [[ ! -d "$PROFILE_DIR" ]]; then
  PROFILE_DIR="$ROOT_DIR/profiles/features"
fi
PROFILE_FILE="$PROFILE_DIR/$PROFILE.list"
[[ -s "$PROFILE_FILE" ]] || {
  echo "Feature profile is missing: $PROFILE_FILE" >&2
  exit 1
}

mapfile -t PACKAGES < <(
  sed 's/#.*//' "$PROFILE_FILE" |
    awk 'NF { print $1 }'
)

if [[ "${#PACKAGES[@]}" -eq 0 ]]; then
  echo "Feature profile is empty: $PROFILE" >&2
  exit 1
fi

for package in "${PACKAGES[@]}"; do
  [[ "$package" =~ ^[a-z0-9][a-z0-9.+-]*(:i386)?$ ]] || {
    echo "Refusing invalid package entry in $PROFILE: $package" >&2
    exit 1
  }
done

if [[ "${ACERIS_DRY_RUN:-0}" == "1" ]]; then
  printf 'Profile %s would install:\n' "$PROFILE"
  printf '  %s\n' "${PACKAGES[@]}"
  exit 0
fi

if [[ "${EUID}" -ne 0 ]]; then
  if ! command -v sudo >/dev/null 2>&1; then
    echo "Run as root or install sudo." >&2
    exit 1
  fi
  exec sudo -- bash "$0" "$PROFILE"
fi

needs_i386=false
for package in "${PACKAGES[@]}"; do
  [[ "$package" == *:i386 ]] && needs_i386=true
done

if [[ "$needs_i386" == true ]] && ! dpkg --print-foreign-architectures | grep -qx i386; then
  echo "Profile $PROFILE needs 32-bit (i386) packages; enabling the i386 architecture."
  dpkg --add-architecture i386
fi

if ! contains "$PROFILE" "${INTERACTIVE_PROFILES[@]}"; then
  export DEBIAN_FRONTEND=noninteractive
fi

apt-get update
apt-get install --no-install-recommends -y "${PACKAGES[@]}"

# Reviewed post-install steps. Each one is tied to a single profile on purpose.
case "$PROFILE" in
  flathub)
    flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
    echo "Flathub enabled. Open 'Software' (gnome-software) to browse apps."
    ;;
  phone-link)
    # KDE Connect discovers and talks to phones on ports 1714-1764 (TCP and UDP).
    if command -v ufw >/dev/null 2>&1; then
      ufw allow 1714:1764/udp comment 'KDE Connect'
      ufw allow 1714:1764/tcp comment 'KDE Connect'
    fi
    ;;
  fingerprint)
    echo "Enroll a finger with: fprintd-enroll (run as your normal user)."
    ;;
esac

printf 'Aceris OS feature profile installed: %s\n' "$PROFILE"
