#!/usr/bin/env bash
# Aceris OS driver diagnostics and explicitly-confirmed NVIDIA driver setup.
set -Eeuo pipefail

MODE="${1:-status}"

case "$MODE" in
  status) ;;
  install-nvidia) ;;
  help|--help|-h)
    echo "Usage: aceris-drivers [status|install-nvidia]"
    echo "  status         Inspect bound drivers, unbound PCI devices and NVIDIA recommendations."
    echo "  install-nvidia Show the Ubuntu recommendation and ask before installing it."
    exit 0
    ;;
  *)
    echo "Unknown command: $MODE" >&2
    echo "Use: aceris-drivers [status|install-nvidia]" >&2
    exit 2
    ;;
esac

section() {
  printf "\\n===== %s =====\\n" "$1"
}

if [[ "$MODE" == "install-nvidia" ]]; then
  command -v lspci >/dev/null 2>&1 || { echo "pciutils is required." >&2; exit 1; }
  lspci -nn | grep -qi nvidia || { echo "No NVIDIA GPU was detected on this computer. No changes were made." >&2; exit 1; }
  command -v ubuntu-drivers >/dev/null 2>&1 || { echo "ubuntu-drivers-common is required." >&2; exit 1; }
  if [[ "${EUID}" -ne 0 ]]; then
    echo "Run this command with administrative privileges: sudo aceris-drivers install-nvidia" >&2
    exit 1
  fi
  section "UBUNTU NVIDIA DRIVER RECOMMENDATION"
  ubuntu-drivers devices
  printf "\\nOnly continue if the Ubuntu recommendation matches this GPU and you understand the Secure Boot/MOK prompt.\\n"
  read -r -p "Install the recommended Ubuntu NVIDIA driver now? [y/N] " answer
  case "$answer" in
    y|Y|yes|YES)
      exec ubuntu-drivers install
      ;;
    *)
      echo "Cancelled. No driver was installed."
      exit 0
      ;;
  esac
fi

section "SYSTEM"
printf "Kernel: %s\\n" "$(uname -r)"
printf "Architecture: %s\\n" "$(uname -m)"

section "PCI DEVICES AND BOUND KERNEL DRIVERS"
if command -v lspci >/dev/null 2>&1; then
  lspci -nnk
else
  echo "lspci missing: install pciutils."
fi

section "PCI DEVICES WITHOUT A BOUND DRIVER"
shopt -s nullglob
found_unbound=false
for device in /sys/bus/pci/devices/*; do
  [[ -r "$device/vendor" && -r "$device/device" ]] || continue
  if [[ ! -L "$device/driver" ]]; then
    found_unbound=true
    printf "%s vendor=%s device=%s class=%s\\n" \
      "$(basename "$device")" \
      "$(<"$device/vendor")" \
      "$(<"$device/device")" \
      "$(cat "$device/class" 2>/dev/null || echo unknown)"
  fi
done
[[ "$found_unbound" == true ]] || echo "All enumerated PCI functions have a driver bound or are not driver-managed."

section "USB TOPOLOGY"
if command -v lsusb >/dev/null 2>&1; then
  lsusb -t
else
  echo "lsusb missing: install usbutils."
fi

section "NETWORK STATE"
if command -v nmcli >/dev/null 2>&1; then
  nmcli --fields DEVICE,TYPE,STATE,CONNECTION device status || true
elif command -v ip >/dev/null 2>&1; then
  ip -brief link || true
fi
if command -v rfkill >/dev/null 2>&1; then
  rfkill list || true
fi

section "VIDEO ACCELERATION (VA-API)"
if command -v vainfo >/dev/null 2>&1; then
  vainfo 2>&1 || true
else
  echo "vainfo is not installed. Add the optional media-acceleration profile to inspect VA-API."
fi

section "NVIDIA RECOMMENDATION (READ ONLY)"
if command -v ubuntu-drivers >/dev/null 2>&1; then
  ubuntu-drivers devices || true
else
  echo "ubuntu-drivers-common is not installed."
fi

section "FIRMWARE WARNINGS"
if command -v dmesg >/dev/null 2>&1; then
  dmesg 2>/dev/null | grep -Ei "firmware.*(failed|not found|error)|failed to load.*firmware" | tail -n 80 || true
else
  echo "dmesg is unavailable."
fi

section "POLICY"
echo "This command diagnoses drivers; it never downloads Windows drivers or installs random DKMS modules."
echo "Linux kernel drivers are selected by hardware IDs. Use install-nvidia only after reviewing Ubuntu recommendations."
