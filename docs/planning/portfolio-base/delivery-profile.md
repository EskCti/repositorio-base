# Perfil de entrega (delivery profile) — Portfolio Hub

**Data**: 2026-12-11
**Projeto**: `portfolio-base` (Portfolio Hub — AdvPL Moderno em Rust)
**Fonte**: `docs/modeling/portfolio-base/ddd-tactical-model.md` §1.7/§2.6/§3.6/§4.6/§4.7 + `docs/planning/portfolio-base/PLANO-MESTRE.md` §2/§6 + `docs/discovery/ml-pricer/*`
**Base**: greenfield (sem legado; SaaS de catálogo + vitrine) + complemento **precificador/auditor Mercado Livre** (MVP nº 1, EP-107)
**Escopo do perfil**: **MVP (Release 0 + Release 1)** + **Complemento EP-107** (`ml-pricing`) — Mobile marcado como fase posterior (fora do MVP e fora do EP-107)

> Este arquivo fixa a stack **de uma vez** e a matriz de superfícies por Bounded Context. O `backlog.md` não pode ser gerado como "só backend": todo BC com **Web = Sim** recebe a cadeia completa `Frontend Entity → UseCase → Repository → Page → Form` (Leptos).

---

## 1. Stack alvo (fixa — uma opção por linha)

| Camada | Escolha | Tecnologia | Pasta no monorepo (Cargo workspace) |
|--------|---------|------------|-------------------------------------|
| Backend | **Rust** | Axum + sqlx + Postgres + `utoipa` | `crates/api` |
| Kernel | **Rust** | `shared-kernel` (`DomainResult`, `DomainErrors`, `Entity`, `ValueObject`, `UseCase`) | `crates/shared-kernel` |
| Web admin | **Leptos SSR** | Leptos + Tailwind CSS v4 | `crates/web-leptos` |
| Mobile | **Dioxus** (iOS + Android) — **fase posterior** | Dioxus + `backend-dioxus-api-client-rs` | `crates/mobile-dioxus` |
| Banco | — | sqlx (Postgres) + migrations por módulo | `migrations/` |
| Cache/rate limit | — | Redis | `docker-compose.yml` |
| Docs API | — | `utoipa` + Swagger UI em `/docs` | `crates/api` (transversal) |
| Observabilidade | — | `tracing` + `axum-prometheus` + OpenTelemetry | `crates/api/telemetry` |
| Externo (mock) | — | Axum mock Protheus (pedidos/clientes) | `crates/mock-protheus` |
| Infra | — | Docker multi-stage + docker-compose dev + GitHub Actions | raiz |

**Sufixo de skills**: `-rs` (Rust backend/infra), `-leptos` (web admin), Dioxus (mobile). **Nenhuma** stack TypeScript/Kotlin/C#.

**Detalhe web**: Leptos SSR (rotas públicas de Showcase + admin autenticado), Tailwind CSS v4, shell com sidebar/topbar/rodapé.
**Detalhe mobile** (fase posterior): Dioxus iOS/Android consumindo a API Axum via HTTP; **não** chama domínio in-process.

---

## 2. Justificativa das superfícies (Por que Dioxus não está no MVP)

| Decisão | Motivo |
|---|---|
| API + Web no MVP | Plano mestre §6: "API + Leptos admin primeiro; Dioxus depois". Web admin é o painel de TI e a vitrine inicial. |
| Mobile **fora** do MVP | Custo alto (toolchain iOS/Android + assinatura + stores) e valor não bloqueante para o MVP. Marca-se **Won't** no MVP e **R1** (EP-100). |
| `web-leptos` consome a API via HTTP | **PEND-007** decidida: usa `frontend-repository-leptos` (reqwest/server fns) contra a API Axum — **não** chama domínio in-process. Mantém o web como cliente e a API como fonte da verdade. |
| Enablers (OpenAPI/Observability) | Transversais (`api-docs-rs` por BC + `telemetry` global). Não são BCs (DEC-004). |

---

## 3. Superfícies por Bounded Context (MVP / Release 1)

| BC / Épico | API REST | Web admin | Mobile | Observação |
|---|---|---|---|---|
| **EP-000** Bootstrap | Sim | Sim (shell) | Não | workspace, shared-kernel, `/health`, docker, CI/CD; shell Leptos |
| **EP-001** Identity (BC-03, Generic) | **Sim** | **Sim** | **Sim — fase posterior** | login/logout, guards, `/users` (admin), `/profile`; mobile: login/perfil (R1) |
| **EP-002** Catalog (BC-01, Core) | **Sim** | **Sim** | **Sim — fase posterior** | CRUD projeto/equipe/tecnologia, vínculos, listagem, dashboard; mobile: home/list/detail/form (R1) |
| **EP-003** Showcase (BC-02, Supporting) | **Sim** | **Sim** | **Sim — fase posterior (leitura)** | galeria/detalhe público + edição; mobile: galeria/detalhe (R1) |
| **EP-004** Enablers [TECH] | Sim (`/docs`, `/metrics`) | Não | Não | OpenAPI consolidado + observability |
| **EP-107** Precificador ML (BC-04 `ml-pricing`, Core — complemento) | **Sim** | **Sim** | **Não** | ofertas, cálculo de margem/preço sugerido, divergências, importação assistida CSV; teto auth Bearer; **sem** escrita/campanhas no Mercado Livre; sem mobile (DEC-030) |

