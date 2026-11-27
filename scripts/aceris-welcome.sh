#!/usr/bin/env bash
# Aceris OS welcome screen: first steps, diagnostics and optional feature profiles.
# Nothing is installed without the user selecting it and confirming in a terminal.
set -Eeuo pipefail

STATE_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/aceris-os"
DONE_MARKER="$STATE_DIR/welcome-done"
AUTOSTART=false

for arg in "$@"; do
  case "$arg" in
    --autostart) AUTOSTART=true ;;
    --reset)
      rm -f -- "$DONE_MARKER"
      echo "A tela de boas-vindas voltará a abrir no próximo login."
      exit 0
      ;;
    -h|--help)
      echo "Uso: aceris-welcome [--autostart|--reset]"
      echo "  --autostart  Abre apenas se a tela ainda não foi dispensada."
      echo "  --reset      Volta a mostrar a tela no próximo login."
      exit 0
      ;;
    *)
      echo "Opção desconhecida: $arg" >&2
      exit 2
      ;;
  esac
done

if [[ "$AUTOSTART" == true && -e "$DONE_MARKER" ]]; then
  exit 0
fi

command -v zenity >/dev/null 2>&1 || {
  echo "zenity não está instalado; a tela de boas-vindas precisa dele." >&2
  exit 1
}

TITLE="Bem-vindo ao Aceris OS"

# Profile id | pt-BR description. Ids must match the aceris-features allowlist.
PROFILES=(
  "office|Escritório: LibreOffice em português (substitui o Microsoft Office)"
  "multimedia|Codecs de áudio e vídeo e o player VLC"
  "flathub|Loja de aplicativos com Flathub (substitui a Microsoft Store)"
  "backup|Restauração do sistema (Timeshift) e backup de arquivos (Déjà Dup)"
  "phone-link|Integração com celular Android (KDE Connect, como o Vincular ao Celular)"
  "remote-desktop|Área de trabalho remota RDP/VNC (Remmina)"
  "fingerprint|Login por impressão digital, como o Windows Hello (leitores compatíveis)"
  "development|Desenvolvimento: C/C++, Rust, Python, Git e depurador"
  "gaming|Jogos: GameMode, MangoHud e ferramentas Vulkan"
  "gaming-steam|Steam (licença exibida antes de instalar; ativa pacotes 32 bits)"
  "windows-compat|Programas Windows via Wine (64 bits)"
  "windows-compat-32bit|Programas Windows antigos de 32 bits"
  "printing|Impressoras (CUPS e impressão sem driver)"
  "scanning|Scanners (SANE e Simple Scan)"
  "bluetooth|Gerenciador de Bluetooth"
  "media-acceleration|Aceleração de vídeo por hardware (VA-API)"
  "intel-thermal|Gestão térmica para processadores Intel"
)

run_in_terminal() {
  if command -v xfce4-terminal >/dev/null 2>&1; then
    xfce4-terminal --hold --execute "$@"
  elif command -v x-terminal-emulator >/dev/null 2>&1; then
    x-terminal-emulator -e "$@"
  else
    zenity --error --title="$TITLE" --text="Nenhum terminal foi encontrado."
  fi
}

choose_profiles() {
  local args=() entry id description
  for entry in "${PROFILES[@]}"; do
    id="${entry%%|*}"
    description="${entry#*|}"
    args+=(FALSE "$id" "$description")
  done

  local selection
  selection="$(
    zenity --list --checklist \
      --title="$TITLE — recursos opcionais" \
      --text="Escolha os recursos para instalar. Cada um será instalado a partir dos repositórios Ubuntu, com sua senha de administrador." \
      --width=720 --height=480 \
      --column="Instalar" --column="Perfil" --column="Descrição" \
      --separator=" " \
      "${args[@]}"
  )" || return 0

  [[ -n "$selection" ]] || return 0

  local profile commands=()
  for profile in $selection; do
    [[ "$profile" =~ ^[a-z0-9-]+$ ]] || continue
    commands+=("aceris-features $profile")
  done
  [[ "${#commands[@]}" -gt 0 ]] || return 0

  local joined
  joined="$(printf '%s && ' "${commands[@]}")"
  joined="${joined% && }"
  run_in_terminal bash -c "$joined"
}

while true; do
  choice="$(
    zenity --list \
      --title="$TITLE" \
      --text="Aceris OS — liberdade para criar, jogar e evoluir.\n\nEsta é uma versão de desenvolvimento. O que você quer fazer?" \
      --width=620 --height=420 \
      --column="Ação" --column="Descrição" \
      --hide-column=1 --print-column=1 \
      "migrate" "Trazer meus arquivos do Windows (Documentos, Imagens, Músicas…)" \
      "profiles" "Instalar recursos opcionais (desenvolvimento, jogos, impressoras…)" \
      "drivers" "Ver diagnóstico de drivers e recomendação NVIDIA" \
      "report" "Gerar relatório de hardware para a matriz de compatibilidade" \
      "dismiss" "Não mostrar novamente no login" \
      "close" "Fechar"
  )" || break

  case "$choice" in
    profiles) choose_profiles ;;
    drivers) run_in_terminal aceris-drivers status ;;
    migrate)
      run_in_terminal bash -c 'aceris-migrate list; echo; echo "Próximo passo: aceris-migrate plan --device /dev/XYZ"; echo "Depois: aceris-migrate copy --device /dev/XYZ"; echo "O Windows é montado somente leitura e nunca é alterado."'
      ;;
    report) run_in_terminal /usr/lib/aceris-os/collect-hardware-report.sh ;;
    dismiss)
      mkdir -p -- "$STATE_DIR"
      : > "$DONE_MARKER"
      zenity --info --title="$TITLE" \
        --text="Pronto. Abra novamente pelo menu de aplicativos ou com o comando aceris-welcome."
      break
      ;;
    *) break ;;
  esac
done
