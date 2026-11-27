#!/usr/bin/env bash
# Regression tests for aceris-migrate using a fake Windows tree (no root, no devices).
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
MIGRATE="$ROOT_DIR/scripts/aceris-migrate.sh"
WORK="$(mktemp -d)"
trap 'rm -rf -- "$WORK"' EXIT

failures=0
pass() { printf 'ok   %s\n' "$1"; }
fail() { printf 'FAIL %s\n' "$1"; failures=$((failures + 1)); }

win="$WORK/windows"
mkdir -p "$win/Users/Ana/"{Desktop,Documents/Trabalho,Pictures,Music,Videos,Downloads,OneDrive} \
  "$win/Users/Public/Documents" "$win/Users/Default" "$win/Windows/System32"
echo "relatorio" > "$win/Users/Ana/Documents/Trabalho/relatorio.docx"
echo "foto" > "$win/Users/Ana/Pictures/ferias.jpg"
echo "atalho" > "$win/Users/Ana/Desktop/notas.txt"
echo "[.ShellClassInfo]" > "$win/Users/Ana/Documents/desktop.ini"
echo "nuvem" > "$win/Users/Ana/OneDrive/planilha.xlsx"
echo "publico" > "$win/Users/Public/Documents/nao-copiar.txt"
chmod -R a-w "$win"
before="$(cd "$win" && find . -type f -exec sha256sum {} + | sort)"

home="$WORK/home"
mkdir -p "$home/.config"
cat > "$home/.config/user-dirs.dirs" <<'DIRS'
XDG_DESKTOP_DIR="$HOME/Área de trabalho"
XDG_DOCUMENTS_DIR="$HOME/Documentos"
XDG_PICTURES_DIR="$HOME/Imagens"
DIRS

# 1. plan copies nothing.
out="$(bash "$MIGRATE" plan --source "$win" --dest "$home")"
if [[ ! -e "$home/Documentos" ]] && grep -q "Nada foi copiado" <<< "$out"; then
  pass "plan não copia nada"
else
  fail "plan não copia nada"
fi
grep -q "Usuário do Windows: Ana" <<< "$out" && pass "detecta o único usuário real" || fail "detecta o único usuário real"

# 2. copy uses localized XDG folders and skips Windows metadata.
bash "$MIGRATE" copy --source "$win" --dest "$home" --yes >/dev/null
[[ -f "$home/Documentos/Do Windows/Trabalho/relatorio.docx" ]] && pass "copia Documentos para Documentos/Do Windows" || fail "copia Documentos"
[[ -f "$home/Imagens/Do Windows/ferias.jpg" ]] && pass "copia Imagens" || fail "copia Imagens"
[[ -f "$home/Área de trabalho/Do Windows/notas.txt" ]] && pass "copia Área de trabalho" || fail "copia Área de trabalho"
[[ -f "$home/OneDrive (Windows)/planilha.xlsx" ]] && pass "copia a cópia local do OneDrive" || fail "copia OneDrive"
[[ ! -e "$home/Documentos/Do Windows/desktop.ini" ]] && pass "ignora desktop.ini" || fail "ignora desktop.ini"
! grep -rq "publico" "$home" && pass "não copia o perfil Public" || fail "não copia o perfil Public"
[[ -w "$home/Documentos/Do Windows/Trabalho/relatorio.docx" ]] && pass "arquivos copiados ficam graváveis" || fail "arquivos graváveis"

# 3. existing files are never overwritten.
chmod u+w "$home/Imagens/Do Windows/ferias.jpg"
echo "editado no linux" > "$home/Imagens/Do Windows/ferias.jpg"
bash "$MIGRATE" copy --source "$win" --dest "$home" --yes >/dev/null
[[ "$(cat "$home/Imagens/Do Windows/ferias.jpg")" == "editado no linux" ]] && pass "não sobrescreve arquivos existentes" || fail "não sobrescreve"

# 4. Windows tree is untouched.
after="$(cd "$win" && find . -type f -exec sha256sum {} + | sort)"
[[ "$before" == "$after" ]] && pass "origem Windows inalterada" || fail "origem Windows inalterada"

# 5. multiple users require --user; path traversal is rejected.
chmod u+w "$win/Users"
mkdir -p "$win/Users/Bruno/Documents"
if ! bash "$MIGRATE" plan --source "$win" --dest "$home" >/dev/null 2>&1; then
  pass "exige --user com vários usuários"
else
  fail "exige --user com vários usuários"
fi
bash "$MIGRATE" plan --source "$win" --dest "$home" --user Bruno >/dev/null && pass "aceita --user" || fail "aceita --user"
if ! bash "$MIGRATE" plan --source "$win" --dest "$home" --user ../Windows >/dev/null 2>&1; then
  pass "rejeita nome de usuário com caminho"
else
  fail "rejeita nome de usuário com caminho"
fi

# 6. non-Windows source is rejected.
if ! bash "$MIGRATE" plan --source "$WORK/home" >/dev/null 2>&1; then
  pass "rejeita origem sem pasta Users"
else
  fail "rejeita origem sem pasta Users"
fi

chmod -R u+w "$win"
if [[ "$failures" -gt 0 ]]; then
  printf '%d teste(s) do aceris-migrate falharam.\n' "$failures"
  exit 1
fi
echo "Todos os testes do aceris-migrate passaram."
