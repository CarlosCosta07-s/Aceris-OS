#!/usr/bin/env bash
# aceris-migrate: copy personal files from a Windows installation into Aceris OS.
#
# Safety rules:
#   * The Windows file system is only ever mounted READ-ONLY. Nothing is written to it.
#   * The default command is "plan", which only shows what would be copied.
#   * Existing files in the Linux home are never overwritten (rsync --ignore-existing).
#   * BitLocker volumes are detected and must be unlocked read-only by the user first.
set -Eeuo pipefail

PROGRAM="aceris-migrate"
COMMAND="plan"
SOURCE_DIR=""
DEVICE=""
WIN_USER=""
DEST_HOME="${HOME}"
ASSUME_YES=false
MOUNT_DIR=""

usage() {
  cat <<'EOF'
Uso:
  aceris-migrate list
      Lista partições Windows (NTFS e BitLocker) encontradas neste computador.

  aceris-migrate plan  (--device /dev/XYZ | --source DIR) [--user NOME] [--dest DIR]
      Mostra o que seria copiado e o espaço necessário. Não copia nada.

  aceris-migrate copy  (--device /dev/XYZ | --source DIR) [--user NOME] [--dest DIR] [--yes]
      Copia as pastas pessoais. Arquivos já existentes no destino são preservados.

Opções:
  --device DEV  Partição Windows; é montada somente leitura em uma pasta temporária.
  --source DIR  Raiz do Windows já montada (a pasta que contém "Users").
  --user NOME   Usuário do Windows (obrigatório quando houver mais de um).
  --dest DIR    Pasta pessoal de destino (padrão: a sua pasta pessoal).
  --yes         Não pedir confirmação antes de copiar.

BitLocker: desbloqueie primeiro, somente leitura, com a chave de recuperação:
  sudo cryptsetup open --type bitlk --readonly /dev/XYZ windows
  aceris-migrate plan --device /dev/mapper/windows
EOF
}

say() { printf '%s\n' "$*"; }
die() { printf '%s: %s\n' "$PROGRAM" "$*" >&2; exit 1; }

as_root() {
  if [[ "${EUID}" -eq 0 ]]; then
    "$@"
  else
    command -v sudo >/dev/null 2>&1 || die "sudo é necessário para montar a partição."
    sudo -- "$@"
  fi
}

cleanup() {
  if [[ -n "$MOUNT_DIR" ]]; then
    if mountpoint -q -- "$MOUNT_DIR" 2>/dev/null; then
      as_root umount -- "$MOUNT_DIR" || say "Aviso: não foi possível desmontar $MOUNT_DIR."
    fi
    rmdir -- "$MOUNT_DIR" 2>/dev/null || true
  fi
}
trap cleanup EXIT

[[ $# -gt 0 ]] && { COMMAND="$1"; shift; }
case "$COMMAND" in
  list|plan|copy) ;;
  -h|--help|help) usage; exit 0 ;;
  *) usage >&2; exit 2 ;;
esac

while [[ $# -gt 0 ]]; do
  case "$1" in
    --device) DEVICE="${2:-}"; shift 2 ;;
    --source) SOURCE_DIR="${2:-}"; shift 2 ;;
    --user) WIN_USER="${2:-}"; shift 2 ;;
    --dest) DEST_HOME="${2:-}"; shift 2 ;;
    --yes) ASSUME_YES=true; shift ;;
    -h|--help) usage; exit 0 ;;
    *) die "opção desconhecida: $1" ;;
  esac
done

list_partitions() {
  command -v lsblk >/dev/null 2>&1 || die "lsblk (util-linux) não está disponível."
  local found=false path fstype size label
  say "Partições Windows encontradas:"
  while read -r path fstype size label; do
    case "$fstype" in
      ntfs)
        found=true
        say "  $path  NTFS       $size  ${label:-sem rótulo}"
        ;;
      BitLocker)
        found=true
        say "  $path  BitLocker  $size  (criptografada: desbloqueie com cryptsetup --readonly; veja --help)"
        ;;
    esac
  done < <(lsblk -rpno PATH,FSTYPE,SIZE,LABEL 2>/dev/null)
  [[ "$found" == true ]] || say "  nenhuma. Se o Windows usa BitLocker ou Armazenamento Dinâmico, consulte a documentação."
}