**Legenda**: `Sim` = incluir **todas** as tasks da camada (inside-out). `Não` = não gerar tasks nessa superfície nesta release. `fase posterior` = planejar apenas a subseção descritiva; tasks em R1 (EP-100).

---

## 4. Matriz BC × (API | Web admin | Mobile)

| BC | Domínio (`core-*-rs`) | Persistência (`backend-data-rs`) | HTTP (`backend-controller-rs` + `api-docs-rs`) | Web (`frontend-*-leptos`) | Mobile (`core-dioxus-*`/`backend-dioxus-api-client-rs`) |
|---|---|---|---|---|---|
| Identity | Sim | Sim | Sim | Sim | R1 |
| Catalog | Sim | Sim | Sim | Sim | R1 |
| Showcase | Sim | Sim | Sim | Sim | R1 (leitura) |
| Enablers | n/a | n/a | `api-docs-rs` + middleware | n/a | n/a |
| ml-pricing (EP-107, complemento) | Sim | Sim | Sim | Sim | Não (fora do MVP) |

---

## 5. Skills por superfície (referência canônica)

### Backend Rust (domínio + aplicação + infra)
| Camada | Skill | Agent (`display_name`) |
|---|---|---|
| VO | `core-value-object-rs` | `Core Value Object (Rust)` |
| Entity/Aggregate | `core-entity-rs` | `Core Entity (Rust)` |
| Domain Service / Ports | `core-domain-service-rs` | `Core Domain Service (Rust)` |
| Repository port | `core-repository-rs` | `Core Repository (Rust)` |
| DTO | `core-dto-rs` | `Core DTO (Rust)` |
| Use Case | `core-use-case-rs` | `Core Use Case (Rust)` |
| Query CQRS | `core-query-cqrs-rs` | `Core Query CQRS (Rust)` |
| Persistence (sqlx) | `backend-data-rs` | `Backend Data (Rust)` |
| Migration/schema | `config-sqlx-rs` | `Config SQLx (Rust)` |
| Controller Axum | `backend-controller-rs` | `Backend Controller (Rust)` |
| OpenAPI/utoipa | `api-docs-rs` | `API Docs (Rust / utoipa)` |
| Testes unit | `test-unit-rs` | `Unit Tests (Rust)` |
| Testes E2E | `test-e2e-rs` | `E2E Tests (Rust)` |

### Web admin (Leptos SSR)
| Camada | Skill | Agent (`display_name`) |
|---|---|---|
| Entity (DTO espelho) | `frontend-entity-leptos` | `Frontend Entity (Leptos)` |
| UseCase UI | `frontend-usecase-leptos` | `Frontend UseCase (Leptos)` |
| Repository HTTP | `frontend-repository-leptos` | `Frontend Repository (Leptos)` |
| Page | `frontend-page-leptos` | `Frontend Page (Leptos)` |
| Form | `frontend-form-leptos` | `Frontend Form (Leptos)` |
| Shell/layout | `config-shared-web-leptos` | `Config Shared Web (Leptos)` |

### Bootstrap / infra
| Camada | Skill | Agent (`display_name`) |
|---|---|---|
| Full-stack orchestration | `config-fullstack-rust-rs` | `Config Full-Stack Rust` |
| Projeto Rust | `config-project-rs` | `Config Project (Rust)` |
| Projeto Leptos | `config-project-leptos` | `Config Project (Leptos)` |
| Novo módulo BC | `config-new-module-rs` | `Config New Module (Rust)` |
| Shared kernel | `config-shared-core-rs` | `Config Shared Core (Rust)` |
| SQLx | `config-sqlx-rs` | `Config SQLx (Rust)` |
| Docker | `config-docker-rs` | `Config Docker (Rust)` |
| CI/CD | `config-cicd-rs` | `Config CI/CD (Rust)` |
| AGENTS.md | `config-agents-md` | `Config AGENTS.md` |

### Mobile — fase posterior (R1, fora do MVP)
| Camada | Skill | Agent (`display_name`) |
|---|---|---|
| Bootstrap mobile | `config-mobile-dioxus-rs` | `Config Mobile Dioxus (Rust)` |
| API client | `backend-dioxus-api-client-rs` | `Backend Dioxus API Client (Rust)` |
| Screen/Widget/State/Nav | `core-dioxus-*` | `Core Dioxus Screen (Rust)` etc. |
| Testes mobile | `test-dioxus-unit-rs` / `test-dioxus-e2e-rs` | `Test Dioxus Unit (Rust)` / `Test Dioxus E2E (Rust)` |
| CI/CD mobile | `config-dioxus-cicd-rs` | `Config Dioxus CI/CD (Rust)` |

