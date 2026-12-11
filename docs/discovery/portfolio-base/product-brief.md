# Product Brief — Portfolio Hub (AdvPL Moderno em Rust)

## Problema
Coordenadores/engenheiros de TI que integram ERPs (Protheus/AdvPL) não têm um lugar único para **catalogar projetos, equipes, tecnologias e entregas** e, ao mesmo tempo, **demonstrar maturidade de arquitetura** a recrutadores/CTOs. Planilhas e wikis não mostram saúde do portfólio nem servem de vitrine técnica.

## Objetivo
Entregar um sistema Rust full-stack (API Axum + web Leptos; mobile Dioxus depois) que:
1. cataloga **projetos, equipes, membros, tecnologias e status** (ideia #20 do plano das 20 ideias);
2. serve de **vitrine** dos padrões "AdvPL Moderno" (gateway, processamento massivo, feature flags, PDF, observabilidade, IA) à medida que cada módulo é implementado;
3. prova domínio de **DDD + Clean Architecture + Hexagonal**, Rust e DevOps.

## Personas / público
- **Edson (dono do portfólio):** cadastra projetos/equipes e usa como painel de TI e vitrine.
- **Recrutador técnico / CTO:** navega no catálogo, lê arquitetura e testa `/docs`.
- **Equipe (4 pessoas):** consulta saúde dos projetos e entregas.
- **Parceiro/cliente:** vê cases e integrações Protheus (mock).

## Escopo do MVP
- Monorepo Cargo: `shared-kernel`, `api` (Axum), `web-leptos`; `mobile-dioxus` na fase seguinte.
- **Catálogo (Core):** CRUD de Projetos, Equipes, Membros, Tecnologias; vínculos projeto↔equipe↔tecnologia; dashboard de saúde.
- **Auth:** usuários, roles (admin/member), JWT.
- **API docs:** OpenAPI/Swagger via `utoipa` em `/docs`.
- **Observabilidade:** health, métricas Prometheus, traces OpenTelemetry.
- **Infra:** docker-compose (Postgres + Redis + mock Protheus), CI/CD GitHub Actions.
- **Mock Protheus:** `crates/mock-protheus` (Axum) para demos sem credenciais.

## Fora do escopo do MVP
Mobile Dioxus, eventos (Kafka/RabbitMQ), IA/RAG, gRPC, Wasm, web scraping, análise preditiva (entram em R1–R4).

## Releases
- **MVP:** EP-000 Bootstrap + EP-001 Catalog + Auth + OpenAPI + Observability + CI/CD.
- **R1:** Gateway (#1), Bulk Process (#11), Feature Flags (#19), PDF (#15), Observability avançada (#18).
- **R2:** BFF (#2), Events (#3), Vault LGPD (#12), Pipelines Protheus (#16), Integration Tests (#17).
- **R3:** Sync NoSQL (#4), gRPC (#5), Doc AI (#6), RAG (#7), Narratives (#8), Scraping (#14), Wasm (#13).
- **R4:** Onboarding (#9), Predictive (#10).

## Critérios de sucesso
- Fluxo CRUD ponta a ponta (web ↔ API ↔ Postgres) funcionando.
- `/docs` publicado e `GET /health` verde em docker-compose.
- Cobertura ≥95% em domain+application; E2E do fluxo crítico; CI verde.
- README de cada módulo com "Por que esta arquitetura?".
- Deploy reprodutível (Docker) e imagem enxuta.

## Restrições
- Tudo em Rust (backend, web, mobile), sem Go/Python no MVP.
- Protheus simulado por mock; nenhuma credencial real no repositório.
- Orçamento de tempo por ideia: timebox para evitar perfeccionismo.
