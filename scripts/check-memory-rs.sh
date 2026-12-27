#!/usr/bin/env bash
# Verificação de vazamento de memória — roda ao fechar cada épico Rust.
# Uso: bash scripts/check-memory-rs.sh
#
# Adaptado de `.opencode/skills/config-cicd-rs/scripts/check-memory-rs.sh`
# para o workspace `portfolio-base` (crate `api`, sem alvo `tests/integration`
# nesta fase de bootstrap — usa `--lib`).
set -euo pipefail

if [[ "${SKIP_MEMORY_CHECK:-}" == "1" ]]; then
  echo "SKIP_MEMORY_CHECK=1 — memory check skipped"
  exit 0
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

PKG="${MEMORY_CHECK_PACKAGE:-api}"
THREADS="${MEMORY_CHECK_THREADS:-1}"

echo "==> Rust memory check (package: $PKG)"

echo "==> Build workspace (debug)"
cargo build --workspace

echo "==> Unit tests (baseline)"
cargo test --workspace

run_leak_sanitizer() {
  if ! rustup toolchain list 2>/dev/null | grep -q nightly; then
    return 1
  fi

  local host target_env
  host="$(rustc -vV | awk '/^host:/ {print $2}')"
  # Aplica o sanitizer apenas às unidades do alvo (não aos proc-macros/build
  # scripts do host, que falham com "proc macro crate with sanitizers").
  target_env="CARGO_TARGET_$(echo "$host" | tr '[:lower:]-' '[:upper:]_')_RUSTFLAGS"

  echo "==> LeakSanitizer (nightly) on library tests (target: $host)"
  if env "$target_env=-Zsanitizer=leak" \
      cargo +nightly test -p "$PKG" --lib --target "$host" -- --test-threads="$THREADS"; then
    return 0
  fi
  echo "LeakSanitizer falhou (ou incompatível com o toolchain/deps)."
  return 1
}

run_valgrind() {
  if ! command -v valgrind >/dev/null 2>&1; then
    return 1
  fi
  local bin
  bin="$(find target/debug/deps -maxdepth 1 -type f -executable -name "${PKG}-*" 2>/dev/null | head -1)"
  if [[ -z "$bin" || ! -x "$bin" ]]; then
    echo "Valgrind: test binary not found — build tests first (cargo test --no-run)"
    return 1
  fi
  echo "==> Valgrind leak check: $bin"
  valgrind --error-exitcode=42 --leak-check=full --show-leak-kinds=all \
    "$bin" --test-threads="$THREADS" 2>&1 | tee /tmp/valgrind-rust.log
  return 0
}

if run_leak_sanitizer; then
  echo "PASS: LeakSanitizer"
  exit 0
fi

# Garante que o binário de teste exista antes do valgrind.
cargo test --no-run -p "$PKG" >/dev/null 2>&1 || true

if run_valgrind; then
  echo "PASS: Valgrind"
  exit 0
fi

echo ""
echo "FAIL: no memory leak checker available."
echo "Install one of:"
echo "  rustup toolchain install nightly"
echo "  apt-get install valgrind  # Linux"
echo "Or set SKIP_MEMORY_CHECK=1 only for local emergency (not for epic DoD)."
exit 1