if [[ "$COMMAND" == "list" ]]; then
  list_partitions
  exit 0
fi

[[ -n "$DEVICE" || -n "$SOURCE_DIR" ]] || die "informe --device ou --source (use 'aceris-migrate list')."
[[ -z "$DEVICE" || -z "$SOURCE_DIR" ]] || die "use apenas uma opção: --device ou --source."

if [[ -n "$DEVICE" ]]; then
  [[ -b "$DEVICE" ]] || die "$DEVICE não é um dispositivo de bloco."
  fstype="$(lsblk -no FSTYPE -- "$DEVICE" 2>/dev/null | head -n 1 || true)"
  if [[ "$fstype" == "BitLocker" ]]; then
    die "$DEVICE está protegida por BitLocker. Desbloqueie somente leitura primeiro (veja --help)."
  fi
  [[ "$fstype" == "ntfs" ]] || die "$DEVICE não parece NTFS (detectado: ${fstype:-desconhecido})."

  MOUNT_DIR="$(mktemp -d "${TMPDIR:-/tmp}/aceris-migrate.XXXXXX")"
  uid="$(id -u)"
  gid="$(id -g)"
  # Read-only, owned by the current user so the copy itself runs without root.
  if ! as_root mount -t ntfs3 -o "ro,uid=$uid,gid=$gid" -- "$DEVICE" "$MOUNT_DIR" 2>/dev/null; then
    as_root mount -t ntfs-3g -o "ro,uid=$uid,gid=$gid" -- "$DEVICE" "$MOUNT_DIR" \
      || die "não foi possível montar $DEVICE somente leitura. Desligue o Windows por completo (desative a Inicialização Rápida) e tente de novo."
  fi
  SOURCE_DIR="$MOUNT_DIR"
  say "Partição $DEVICE montada SOMENTE LEITURA em $MOUNT_DIR."
fi

[[ -d "$SOURCE_DIR" ]] || die "pasta de origem inexistente: $SOURCE_DIR"
SOURCE_DIR="$(cd -- "$SOURCE_DIR" && pwd)"

if [[ -e "$SOURCE_DIR/hiberfil.sys" ]]; then
  say "Aviso: hiberfil.sys encontrado. Se o Windows foi hibernado ou usa Inicialização Rápida,"
  say "arquivos recentes podem não aparecer. Prefira desligar o Windows por completo antes de migrar."
fi

USERS_DIR="$SOURCE_DIR/Users"
[[ -d "$USERS_DIR" ]] || die "pasta Users não encontrada em $SOURCE_DIR. Esta é a partição do Windows?"

is_system_profile() {
  case "$1" in
    "All Users"|"Default"|"Default User"|"Public"|"defaultuser0"|"WDAGUtilityAccount"|desktop.ini) return 0 ;;
  esac
  return 1
}

profiles=()
for entry in "$USERS_DIR"/*; do
  [[ -d "$entry" && ! -L "$entry" ]] || continue
  name="$(basename -- "$entry")"
  is_system_profile "$name" && continue
  profiles+=("$name")
done
[[ "${#profiles[@]}" -gt 0 ]] || die "nenhum usuário do Windows encontrado em $USERS_DIR."

if [[ -z "$WIN_USER" ]]; then
  if [[ "${#profiles[@]}" -eq 1 ]]; then
    WIN_USER="${profiles[0]}"
  else
    say "Mais de um usuário do Windows encontrado:"
    printf '  %s\n' "${profiles[@]}"
    die "escolha um com --user NOME."
  fi
fi
[[ "$WIN_USER" != */* && "$WIN_USER" != ".." && "$WIN_USER" != "." ]] || die "nome de usuário inválido: $WIN_USER"
WIN_HOME="$USERS_DIR/$WIN_USER"
[[ -d "$WIN_HOME" ]] || die "usuário do Windows não encontrado: $WIN_USER"

mkdir -p -- "$DEST_HOME"
DEST_HOME="$(cd -- "$DEST_HOME" && pwd)"

