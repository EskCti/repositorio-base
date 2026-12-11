# Plano Mestre — Portfolio Hub (AdvPL Moderno em Rust)

> Fonte: 4 conversas Qwen (20 ideias, agentes, Go×Rust, plano). Decisão consolidada: **Rust full-stack**.
> Agentes de papel: `ddd-lead` (orquestra) + `analysis-specialist` → `domain-architect` → `delivery-planner` → `ddd-implementer` → `quality-reviewer`.

## 1. Produto

**Portfolio Hub** é o sistema (ideia #20) que cataloga projetos, equipes, tecnologias e entregas da TI — e serve de **vitrine técnica** demonstrando arquitetura moderna e padrões de integração com Protheus/AdvPL. As 20 ideias viram:

- **Features do produto** (ex.: catálogo, feature flags, observabilidade);
- **Módulos de referência** (ex.: gateway, processamento massivo, geração de PDF);
- **Entradas de catálogo** com README ("Por que esta arquitetura?") mesmo quando ainda não implementadas.

Público: recrutadores técnicos, CTOs, clientes e uso próprio (equipe de 4 pessoas).

## 2. Stack alvo

| Camada | Tecnologia |
|---|---|
| Backend | Rust + Axum + sqlx + Postgres |
| Web admin | Leptos SSR + Tailwind |
| Mobile | Dioxus (iOS + Android) |
| Kernel | `shared-kernel` (`DomainResult`, `Entity`, `ValueObject`, `UseCase`) |
| Cache/rate limit | Redis |
| Eventos (fase posterior) | RabbitMQ/Kafka |
| Docs API | `utoipa` + Swagger em `/docs` |
| Observabilidade | OpenTelemetry + Prometheus/Grafana |
| Infra | Docker multi-stage, docker-compose dev, GitHub Actions, K8s opcional |
| IA/automação | n8n + LLM (OpenRouter/DeepSeek) |

Layout Cargo workspace:

```
portfolio-base/
├─ Cargo.toml                 # workspace: shared-kernel, api, web-leptos, mobile-dioxus
├─ crates/
│  ├─ shared-kernel/          # DomainResult, Entity, VO, UseCase
│  ├─ api/                    # Axum (:4000) + sqlx + Redis + utoipa
│  ├─ web-leptos/             # Leptos SSR (:3000)
│  └─ mobile-dioxus/          # Dioxus
├─ migrations/                # sqlx
├─ docker-compose.yml         # Postgres + Redis (+ mock Protheus)
├─ .github/workflows/         # CI/CD
└─ docs/
```

## 3. Mapeamento das 20 ideias → Bounded Contexts / épicos

| # | Ideia (Qwen) | Destino no projeto | Prioridade |
|---|---|---|---|
| 20 | Hub de Portfólio (Rust) | **EP-001 Catalog (Core)** | MVP |
| 1 | API Gateway (JWT/rate limit/cache) | EP-101 Gateway | R1 |
| 11 | Processamento massivo CSV/EDI/XML | EP-102 Bulk Process | R1 |
| 19 | Feature Flags | EP-103 Feature Flags | R1 |
| 15 | Gerador de PDF de alta performance | EP-104 PDF | R1 |
| 18 | Observabilidade OpenTelemetry | EP-105 Observability | R1 |
| 2 | BFF | EP-201 BFF | R2 |
| 3 | EDA (Kafka/RabbitMQ) | EP-202 Events | R2 |
| 12 | Vault/Criptografia LGPD | EP-203 Vault | R2 |
| 16 | CI/CD Protheus | EP-204 Pipelines | R2 |
| 17 | Suíte de testes de integração | EP-205 Integration Tests | R2 |
| 4 | Sync bidirecional NoSQL | EP-301 Sync NoSQL | R3 |
| 5 | gRPC interno | EP-302 gRPC | R3 |
| 6 | Leitura inteligente de documentos | EP-303 Doc AI | R3 |
| 7 | Chatbot RAG | EP-304 RAG | R3 |
| 8 | Relatórios narrativos com IA | EP-305 Narratives | R3 |
| 14 | Web scraping / cotação | EP-306 Scraping | R3 |
| 13 | WebAssembly p/ extensões | EP-307 Wasm | R3 |
| 9 | Onboarding/Offboarding | EP-401 Onboarding | R4 |
| 10 | Análise preditiva | EP-402 Predictive | R4 |

> Releases: **MVP** (base do produto) → **R1** (vitrine de alta performance) → **R2** (integração) → **R3** (IA) → **R4** (backlog).

## 4. Fases de execução

### Fase 0 — Descoberta (greenfield)
- **Agente:** `analysis-specialist`
- **Skills:** `requirements-elicitation`, `stakeholder-analysis`, `nfr-specialist`
- **Entradas:** este plano + 20 ideias + contexto Qwen.
- **Saídas:** `docs/discovery/portfolio-base/{product-brief,stakeholders,requirements,nfr,interview-notes}.md` (RF/RN/RNF com ID, métrica e verificação).
- **Gate:** requisitos com critério testável e NFR mensurável.

### Fase 1 — Modelagem DDD
- **Agente:** `domain-architect`
- **Skills:** `req-ddd-modeling`
- **Saídas:** `docs/modeling/portfolio-base/{ddd-strategic-model,ddd-tactical-model,ddd-operational-notes}.md` (subdomínios Core/Supporting/Generic, BCs com cardinalidade, context map, aggregates, VOs, eventos, apresentação web/mobile).
- **Decisão de topologia:** monólito modular (recomendado) com fronteiras prontas para extrair serviços.
- **Gate:** toda fronteira e invariante justificada.

### Fase 2 — Planejamento / backlog
- **Agente:** `delivery-planner`
- **Skills:** `req-agile-planning`, `user-story-generator`, `prioritization-agent`, `traceability-matrix-builder`, `validation-quality-gate`
- **Saídas em `docs/planning/portfolio-base/`:**
  - `delivery-profile.md` (stack Axum + Leptos + Dioxus; superfícies por BC);
  - `stories.md` (Como/quero/para + Given/When/Then);
  - `prioritization.md` (MoSCoW + Valor×Esforço×Risco×Urgência);
  - `traceability.md` (objetivo→requisito→story→teste);
  - `dor.md` (checklist DoR por story);
  - `backlog.md` (**EP-000 Bootstrap** + épicos por BC, cada task com **Agent + Prompt**).
- **Gate:** DoR aprovado; **nenhum código antes disso**.

### Fase 3 — Bootstrap do monorepo
- **Agente:** `ddd-implementer`
- **Prompts/skills em ordem:**
  1. `config-project-rs` — workspace + `api` Axum + docker-compose dev.
  2. `config-shared-core-rs` — `DomainResult` alias, `DomainErrors`, `Entity`, `VO`, `UseCase` (**não** redefinir `Result`).
  3. `config-sqlx-rs` — Postgres + migrations.
  4. `config-project-leptos` — web SSR.
  5. `config-mobile-dioxus-rs` — app mobile.
  6. `config-docker-rs` + `config-cicd-rs` + `config-dioxus-cicd-rs`.
  7. `config-agents-md` — `AGENTS.md` na raiz e por crate.
- **Correções obrigatórias (Qwen + skills):** `DomainResult<T> = std::result::Result<T, DomainErrors>`; `ErrorResponse` tipado + `StatusCode`; `utoipa` (`ToSchema`/`#[utoipa::path]`); `AppState` com `PgPool`/container de deps, não um `Arc<dyn Repo>` por módulo.
- **Gate:** `cargo test -p shared-kernel` + health `GET /health` + CI inicial.

### Fase 4 — Core Catalog (EP-001, inside-out)
Ordem por camada (cada task = skill + teste):
`domain:vo` (`ProjectName`, `TeamName`, `Period`, `TechTag`, `Status`) → `domain:entity` (`Project`, `Team`) → `domain:repository` (ports) → `app:dto` → `app:usecase` → `app:query` (CQRS leitura) → `infra:persistence` (sqlx) → `infra:migration` → `interface:controller` (Axum) → `interface:docs` (utoipa) → `web-leptos` (páginas) → `mobile-dioxus` (screens).
- **Skills:** `core-*-rs`, `backend-data-rs`, `backend-controller-rs`, `api-docs-rs`, `frontend-*-leptos`, `core-dioxus-*`, `backend-dioxus-api-client-rs`.
- **Gate:** fluxo CRUD ponta a ponta + cobertura ≥95% domain+app.

### Fase 5 — Módulos de vitrine (incremental por release)
Cada épico R1–R4 segue `openspec-propose` → `openspec-apply-change` → `openspec-archive-change`, com tasks inside-out. Começar por R1: Gateway, Bulk Process, Feature Flags, PDF, Observability.
- **Protheus:** usar **mock Axum** (`crates/mock-protheus`) ou contrato stub — sem depender de credenciais reais.

### Fase 6 — Qualidade
- **Agente:** `quality-reviewer`
- **Skills:** `test-unit-rs`, `test-e2e-rs`, `test-dioxus-unit-rs`, `test-dioxus-e2e-rs`, `config-cicd-rs`
- **Critérios:** unit ≥95% domain+app; E2E de fluxo crítico; `fmt`/`clippy` limpos; memory-check no fechamento de épico; CI verde.

### Fase 7 — Entrega e documentação
- Docker de produção, K8s (opcional), OpenAPI publicado, README por módulo com "Por que esta arquitetura?", AGENTS.md atualizado, commits atômicos (`git-organized-commits`).

## 5. Regras e gates (ddd-lead)

- Sem código antes de `backlog.md` + DoR aprovados.
- Aprovação explícita ao fim de cada fase.
- Toda decisão relevante → T06; dúvida/bloqueio → T07.
- Commits/push só quando pedido.
- Cobertura ≥95% domain+app; E2E crítico; CI verde; memory-check por épico.

## 6. Decisões confirmadas (2026-12-11)

1. **Escopo:** 1 monorepo `portfolio-base` (workspace Cargo único; cada ideia = épico/módulo).
2. **MVP:** `EP-000 Bootstrap + EP-001 Catalog + Auth + OpenAPI + Observability + CI/CD`; R1 com as ideias 1, 11, 19, 15, 18.
3. **Superfícies:** API + Leptos admin primeiro; Dioxus depois.
4. **Protheus:** mock local em Axum (`crates/mock-protheus`); sem credenciais reais.
5. **Auth:** incluída no MVP (identidade própria em Rust — JWT + RBAC; não há skill `config-auth-rs`, implementar via `core-*-rs` + `backend-*`).

## 7. Próximo passo

Fase 0 concluída em `docs/discovery/portfolio-base/`. Seguir para **Fase 1 (DDD)** após aprovação. Reiniciar o opencode para acionar `@ddd-lead` / `@delivery-planner` (agentes recém-instalados em `.opencode/agent/`).