---

## 6. Regras para o `backlog.md` (aplicadas)

1. EP-000 inclui Docker + CI/CD + shared-kernel + SQLx + shell web **no bootstrap** (não no final).
2. Todo BC com **Web = Sim** (Identity, Catalog, Showcase) recebe a cadeia completa `interface:entity → interface:usecase → interface:repository → interface:page → interface:form-web` (e `test:unit-web`).
3. Mobile = **fase posterior**: apenas subseções descritivas marcadas "release futura"; **sem** tasks `interface:mobile-*` no MVP. Backlog R1 (EP-100) fica registrado no roadmap.
4. Enablers (`api-docs-rs`, `telemetry`) são tasks por BC + épico técnico EP-004 (decisão justificada no backlog §Enablers).
5. Nenhuma linha genérica "Template full-stack": todas as tasks expandidas com **Agent** (`display_name`) + **Prompt**.
6. Fechamento de cada épico funcional: `test:unit`, `test:coverage` (≥95% domain+app), `test:e2e`, `quality:ci-verify`, `quality:memory-leak`.

---

## 7. Resumo do inventário de UI (MVP)

- **Web admin (Leptos)**:
  - Identity: `/login`, `/logout`, `/users`, `/users/new`, `/users/{id}/role`, `/profile`, `/profile/password`.
  - Catalog: `/` (dashboard), `/projects`, `/projects/new`, `/projects/{id}`, `/projects/{id}/edit`, `/teams`, `/teams/new`, `/teams/{id}/edit`, `/technologies`.
  - Showcase: `/showcase`, `/showcase/{idea}`, `/showcase/{idea}/edit`, `/protheus`.
  - Precificador ML (EP-107, complemento): `/pricing`, `/pricing/offers/new`, `/pricing/offers/{id}`, `/pricing/import`, `/pricing/divergences` (todas autenticadas; item "Precificador" no shell).
- **Mobile (Dioxus — R1)**: LoginScreen, ProfileScreen, HomeScreen, ProjectsList/Detail/FormScreen, ShowcaseGallery/DetailScreen.
- **Somente API**: `/health`, `/metrics`, `/docs`, mock Protheus (`/mock/protheus/*`), `/api/pricing/*` (consumido pela web).

---

## 8. Checklist de consistência (pré-backlog)

- [x] `delivery-profile.md` existe com stack **fixa** (Rust + Axum + Leptos; Dioxus posterior).
- [x] Tabela de superfícies cobre todos os épicos do MVP (EP-000..EP-004).
- [x] Para cada BC com Web=Sim, o backlog terá entity → usecase → repository → page → form.
- [x] Para cada BC com Mobile=Sim-posterior, há subseção mobile marcada como release futura.
- [x] EP-000 inclui docker + cicd + shell web (Web≠Nenhum).
- [x] `ddd-tactical-model.md` tem **Apresentação — Web/Mobile** para os 3 BCs.
- [x] Triade escolhida: **Rust full-stack (Axum + Leptos + Dioxus)** — não consta na matriz T1–T3/N1–N2 genérica, mas é suportada por `config-fullstack-rust-rs` (equivalente de "full-stack Rust").
- [x] Complemento EP-107 (`ml-pricing`): API=Sim/Web=Sim/Mobile=Não; reaproveita stack, Identity/`AuthUser`, shell e enablers; sem integração de escrita Mercado Livre (RN-019); cadeia web completa `entity → usecase → repository → page → form-web`.

---

## 9. Complemento — BC-04 `ml-pricing` (EP-107, MVP nº 1)

| Item | Decisão |
|---|---|
| Stack | Mesma stack fixa do Hub — backend Rust (Axum + sqlx), web Leptos SSR; **sem** stack nova. |
| Autenticação | Reaproveita Identity: Bearer JWT (`AuthUser`, `admin`/`member`); sem owner/multi-tenant no MVP (DEC-027). |
| Persistência | Schema próprio `ml_pricing_offers` (migration futura `0010_ml_pricing_offers.sql`); sem join cross-BC (DEC-029). |
| Integrações | Somente leitura/importação assistida CSV (ACL); **sem** escrita/campanhas no Mercado Livre, sem Protheus, Catalog Separate Ways (DEC-022/DEC-026/RN-019). |
| Mobile | **Não** (DEC-030). |
| Cadeia web | `frontend-entity-leptos` → `frontend-usecase-leptos` → `frontend-repository-leptos` → `frontend-page-leptos` → `frontend-form-leptos`; item "Precificador" no shell. |
| Fechamento | `test:unit`, `test:coverage` (≥95% domain+app), `test:e2e`, `quality:ci-verify`, `quality:memory-leak` (igual aos épicos do MVP). |
