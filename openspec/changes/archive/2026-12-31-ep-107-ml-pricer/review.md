# Revisão de Qualidade — `ep-107-ml-pricer` (EP-107)

**Data**: 2026-12-31
**Change**: `ep-107-ml-pricer` (spec-driven; BC-04 `ml-pricing`)
**Papel**: Quality Gate Reviewer (`.opencode/agent/quality-reviewer.md`) com skills `validation-quality-gate`, `test-unit-rs`, `test-e2e-rs` e `config-cicd-rs`.
**Escopo auditado**: módulo `crates/api/src/modules/ml_pricing`, migration `0010_ml_pricing_offers.sql`, web `crates/web-leptos/src/features/ml_pricing`, rotas/shell/nav, `openapi`, `telemetry`, `config/AppState`, E2E `crates/api/tests/ml_pricing_e2e.rs` e docs/backlog.

## Veredito

**Aprovado com ressalvas não bloqueantes.** Todos os itens obrigatórios do DoD do EP-107 e do `AGENTS.md` foram verificados sem achados críticos, altos ou médios. As ressalvas são de cobertura de verificação automatizada de RNF de UI/performance (não bloqueiam o fechamento).

## Checklist do DoD

| Item | Status | Evidência |
|---|---|---|
| DDD/Clean: `domain`/`application` puros (sem Axum/sqlx/reqwest/Leptos) | ✅ | `rg` em `ml_pricing/domain` e `ml_pricing/application` sem imports proibidos; adapters só em `infrastructure`/`interfaces` |
| Erros acumulados/instituição `{ "errors": [...] }` (RN-008/RN-014) | ✅ | `DomainErrors` em VOs/`Offer`/importação; `ApiError` no controller; E2E valida lista (cenário H com 3 erros) |
| Dinheiro em centavos/bps, aritmética inteira sem `f64` | ✅ | `Money`/`BasisPoints`, `MarginCalculator` com `i128`/half-up; testes A–F e E2E |
| Dados fiscais sem default (RN-015) | ✅ | `TaxData` opcional; cenários H/G; E2E verifica `tax_data` nulo após importação |
| Portas/adapters e direção de dependência | ✅ | `OfferRepository`, `OfferReadRepository`, `OfferImportPort`, `MarketplaceCatalogPort` (sem adapter); SQLx/CSV em `infrastructure` |
| Cobertura ≥95% em `ml_pricing/{domain,application}` | ✅ | 97,56% lines (comando do gate e resumo em `tasks.md` 6.1); total do lib com ignore regex = 97,64% |
| E2E de contrato + fluxo crítico | ✅ | `ml_pricing_e2e.rs`: 2 testes verdes contra Postgres real (CRUD, simulação A–F/D, divergências, importação/limites, `/docs` e `/metrics`, fluxo importar→painel→detalhe→simulando→divergências) |
| `cargo fmt --all -- --check` | ✅ | sem diffs |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✅ | workspace limpo |
| `cargo test --workspace` (com `DATABASE_URL`) | ✅ | todos os testes verdes (api 661 unit + E2E, web 121, demais crates) |
| `cargo leptos build` (SSR + hydrate/wasm) | ✅ | build concluído |
| Memory-check Rust | ✅ | `bash scripts/check-memory-rs.sh` → `PASS: LeakSanitizer` |
| Fronteiras mobile | ✅ | `bash scripts/check-mobile-boundaries.sh` → PASS |
| `/health` = 200 | ✅ | API local em `127.0.0.1:4099` retornou `{"status":"ok"}` |
| Docs/AGENTS/backlog/OpenSpec atualizados | ✅ | `AGENTS.md` raiz, `crates/api/AGENTS.md`, `crates/web-leptos/AGENTS.md`, `backlog.md` §EP-107 (status/tasks), `validation.md` (confirmação PEND-009..018), `openspec validate ep-107-ml-pricer --strict` válido |
| Restrições do MVP (RN-019) | ✅ | Sem escrita/campanhas no ML, sem impostos/mobile/multi-tenant/Catalog/export; `MarketplaceCatalogPort` só leitura futura sem adapter |

## Rastreabilidade RF/RN → testes

