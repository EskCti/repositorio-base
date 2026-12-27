#!/usr/bin/env bash
# Garante que domain/application do app mobile não dependam de Dioxus/HTTP.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

TARGETS=()
while IFS= read -r dir; do
  TARGETS+=("$dir")
done < <(find crates/mobile-dioxus/src/features -type d \( -name domain -o -name application \) | sort)

if [[ "${#TARGETS[@]}" -eq 0 ]]; then
  echo "FAIL: nenhum diretório domain/application encontrado"
  exit 1
fi

PATTERN='(^|[^[:alnum:]_])(dioxus|reqwest)::|^[[:space:]]*(pub[[:space:]]+)?use[[:space:]]+(dioxus|reqwest)(::|;|[[:space:]])'

if grep -R -n -E "$PATTERN" "${TARGETS[@]}"; then
  echo "FAIL: domain/application não podem importar Dioxus nem reqwest (ver acima)"
  exit 1
fi

echo "PASS: fronteiras domain/application sem Dioxus/reqwest (${#TARGETS[@]} diretórios)"
