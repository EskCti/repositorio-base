# AGENTS.md — `crates/mock-protheus`

## Papel
Mock do ERP **Protheus** (RF-014, DEC-009) — crate Axum **isolado** do domínio, sem
credenciais reais. No MVP é *Separate Ways*; no R1 o Gateway consome via ACL.

## Estado atual
Endpoints estáticos realistas:
- `GET /mock/protheus/pedidos` — pedidos de venda.
- `GET /mock/protheus/clientes` — clientes.

## Stack e versões
Rust 2021 · Axum 0.8 · Tokio · serde_json · dev: `tower` (oneshot), `http-body-util`.

## Layout
```
src/lib.rs   # router() + handlers + testes oneshot
src/main.rs  # serve em :4001 (MOCK_BIND_ADDR)
Dockerfile   # imagem multi-stage do mock
```

## Comandos
```bash
cargo test -p mock-protheus
cargo run -p mock-protheus                 # :4001
docker compose --profile dev up -d mock-protheus
curl -fsS http://localhost:4001/mock/protheus/pedidos
```

## Definição de pronto
- `cargo test -p mock-protheus` verde (200 + shape esperado + 404 em rota desconhecida).
- Nunca incluir credenciais/dados reais.

## Convenções
- Dados estáticos realistas de AdvPL/Protheus; sem dependência de domínio.
- Contrato versionado para o Gateway (R1).

## Skills aplicáveis
`config-new-module-rs`, `backend-controller-rs`, `test-unit-rs`.
