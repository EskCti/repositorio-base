# Requisitos — Portfolio Hub (MVP)

> Fonte: `product-brief.md` + 20 ideias (Qwen). IDs rastreáveis ao backlog (Fase 2).
> RNFs em [nfr.md](./nfr.md).

## Requisitos Funcionais (RF)

| ID | Épico | Descrição | Critério de aceite (resumo) |
|---|---|---|---|
| RF-001 | EP-000 | Bootstrap do monorepo Cargo (`shared-kernel`, `api`, `web-leptos`) e docker-compose (Postgres + Redis + mock) | `cargo build` e `docker compose up` sobem; `GET /health` = 200 |
| RF-002 | EP-000 | CI/CD: fmt, clippy, test, coverage, build de imagem | Pipeline verde em PR |
| RF-003 | EP-001 | Cadastrar/editar/arquivar **Projeto** (nome, descrição, status, período, dono) | CRUD via API e web; validações de domínio |
| RF-004 | EP-001 | Cadastrar/editar **Equipe** e **Membros** (papéis) | CRUD; membro único por equipe |
| RF-005 | EP-001 | Cadastrar **Tecnologias** (tags) e vincular a projetos | Vínculo N:N; tags normalizadas |
| RF-006 | EP-001 | Vincular projeto ↔ equipe(s) e projeto ↔ tecnologia(s) | Vínculos persistidos e consultáveis |
| RF-007 | EP-001 | Listar/filtrar/paginar projetos por status, equipe, tecnologia | Paginação + filtros; ordenação estável |
| RF-008 | EP-001 | Dashboard de saúde do portfólio (totais por status/equipe/tecnologia) | Endpoint de agregação + tela Leptos |
| RF-009 | EP-001 | Catálogo das 20 ideias como entradas de showcase (status: planejado/em andamento/concluído, link, README) | Entradas seedadas, editáveis |
| RF-010 | Auth | Registro/login de usuário; emissão de **JWT** | Login retorna token; rotas protegidas exigem Bearer |
| RF-011 | Auth | RBAC: `admin` gerencia usuários; `member` só leitura/edição do próprio escopo | 403 quando sem permissão |
| RF-012 | Docs | OpenAPI/Swagger em `/docs` derivado dos DTOs/handlers (`utoipa`) | `/docs` lista endpoints e schemas |
| RF-013 | Observability | Métricas Prometheus (`/metrics`) e traces OpenTelemetry | Métricas expostas; spans nas rotas |
| RF-014 | Mock Protheus | API mock Axum simulando endpoints REST do Protheus (pedidos/clientes) | Endpoints mock respondem; usado pelo gateway (R1) |

## Regras de Negócio (RN)

| ID | Regra | Origem |
|---|---|---|
| RN-001 | Projeto só pode ser arquivado se estiver `Concluído` ou `Cancelado` | política do portfólio |
| RN-002 | Todo projeto deve ter um dono (`owner`) válido | integridade |
| RN-003 | Período do projeto: `start <= end` | invariante de domínio |
| RN-004 | Membro não pode ser duplicado na mesma equipe | unicidade |
| RN-005 | Tag de tecnologia normalizada (trim, minúsculas, sem duplicatas) | consistência |
| RN-006 | Somente `admin` cria/edita usuários e altera roles | segurança |
| RN-007 | Senha nunca é persistida em texto puro (hash) | segurança |
| RN-008 | Erros de domínio retornam **lista completa** (`DomainErrors`), nunca apenas o primeiro | padrão do repo |
| RN-009 | Toda entrada é validada por Value Objects antes da persistência | DDD |

## Dúvidas / Pendências (T07)

- Auth: identidade própria (JWT/RBAC) no MVP — sem skill `config-auth-rs`; implementar com `core-*-rs` + `backend-*`.
- Migrações: `sqlx` puro ou `sqlx-cli` no CI? (decidir na Fase 2)
- Seed das 20 ideias: arquivo JSON versionado (`seed/ideas.json`).
- Métricas: `axum-prometheus` vs implementação manual? (decidir na Fase 1/2)