| Requisito | Evidência principal |
|---|---|
| RF-015 (CRUD oferta) | Unit `create/update/delete_offer` + E2E CRUD 201/200/204/400/404/409 + web `use_cases`/forms |
| RF-016/017 (cálculo/preço sugerido) | `domain/services.rs` A–F/D + `simulate_pricing` + E2E simulate + web `OfferForm`/página detalhe |
| RF-018 (painel/filtros/paginação) | `list_offers.rs` + E2E `GET /api/pricing/offers` filtros/paginação + `/pricing` |
| RF-019 (divergências) | `domain/divergence.rs` E/F/G/500 bps + `list_divergences.rs` + E2E + `/pricing/divergences` |
| RF-020 (importação CSV) | `csv_offer_import_source.rs` + `import_offers.rs` + E2E CSV/upsert/400/413 + `/pricing/import` |
| RF-021 (dados fiscais) | VOs `Ncm`/`Ean`/`Csosn`/`TaxData` + cenários H/G + E2E import/ausência |
| RF-022 (web admin) | `features/ml_pricing` (`domain/application/infrastructure/presentation`), rotas `RequireAuth`, item no shell, testes web |
| RF-023 (API/OpenAPI/telemetria) | E2E 401/`{errors}`/`/api-docs/openapi.json` tag `ml-pricing`/`/metrics` `pricing_*` + testes de telemetria |
| RN-010..RN-019 | Cobertura em testes de domínio/aplicação, E2E e revisão de escopo; mapeamento detalhado em `specs/ml-pricing/spec.md` e `docs/planning/portfolio-base/traceability.md` §8 |

## Fronteiras e segurança

- `ml_pricing/domain` e `ml_pricing/application` não importam Axum/sqlx/reqwest/Leptos; handlers apenas orquestram use cases/queries.
- Todas as rotas `/api/pricing/*` usam `AuthUser` (401 sem token/inválido; sem rotas públicas — E2E cobre).
- Nenhum segredo/planilha real versionado; fixtures de testes são sintéticas.
- Migration `0010_ml_pricing_offers.sql` é aditiva, com ownership do BC e sem FK/join cross-BC.

## Achados

- **Crítico**: nenhum.
- **Alto**: nenhum.
- **Médio**: nenhum.
- **Baixo/observações (não bloqueantes)**:
  1. RNF-016 (p95 < 200 ms local com 10k ofertas) não possui benchmark automatizado no repositório; a listagem usa SQL com filtros indexáveis/limite e o pior caso de filtro por severidade calcula em memória (trade-off registrado no `design.md`).
  2. RNF-024 (WCAG 2.2 AA) foi atendido por labels, foco e mensagens de erro associadas/`role=alert`; não há auditoria automatizada de acessibilidade no CI.
  3. RNF-017/RNF-018: E2E são pulados quando `DATABASE_URL` não está definido (padrão dos E2E existentes); no CI com Postgres passam.

## Comandos executados

- `cargo fmt --all -- --check` → ok
- `cargo clippy --workspace --all-targets -- -D warnings` → ok
- `DATABASE_URL=postgres://postgres:postgres@localhost:5432/portfolio_base cargo test --workspace` → ok (api 661 unit + e2e; web 121; mock/mobile/shared)
- `DATABASE_URL=... cargo test -p api --test ml_pricing_e2e` → 2 passed
- `cargo llvm-cov -p api --lib --summary-only --fail-under-lines 95 --ignore-filename-regex '(identity|catalog|showcase|gateway|bulk|flags|pdf|ml_pricing)/(infrastructure|interfaces)'` → TOTAL 97,64% lines; `ml_pricing/{domain,application}` agregado 97,56% lines
- `cargo leptos build` → SSR + hydrate/wasm ok
- `bash scripts/check-memory-rs.sh` → `PASS: LeakSanitizer`
- `bash scripts/check-mobile-boundaries.sh` → PASS
- `GET /health` (API local) → 200 `{"status":"ok"}`
- `openspec validate ep-107-ml-pricer --strict` → valid

**Conclusão**: change pronta para archive/merge após revisão do dono; nenhuma correção obrigatória pendente.