# Resolve the localized XDG folder (e.g. Documentos) for the destination home.
xdg_dir() {
  local key="$1" fallback="$2" value=""
  local config="$DEST_HOME/.config/user-dirs.dirs"
  if [[ -r "$config" ]]; then
    value="$(sed -nE "s/^XDG_${key}_DIR=\"(.*)\"$/\\1/p" "$config" | head -n 1)"
    value="${value//\$HOME/$DEST_HOME}"
  fi
  if [[ -z "$value" || "$value" == "$DEST_HOME" || "$value" == "$DEST_HOME/" ]]; then
    value="$DEST_HOME/$fallback"
  fi
  printf '%s\n' "$value"
}

# Windows folder | XDG key | pt-BR fallback folder
MAPPINGS=(
  "Desktop|DESKTOP|Área de trabalho"
  "Documents|DOCUMENTS|Documentos"
  "Downloads|DOWNLOAD|Downloads"
  "Pictures|PICTURES|Imagens"
  "Music|MUSIC|Músicas"
  "Videos|VIDEOS|Vídeos"
  "OneDrive|-|OneDrive (Windows)"
)

TARGET_SUBDIR="Do Windows"
plan_src=()
plan_dst=()
total_kb=0

say ""
say "Usuário do Windows: $WIN_USER"
say "Destino: $DEST_HOME"
say ""
printf '%-12s %10s  %s\n' "Pasta" "Tamanho" "Destino"
for mapping in "${MAPPINGS[@]}"; do
  IFS='|' read -r win_folder xdg_key fallback <<< "$mapping"
  src="$WIN_HOME/$win_folder"
  [[ -d "$src" && ! -L "$src" ]] || continue
  if [[ "$xdg_key" == "-" ]]; then
    dst="$DEST_HOME/$fallback"
  else
    dst="$(xdg_dir "$xdg_key" "$fallback")/$TARGET_SUBDIR"
  fi
  kb="$(du -sk -- "$src" 2>/dev/null | awk '{print $1}')"
  kb="${kb:-0}"
  total_kb=$((total_kb + kb))
  plan_src+=("$src")
  plan_dst+=("$dst")
  printf '%-12s %10s  %s\n' "$win_folder" "$((kb / 1024)) MiB" "$dst"
done

[[ "${#plan_src[@]}" -gt 0 ]] || die "nenhuma pasta pessoal encontrada para $WIN_USER."

avail_kb="$(df -Pk -- "$DEST_HOME" | awk 'NR==2 {print $4}')"
say ""
say "Total: $((total_kb / 1024)) MiB. Livre no destino: $((avail_kb / 1024)) MiB."
if [[ "$total_kb" -ge "$avail_kb" ]]; then
  die "espaço insuficiente no destino. Libere espaço ou escolha outra pasta com --dest."
fi

if [[ "$COMMAND" == "plan" ]]; then
  say ""
  say "Nada foi copiado. Para copiar, rode o mesmo comando trocando 'plan' por 'copy'."
  exit 0
fi

command -v rsync >/dev/null 2>&1 || die "rsync não está instalado."

if [[ "$ASSUME_YES" != true ]]; then
  read -r -p "Copiar estas pastas agora? Arquivos existentes não serão substituídos. [s/N] " answer
  case "$answer" in
    s|S|sim|SIM|y|Y) ;;
    *) say "Cancelado. Nada foi copiado."; exit 0 ;;
  esac
fi

for i in "${!plan_src[@]}"; do
  mkdir -p -- "${plan_dst[$i]}"
  say "Copiando ${plan_src[$i]##*/} → ${plan_dst[$i]}"
  # --ignore-existing: never overwrite files already in the Linux home.
  # Windows shell metadata (desktop.ini, Thumbs.db) is skipped.
  rsync -rt --ignore-existing --no-perms --no-owner --no-group --chmod=Du=rwx,Dgo=rx,Fu=rw,Fgo=r \
    --exclude=desktop.ini --exclude=Thumbs.db --exclude='$RECYCLE.BIN' \
    -- "${plan_src[$i]}/" "${plan_dst[$i]}/"
done

say ""
say "Migração concluída. O Windows não foi alterado."
