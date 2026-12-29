# AGENTS.md — `crates/mock-protheus`

## Papel
Mock do ERP **Protheus** (RF-014, DEC-009) — crate Axum **isolado** do domínio, sem
credenciais reais. No MVP é *Separate Ways*; no R1 o Gateway consome via ACL. No EP-106
também serve de demonstração viva da fronteira com o ERP (contrato, idempotência e erro
fiscal simulado) para a trilha Modernização Protheus.

> Documentação detalhada (endpoints, contratos, exemplos `curl` e integração):
> [`README.md`](./README.md).

## Estado atual
- `GET /mock/protheus/pedidos` — pedidos de venda (dados estáticos realistas).
- `GET /mock/protheus/clientes` — clientes (dados estáticos realistas).
- `POST /mock/protheus/pedidos` — criação idempotente por `Idempotency-Key` obrigatório
  e não vazio: `201` na primeira criação (`C000003+`, status `Pendente`), `200` +
  `Idempotent-Replay: true` no replay idêntico com o mesmo recurso, `409` `{errors}` para
  a mesma chave com payload diferente, `400` `{errors}` (lista completa) para chave ausente
  ou payload inválido (cliente/loja/itens com produto, quantidade e preço > 0). O estado
  idempotente vive em memória no processo (`std::sync::Mutex<HashMap<...>>`), sem
  persistência externa.
- `POST /mock/protheus/fiscal/validar` — validação fiscal simulada: exige `NCM` (8
  dígitos), `EAN` (8/12/13/14 dígitos) e `CSOSN` (3 dígitos) fornecidos pela fonte; nunca
  preenche padrões/inventa valores; `422` `{errors}` com lista completa quando ausentes ou
  inválidos; `200` com `{status: "Aprovado", ncm, ean, csosn}` quando válidos.

## Stack e versões
Rust 2021 · Axum 0.8 · Tokio · serde/serde_json · dev: `tower` (oneshot), `http-body-util`.

## Layout
```
src/lib.rs   # router() com estado em memória + handlers + testes oneshot
src/main.rs  # serve em :4001 (MOCK_BIND_ADDR)
Dockerfile   # imagem multi-stage do mock
```

## Comandos
```bash
cargo test -p mock-protheus
cargo clippy -p mock-protheus --all-targets -- -D warnings
cargo run -p mock-protheus                 # :4001
docker compose --profile dev up -d mock-protheus
curl -fsS http://localhost:4001/mock/protheus/pedidos
curl -fsS -X POST http://localhost:4001/mock/protheus/fiscal/validar \
  -H 'content-type: application/json' -d '{}'
```

## Definição de pronto
- `cargo test -p mock-protheus` verde (GETs + shape, idempotência 201/replay/409/400,
  validação fiscal 200/422/400, 404 em rota desconhecida).
- Nunca incluir credenciais/dados reais ou dados fiscais inventados.

## Convenções
- Dados estáticos realistas de AdvPL/Protheus; sem dependência de domínio.
- Contrato versionado para o Gateway (R1) e para a prova viva da trilha (EP-106).
- Estado idempotente em memória limitado ao processo (reinicia com o servidor).

## Skills aplicáveis
`config-new-module-rs`, `backend-controller-rs`, `test-unit-rs`, `config-agents-md`.
