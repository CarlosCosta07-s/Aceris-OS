#!/usr/bin/env bash
# Collect a privacy-conscious hardware inventory for Aceris OS.
# Run from a live Linux session; root is not required.
set -Eeuo pipefail

section() {
  printf '\n\n===== %s =====\n' "$1"
}

read_dmi() {
  local label="$1"
  local file="$2"
  if [[ -r "$file" ]]; then
    printf '%-20s %s\n' "$label:" "$(tr -d '\000' < "$file" | head -c 240)"
  fi
}

section "ACERIS OS HARDWARE REPORT"
printf 'Generated: %s\n' "$(date -Is 2>/dev/null || date)"
printf 'Kernel: %s\n' "$(uname -r)"
printf 'Architecture: %s\n' "$(uname -m)"
printf 'Privacy: serial numbers, machine UUIDs and MAC addresses are not collected by this script.\n'

section "DMI / SYSTEM MODEL"
read_dmi "System vendor" /sys/class/dmi/id/sys_vendor
read_dmi "Product name" /sys/class/dmi/id/product_name
read_dmi "Product version" /sys/class/dmi/id/product_version
read_dmi "Board name" /sys/class/dmi/id/board_name
read_dmi "Board version" /sys/class/dmi/id/board_version
read_dmi "BIOS version" /sys/class/dmi/id/bios_version
read_dmi "BIOS date" /sys/class/dmi/id/bios_date

section "CPU"
if command -v lscpu >/dev/null 2>&1; then
  lscpu | grep -E '^(Architecture|CPU op-mode|Vendor ID|Model name|CPU family|Model:|Socket|Core\(s\) per socket|Thread\(s\) per core|Virtualization):' || true
else
  echo "lscpu not installed"
fi

section "MEMORY"
if command -v free >/dev/null 2>&1; then
  free -h
else
  echo "free not installed"
fi

section "PCI DEVICES AND BOUND DRIVERS"
if command -v lspci >/dev/null 2>&1; then
  lspci -nnk
else
  echo "lspci not installed; install pciutils in the live session"
fi

section "PCI MODALIAS INVENTORY"
shopt -s nullglob
for device in /sys/bus/pci/devices/*; do
  [[ -r "$device/vendor" && -r "$device/device" ]] || continue
  bdf="$(basename "$device")"
  vendor="$(<"$device/vendor")"
  device_id="$(<"$device/device")"
  subsystem_vendor=""
  subsystem_device=""
  modalias=""
  driver="unbound"
  [[ -r "$device/subsystem_vendor" ]] && subsystem_vendor="$(<"$device/subsystem_vendor")"
  [[ -r "$device/subsystem_device" ]] && subsystem_device="$(<"$device/subsystem_device")"
  [[ -r "$device/modalias" ]] && modalias="$(<"$device/modalias")"
  if [[ -L "$device/driver" ]]; then
    driver="$(basename "$(readlink -f "$device/driver")")"
  fi
  printf '%s vendor=%s device=%s subvendor=%s subdevice=%s driver=%s\n' \
    "$bdf" "$vendor" "$device_id" "$subsystem_vendor" "$subsystem_device" "$driver"
  [[ -n "$modalias" ]] && printf '  modalias=%s\n' "$modalias"
done

section "USB DEVICES"
if command -v lsusb >/dev/null 2>&1; then
  lsusb
  printf '\nUSB topology:\n'
  lsusb -t
else
  echo "lsusb not installed; install usbutils in the live session"
fi

section "USB MODALIAS INVENTORY"
for device in /sys/bus/usb/devices/*; do
  [[ -r "$device/idVendor" && -r "$device/idProduct" ]] || continue
  name="$(basename "$device")"
  vendor="$(<"$device/idVendor")"
  product="$(<"$device/idProduct")"
  modalias=""
  [[ -r "$device/modalias" ]] && modalias="$(<"$device/modalias")"
  printf '%s vendor=%s product=%s\n' "$name" "$vendor" "$product"
  [[ -n "$modalias" ]] && printf '  modalias=%s\n' "$modalias"
done

section "LOADED KERNEL MODULES"
if command -v lsmod >/dev/null 2>&1; then
  lsmod | head -n 80
else
  echo "lsmod not installed"
fi

section "NETWORK DEVICE STATE"
if command -v nmcli >/dev/null 2>&1; then
  nmcli --terse --fields DEVICE,TYPE,STATE device status 2>&1 || true
elif command -v ip >/dev/null 2>&1; then
  ip -brief link || true
fi

section "GRAPHICS AND AUDIO SUMMARY"
if command -v lspci >/dev/null 2>&1; then
  lspci -nn | grep -Ei "vga|3d|display|audio|network|ethernet|wireless" || true
fi
if command -v aplay >/dev/null 2>&1; then
  aplay -l 2>&1 || true
fi

section "BLUETOOTH CONTROLLERS"
if command -v bluetoothctl >/dev/null 2>&1; then
  bluetoothctl list 2>&1 || true
else
  echo "bluetoothctl not installed"
fi

section "STORAGE"
if command -v lsblk >/dev/null 2>&1; then
  lsblk -e 7 -o NAME,TYPE,SIZE,ROTA,TRAN,MODEL
else
  echo "lsblk not installed"
fi

section "NETWORK RADIO STATE"
if command -v rfkill >/dev/null 2>&1; then
  rfkill list || true
else
  echo "rfkill not installed"
fi

section "SECURE BOOT"
if command -v mokutil >/dev/null 2>&1; then
  mokutil --sb-state 2>&1 || true
else
  echo "mokutil not installed"
fi

section "IMPORTANT"
cat <<'EOF'
This report is for diagnosis, not automatic driver installation.
Review it before sharing publicly. Device model and hardware IDs can identify
a particular configuration even though serial numbers and MAC addresses are
not intentionally collected.
EOF
