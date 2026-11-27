#!/usr/bin/env bash
# Shared helpers to select the Ubuntu base used by an Aceris OS build.
# Source this file; it defines functions only and does not change shell options.

# Load the selected base into UBUNTU_* variables.
# Selection order: $ACERIS_BASE, then build/live/BASE.
aceris_load_base() {
  local root_dir="$1"
  local base_dir="$root_dir/build/live/bases"
  local name="${ACERIS_BASE:-}"

  if [[ -z "$name" ]]; then
    [[ -r "$root_dir/build/live/BASE" ]] || {
      echo "Missing build/live/BASE and ACERIS_BASE is not set." >&2
      return 1
    }
    name="$(tr -d '[:space:]' < "$root_dir/build/live/BASE")"
  fi

  [[ "$name" =~ ^ubuntu-[0-9]{2}\.[0-9]{2}$ ]] || {
    echo "Invalid Aceris OS base name: $name" >&2
    return 1
  }

  local env_file="$base_dir/$name.env"
  [[ -r "$env_file" ]] || {
    echo "Unknown Aceris OS base: $name (expected $env_file)" >&2
    return 1
  }

  ACERIS_BASE_STATUS=""
  UBUNTU_VERSION=""
  UBUNTU_SUITE=""
  UBUNTU_NAME=""
  UBUNTU_SUPPORT_END=""
  # shellcheck source=/dev/null
  source "$env_file"

  ACERIS_BASE_NAME="$name"
  export ACERIS_BASE_NAME ACERIS_BASE_STATUS UBUNTU_VERSION UBUNTU_SUITE UBUNTU_NAME UBUNTU_SUPPORT_END
}

# Fail unless the loaded base can actually be built.
aceris_require_buildable_base() {
  if [[ -z "$UBUNTU_SUITE" ]]; then
    echo "Base $ACERIS_BASE_NAME has no Ubuntu suite yet (status: $ACERIS_BASE_STATUS)." >&2
    echo "Fill UBUNTU_SUITE in build/live/bases/$ACERIS_BASE_NAME.env once Canonical publishes it." >&2
    return 1
  fi
  [[ "$UBUNTU_SUITE" =~ ^[a-z]+$ ]] || {
    echo "Invalid Ubuntu suite for $ACERIS_BASE_NAME: $UBUNTU_SUITE" >&2
    return 1
  }
  if [[ "$ACERIS_BASE_STATUS" != "active" && "${ACERIS_ALLOW_PLANNED_BASE:-0}" != "1" ]]; then
    echo "Base $ACERIS_BASE_NAME is '$ACERIS_BASE_STATUS'. Set ACERIS_ALLOW_PLANNED_BASE=1 for a trial build." >&2
    return 1
  fi
}

# Render build/live/templates/os-release.in for the loaded base.
aceris_render_os_release() {
  local root_dir="$1" output="$2" version="$3"
  mkdir -p -- "$(dirname -- "$output")"
  sed \
    -e "s/@UBUNTU_SUITE@/$UBUNTU_SUITE/g" \
    -e "s/@UBUNTU_VERSION@/$UBUNTU_VERSION/g" \
    -e "s/@ACERIS_VERSION@/$version/g" \
    "$root_dir/build/live/templates/os-release.in" > "$output"
}
