# Notas Operacionais — Portfolio Hub

> Fase 1 (DDD) · Complementa `ddd-strategic-model.md` e `ddd-tactical-model.md`.
> Contém: topologia recomendada + justificativa, análise das 4 dimensões, mapeamento BC → módulo → skill, prioridade de implementação, decisões T06 e pendências T07.

---

## 1. Topologia Recomendada

**Decisão: Monólito modular** — **um workspace Cargo único**, com **um módulo por Bounded Context** dentro de `crates/api`, comunicação **in-process via portas (traits)** e **referências por ID** entre BCs. Banco Postgres **único com schema/migrations por módulo**.

```
portfolio-base/                     (workspace Cargo)
├─ Cargo.toml                       # members: shared-kernel, api, web-leptos, mobile-dioxus, mock-protheus
├─ crates/
│  ├─ shared-kernel/                # DomainResult, Entity, ValueObject, UseCase
│  ├─ api/                          # Axum :4000
│  │  └─ src/
│  │     ├─ modules/
│  │     │  ├─ catalog/             # BC-01 (Core)     domain/application/infrastructure/interfaces
│  │     │  ├─ showcase/            # BC-02 (Supporting)
│  │     │  ├─ identity/            # BC-03 (Generic)
│  │     │  └─ ml_pricing/          # BC-04 (Core — precificador ML, complemento EP-107; a criar)
│  │     ├─ telemetry/              # Observability enabler (/health, /metrics, OTel)
│  │     ├─ openapi/                # utoipa aggregator (/docs)
│  │     └─ auth_guard/             # middleware JWT de borda
│  ├─ web-leptos/                   # Leptos SSR :3000 (admin + showcase público)
│  ├─ mobile-dioxus/                # Dioxus iOS/Android (fase posterior)
│  └─ mock-protheus/                # Axum mock (R1)
├─ migrations/                      # sqlx (por módulo)
├─ docker-compose.yml               # Postgres + Redis + mock-protheus
└─ docs/
```

### Justificativa
| Critério | Situação do Portfolio Hub | Favorece |
|---|---|---|
| Equipe | ~4 pessoas (dono + equipe pequena) | **Monólito modular** |
| Cadência de deploy | MVP e releases únicas por timebox | **Monólito modular** |
| Escala | carga baixa (portfólio/vitrine) | **Monólito modular** |
| Maturidade do domínio | ainda explorando (greenfield, MVP) | **Monólito modular** |
| Complexidade operacional | evitar service mesh/K8s prematuro | **Monólito modular** |

**Fronteiras prontas para extrair serviços:** módulos isolados por BC, comunicação por portas/ID, sem acesso a tabelas de outro módulo. Se um BC crescer (ex.: Catalog com IA/preditivo), extrai-se como serviço sem reescrever o domínio (Strangler Fig). **Microserviços agora = complexidade sem evidência** — rejeitado (ver DEC-001).

### Banco de dados
- **Um Postgres**, com **ownership por módulo**: cada BC tem suas migrations e não acessa tabelas de outro. Vínculos entre BCs são por **ID** (FK lógica), nunca join direto cross-BC. Isso preserva a extração futura (schema/DB por serviço).

---

## 2. Análise das 4 Dimensões

### 2.1 Pessoas
- **Risco:** equipe pequena (4) e dependência de pessoas-chave (bus factor) — perfil solo/sênior.
- **Recomendação:** monólito modular para reduzir carga cognitiva e operacional; documentar em `AGENTS.md` por crate; tasks inside-out para onboarding previsível.

### 2.2 Informação e Tecnologia
- **Risco LGPD/segurança:** dados pessoais de usuários (nome/e-mail) e segredos (JWT). RNF-005/006/007 (hash, segredos via env, exclusão sob demanda).
- **Mitigação:** `PasswordHasher` (Argon2/bcrypt) atrás de porta; JWT com `exp`; segredos em env/CI secrets; sem credenciais reais (Protheus mock). Auditoria via eventos internos.
- **Sustentabilidade:** stack Rust única (backend/web/mobile) reduz divergência de linguagem; `shared-kernel` versionado no workspace.

### 2.3 Parceiros e Fornecedores
- **Dependência externa:** Protheus (ERP). **No MVP não há integração real** — só mock (`crates/mock-protheus`). Sem risco de fornecedor no MVP.
- **R1:** Gateway consumirá o mock/Protheus via **ACL**; isolar contrato para trocar por Protheus real sem mexer no domínio.
- **Observabilidade/metrics:** crates open-source (`axum-prometheus`, `opentelemetry`) — sem custo de fornecedor; risco de mudança de API de crate mitigado por wrapper.

### 2.4 Fluxos de Valor e Processos
- O catálogo **elimina o gargalo de planilhas/wikis dispersas** (não é apenas "digitalizar" um gargalo) — consolida fonte única de projetos/equipes/tecnologias.
- Showcase automatiza a **narrativa de arquitetura** para recrutadores/CTOs (vitrine viva), evitando slides manuais.
- **Atenção:** dashboard de saúde precisa de modelo de leitura eficiente (RNF-001 p95 < 200ms em 10k) → **query SQL agregada**, não carregar todos os aggregates em memória.

### 2.5 Complemento — Precificador/Auditor Mercado Livre (BC-04 `ml-pricing`, EP-107)
| Dimensão | Análise | Decisão/mitigação |
|---|---|---|
| **Pessoas** | Dono é o operador e validador (vendedor ML + drop); equipe pequena; planilha atual é conhecimento tácito na cabeça/arquivo do dono | Validar hipóteses no gate T10/T11; docs de discovery (`elicitation.md`, `requirements.md`) com exemplos numéricos; sem multi-tenant/owner no MVP |
| **Informação e Tecnologia** | Cálculo financeiro exige determinismo (sem `f64`); dados fiscais (`NCM`/`EAN`/`CSOSN`) não podem ser inventados; planilha real pode conter dados de fornecedor (LGPD) | Centavos `i64` + bps `u32`; `TaxData` sem default; amostras/fixtures sintéticas; importação somente leitura com validação acumulada |
| **Parceiros e Fornecedores** | Mercado Livre e fornecedores sem contrato/API estável; escrita no ML fora do MVP; sem integração Protheus | ACL de entrada via CSV; porta futura `MarketplaceCatalogPort` apenas de leitura; nenhuma chamada de escrita/campanha (RN-019) |
| **Fluxos de Valor e Processos** | Planilha de margens tem retrabalho/erro de fórmula e dificulta achar divergências; objetivo é substituí-la pela tela do Hub | Fluxo importar/CRUD → painel de margens → detalhe/simulação → relatório de divergências; critério de pronto objetivo |

---

## 3. Mapeamento BC → Módulo → Skill de scaffold

| BC / enabler | Módulo no código | Skill de scaffold | Observação |
|---|---|---|---|
| shared-kernel | `crates/shared-kernel` | `config-shared-core-rs` | `DomainResult`, `Entity`, `VO`, `UseCase` (não redefinir `Result`) |
| **BC-01 Catalog** | `crates/api/src/modules/catalog` | `config-new-module-rs` | Core; skills `core-*-rs` + `backend-data-rs`/`backend-controller-rs` |
| **BC-02 Showcase** | `crates/api/src/modules/showcase` | `config-new-module-rs` | Supporting; reutiliza `core-*-rs`; inclui a capability `protheus-track` (EP-106, DEC-020) |
| **BC-03 Identity** | `crates/api/src/modules/identity` | `config-new-module-rs` | **Sem `config-auth-rs`** → `core-*-rs` + `backend-controller-rs` |
| **BC-04 ml-pricing** | `crates/api/src/modules/ml_pricing` | `config-new-module-rs` | Core do precificador ML (EP-107); `core-*-rs` + `backend-data-rs`/`backend-controller-rs`; web `features/ml-pricing` (Leptos); sem mobile (DEC-021/DEC-030) |
| OpenAPI enabler | `crates/api` (`openapi`) | `api-docs-rs` | transversal |
| Observability enabler | `crates/api` (`telemetry`) | `config-cicd-rs` + middleware | transversal |
| Auth guard | `crates/api` (`auth_guard`) | `backend-controller-rs` (middleware) | transversal |
| Web admin | `crates/web-leptos` | `config-project-leptos` + `config-shared-web-leptos` + `frontend-*-leptos` | consome API |
| Mobile | `crates/mobile-dioxus` | `config-mobile-dioxus-rs` + `core-dioxus-*` + `backend-dioxus-api-client-rs` | fase posterior |
| Mock Protheus | `crates/mock-protheus` | `config-new-module-rs` (crate novo) | R1 |
| Infra | `migrations/`, `docker-compose.yml`, `.github/workflows/` | `config-sqlx-rs`, `config-docker-rs`, `config-cicd-rs`, `config-dioxus-cicd-rs` | EP-000 |

### Ordem inside-out por BC (skills)
`domain:vo` (`core-value-object-rs`) → `domain:entity` (`core-entity-rs`) → `domain:service` (`core-domain-service-rs`) → `domain:repository` (`core-repository-rs`) → `app:dto` (`core-dto-rs`) → `app:usecase` (`core-use-case-rs`) → `app:query` (`core-query-cqrs-rs`) → `infra:persistence` (`backend-data-rs`) → `infra:migration` (`config-sqlx-rs`) → `interface:controller` (`backend-controller-rs`) → `interface:docs` (`api-docs-rs`) → `web-leptos` (`frontend-*-leptos`) → `mobile-dioxus` (`core-dioxus-*`).

---

## 4. Prioridade de Implementação

> **Core primeiro, inside-out.** Dependências: `shared-kernel` e bootstrap são pré-requisitos de tudo; Identity é pré-requisito de rotas protegidas (mas pode ser construído em paralelo ao domínio do Catalog).

| Ordem | Entrega | Justificativa |
|---|---|---|
| 1 | **EP-000 Bootstrap** (workspace, `shared-kernel`, `api`, `web-leptos`, docker-compose, CI) | gate do MVP; sem base não há nada |
| 2 | **BC-03 Identity (fino)** — Register/Login/Me + JWT + RBAC básico | habilita guard de todas as rotas; Generic mas pré-requisito |
| 3 | **BC-01 Catalog (Core)** — VOs → Project/Team/Technology → use cases → queries → adapter → controller → docs → web | **maior valor de domínio**; RN-001..RN-005 |
| 4 | **BC-02 Showcase (Supporting)** — seed 20 ideias + leitura/edição + web público | vitrine sobre o catálogo; depende de Catalog (`ProjectRef`) |
| 5 | Enablers finais — `/docs` consolidado, `/metrics`, traces, CI E2E | RF-012/013; RNF |
| 6 | **R1** (Gateway, Bulk, Feature Flags, PDF, Observability avançada) | após MVP |
| 7 | **Complemento — EP-107 Precificador/Auditor ML (BC-04 `ml-pricing`)** | MVP nº 1 do complemento; após discovery/backlog aprovados (`ml-pricer-mvp`), via change `ep-107-ml-pricer` |

> **Nota:** Identity é Generic, mas entra **antes** do Catalog **como enabler de autenticação**. A regra "Core primeiro" aplica-se ao domínio de negócio (Catalog), não à infraestrutura de acesso.

---

## 5. Decisões Arquiteturais (T06)

### DEC-001 — Topologia: monólito modular
- **ID:** DEC-001 · **Data:** 2026-12-11 · **Tema:** Topologia de implantação
- **Contexto:** Greenfield, equipe ~4, domínio em exploração. Alternativas: monólito modular vs microserviços.
- **Decisão:** **Monólito modular** em workspace Cargo único, módulo por BC, comunicação in-process via portas, referências por ID, Postgres com ownership por módulo.
- **Motivação:** menor complexidade operacional; cadência única de deploy; escala uniforme; mantém fronteiras para extração futura (Strangler Fig).
- **Participantes/Aprovadores:** ddd-lead / dono do portfólio (plano mestre §6).
- **Impactos:** seeds de scaffold por BC; CI único; banco único com schemas por módulo; migração para microserviços fica como opção (não estratégia).
- **Ações decorrentes:** garantir portas entre BCs e proibir join cross-BC; lint de dependência de camada (`skills-standards §11`).

### DEC-002 — Showcase como Bounded Context próprio
- **ID:** DEC-002 · **Data:** 2026-12-11 · **Tema:** Fronteira de BC
- **Contexto:** RF-009 (catálogo das 20 ideias como vitrine). Alternativas: (A) BC Showcase (Supporting); (B) entidade dentro do Catalog; (C) subdomínio agrupado (N:1).
- **Decisão:** **(A) BC-02 Showcase próprio**, com `ShowcaseEntry` como aggregate root e `ProjectRef` (ID) para o Catalog.
- **Motivação:** aggregate/invariantes próprios (nº da ideia, release, README em `Done`); ritmo de escrita distinto (seed + edições) vs CRUD do Catalog; linguagem distinta ("Entrada/Ideia" vs "Projeto"); mantém o Core focado em saúde do portfólio.
- **Participantes:** ddd-lead / dono.
- **Impactos:** um módulo a mais; small overhead de comunicação (projeta a vitrine sobre o Catalog).
- **Ações decorrentes:** porta `ProjectLookupPort` (Catalog→Showcase) e seed `seed/ideas.json`.

### DEC-003 — Identity como BC Generic (build)
- **ID:** DEC-003 · **Data:** 2026-12-11 · **Tema:** Auth/RBAC
- **Contexto:** RF-010/011. Não existe skill `config-auth-rs`. Alternativas: contratar/Auth0 (buy) vs build interno Rust.
- **Decisão:** **BC-03 Identity próprio (Generic, build)** no módulo `identity`, JWT + RBAC, implementado via `core-*-rs` + `backend-controller-rs`. Hashing/JWT atrás de portas (`PasswordHasher`, `TokenIssuer`).
- **Motivação:** stack Rust única; controle total da identidade; evitar dependência de fornecedor no MVP; Reuso das skills de core/backend.
- **Impactos:** mais trabalho que uma auth pronta; exige testes de segurança (RN-006/007, RNF-004/005).
- **Ações decorrentes:** consumir Identity via OHS (token/claims) e `UserDirectoryPort` (owner válido).

### DEC-004 — OpenAPI e Observability como enablers transversais (não BCs)
- **ID:** DEC-004 · **Data:** 2026-12-11 · **Tema:** Capacidades transversais
- **Contexto:** RF-012 (docs) e RF-013 (observability). Alternativas: enabler transversal vs BC "Documentation"/"Monitoring".
- **Decisão:** tratá-los como **enablers**, sem modelo de domínio: OpenAPI via `utoipa` (anotações nos DTOs/controllers + `/docs`); Observability via middleware `tower` (`/health`, `/metrics`, OTel).
- **Motivação:** não têm linguagem/regra de negócio; são cross-cutting; criar BC para eles inflaria o modelo e violaria a coesão.
- **Impactos:** `/docs` e `/metrics` no `crates/api`; cada BC contribui com schemas/rotas.
- **Ações decorrentes:** agregador de OpenAPI central; middleware de telemetria na borda.

### DEC-005 — Catalog ↔ Identity por ID + porta de validação
- **ID:** DEC-005 · **Data:** 2026-12-11 · **Tema:** Integração entre BCs
- **Contexto:** RN-002 exige dono válido; Catalog e Identity são BCs distintos.
- **Decisão:** Catalog guarda `OwnerId` (referência por ID) e valida existência via `UserDirectoryPort` no create/assign; **nunca** faz join direto na tabela de usuários.
- **Motivação:** baixo acoplamento; preserva extração futura; evita violação de fronteira.
- **Impactos:** validação síncrona leve; possível consistência eventual se Identity cair (mitigar com checagem otimista à criação).
- **Ações decorrentes:** implementar `UserDirectoryPort` no módulo identity, exposto ao catalog.

### DEC-006 — `Member` como entity interna do aggregate `Team`
- **ID:** DEC-006 · **Data:** 2026-12-11 · **Tema:** Modelagem tática
- **Contexto:** RF-004 (equipes + membros) e RN-004 (membro único na equipe).
- **Decisão:** `Member` é **entity interna do aggregate `Team`** (não aggregate root independente).
- **Motivação:** membros só têm sentido no contexto da equipe; a invariante de unicidade é local à equipe; transações menores.
- **Impactos:** uma pessoa em duas equipes vira dois `Member` (por design); ver PEND-002.
- **Ações decorrentes:** validar semântica de identidade de membro (e-mail) com o dono.

### DEC-007 — Vínculos N:N por referência de ID no `Project`
- **ID:** DEC-007 · **Data:** 2026-12-11 · **Tema:** Modelagem tática
- **Contexto:** RF-005/006 (projeto ↔ tecnologia/equipe N:N).
- **Decisão:** `Project` mantém `Set<TeamId>` e `Set<TechId>` (referências por ID); sem aggregate de link dedicado no MVP.
- **Motivação:** vínculo é atributo do projeto; N:N resolvido na raiz do projeto; evita aggregate anêmico.
- **Impactos:** adicionar vínculo carrega o aggregate `Project`; aceitável na escala do portfólio.
- **Ações decorrentes:** métodos idempotentes `link_*`/`unlink_*`.

### DEC-008 — RBAC aplicado na aplicação/borda, não na entidade
- **ID:** DEC-008 · **Data:** 2026-12-11 · **Tema:** Segurança
- **Contexto:** RN-006 (só admin gerencia usuários/roles).
- **Decisão:** autorização aplicada no **handler/use case** via `RbacPolicy` + guard de borda; a entidade `User` só expõe `assign_role`.
- **Motivação:** autorização depende de contexto (quem chama) e não é invariante intrínseca do usuário; mantém o domínio puro.
- **Impactos:** testes E2E de 403 obrigatórios.
- **Ações decorrentes:** `RbacPolicy::can(role, action)` + guard.

### DEC-009 — Protheus mock como upstream externo (ACL no R1)
- **ID:** DEC-009 · **Data:** 2026-12-11 · **Tema:** Integração externa
- **Contexto:** RF-014; sem credenciais reais.
- **Decisão:** `crates/mock-protheus` (Axum) simula Protheus; no **MVP é Separate Ways**; no **R1 o Gateway consome via ACL**.
- **Motivação:** demonstração sem risco/credencial; isola o modelo Protheus do domínio.
- **Impactos:** nenhum acoplamento no MVP; contrato documentado para o R1.
- **Ações decorrentes:** modelar ACL no épico Gateway (R1), não no MVP.

### DEC-010 — Identity como OHS + Conformist para token/claims
- **ID:** DEC-010 · **Data:** 2026-12-11 · **Tema:** Context Map
- **Contexto:** Catalog/Showcase consomem autenticação.
- **Decisão:** Identity expõe **OHS** (endpoints de auth + formato de JWT) e os demais BCs são **Conformist** ao token/claims padrão (sem tradução).
- **Motivação:** formato de token é contrato estável e amplamente conhecido; evita ACL desnecessária.
- **Impactos:** mudança no formato de claims exige coordenação (contrato publicado).
- **Ações decorrentes:** documentar claims (`sub`, `role`, `exp`) no OpenAPI.

### DEC-011 — Matriz de `ProjectStatus` e transições (resolve PEND-001)
- **ID:** DEC-011 · **Data:** 2026-12-11 · **Tema:** Ciclo de vida do projeto
- **Contexto:** RN-001 exige status para arquivamento; faltava a matriz de transições.
- **Decisão:** `ProjectStatus = Planned → InProgress → Completed/Cancelled → Archived`. Transições **somente para frente**; `Archived` é **terminal** (reabertura futura via T08).
- **Motivação:** estados claros e sem reabertura acidental; alinha a UI de arquivamento.
- **Participantes/Aprovadores:** dono do portfólio.
- **Impactos:** `Project::change_status(to)` valida transição; botão "Arquivar" só em `Completed/Cancelled`.
- **Ações decorrentes:** testes unitários de transição + E2E de arquivamento.

### DEC-012 — Membro único por e-mail normalizado dentro da equipe (resolve PEND-002)
- **ID:** DEC-012 · **Data:** 2026-12-11 · **Tema:** Unicidade de membro
- **Contexto:** RN-004 não definia a chave de unicidade nem multi-equipe.
- **Decisão:** Membro é único **por e-mail normalizado dentro da equipe**; a mesma pessoa pode participar de N equipes (Member interno ao Team). RN-004 aplica-se **por equipe**.
- **Motivação:** e-mail é identidade natural e estável; Member interno simplifica o aggregate.
- **Participantes/Aprovadores:** dono.
- **Impactos:** `Team::add_member` deduplica por `MemberEmail`; sem tabela global de membros.
- **Ações decorrentes:** teste unitário de dedupe + E2E.

### DEC-013 — Validação síncrona do owner via `UserDirectoryPort` (resolve PEND-003)
- **ID:** DEC-013 · **Data:** 2026-12-11 · **Tema:** Integração Catalog↔Identity
- **Contexto:** RN-002 exige dono válido; havia dúvida síncrono vs eventual.
- **Decisão:** Validação **síncrona** no create/assign via `UserDirectoryPort`; falha com a **lista completa** de `DomainErrors` se owner inexistente.
- **Motivação:** integridade forte do dono; consistência imediata no cadastro.
- **Participantes/Aprovadores:** dono.
- **Impactos:** chamada leve in-process entre módulos; sem join cross-BC.
- **Ações decorrentes:** implementar `UserDirectoryPort` no módulo identity; testar caminho de erro.

### DEC-014 — ShowcaseEntry em `Done` exige README + demo link (resolve PEND-004)
- **ID:** DEC-014 · **Data:** 2026-12-11 · **Tema:** Invariante do Showcase
- **Contexto:** Sup-01 definia apenas README obrigatório em `Done`.
- **Decisão:** `status == Done` exige **README + link de demonstração** obrigatórios.
- **Motivação:** a vitrine só é útil com narrativa e demo acessível.
- **Participantes/Aprovadores:** dono.
- **Impactos:** `ShowcaseEntry::publish()` valida ambos; seed deve prever links.
- **Ações decorrentes:** testes unitários de publish + E2E da edição.

### DEC-015 — `web-leptos` consome a API Axum via HTTP (resolve PEND-007)
- **ID:** DEC-015 · **Data:** 2026-12-11 · **Tema:** Arquitetura de apresentação
- **Contexto:** PEND-007: SSR in-process vs HTTP.
- **Decisão:** `web-leptos` consome a **API Axum via HTTP** usando `frontend-repository-leptos` (reqwest/server fns); **não** chama domínio in-process.
- **Motivação:** web como cliente; API como fonte da verdade; preserva extração/deploy independente e o mesmo contrato para o mobile futuro.
- **Participantes/Aprovadores:** ddd-lead/dono.
- **Impactos:** tasks `interface:repository` obrigatórias; erros HTTP preservam `{errors:[...]}` (RN-008).
- **Ações decorrentes:** mapear `DomainErrors`→DTO HTTP e exibir lista no web.

### DEC-016 — `Technology` como catálogo global normalizado (resolve PEND-008)
- **ID:** DEC-016 · **Data:** 2026-12-11 · **Tema:** Modelo de tecnologia
- **Contexto:** RN-005 exigia tag normalizada; faltava escopo (global vs por projeto).
- **Decisão:** `Technology` é **catálogo global normalizado** (`TechTag` normalizada, reutilizável, unicidade global).
- **Motivação:** reuso e consistência; evita duplicação de tags equivalentes.
- **Participantes/Aprovadores:** dono.
- **Impactos:** índice único em `technologies.tag`; `Project` referencia `TechId`.
- **Ações decorrentes:** migration com unique index; teste de duplicata.

### DEC-017 — Eventos de domínio no MVP do Catalog como structs (sem bus)
- **ID:** DEC-017 · **Data:** 2026-12-13 · **Tema:** Eventos de domínio
- **Contexto:** o modelo tático (§1.5) previa `ProjectArchived` publicado em fila in-process, mas o Identity (EP-001) só modela eventos como structs, sem bus/publicador, e o broker só entra no R2.
- **Decisão:** no MVP, `ProjectArchived`/`ProjectStatusChanged` são **structs em `catalog/domain/events.rs`**, sem bus nem publicação; o use case constrói o evento mas não o despacha. A publicação (in-process ou broker) fica para o R2.
- **Motivação:** evitar infraestrutura de eventos sem consumidor cross-context no MVP; manter coerência com o Identity.
- **Participantes/Aprovadores:** dono.
- **Impactos:** `§1.5` do tático passa a "struct apenas no MVP"; nenhuma dependência de mensageria.
- **Ações decorrentes:** testes de construção do evento; reavaliar bus quando EP-003/R2 precisar reagir.

### DEC-018 — Autorização dos endpoints de Catalog
- **ID:** DEC-018 · **Data:** 2026-12-13 · **Tema:** Segurança/API
- **Contexto:** RF-011 (RBAC) cobre usuários/roles, mas não diz como proteger as rotas do Catalog (criar/editar/arquivar/listar).
- **Decisão:** todos os endpoints de Catalog exigem Bearer JWT (extractor `AuthUser`); usuários autenticados `admin` **ou** `member` podem criar/editar/arquivar/vincular. Não há escopo por dono individual no MVP; sem token → 401.
- **Motivação:** fecha a lacuna de autorização de forma simples e consistente com o extractor já existente no Identity.
- **Participantes/Aprovadores:** dono.
- **Impactos:** handlers do Catalog recebem `AuthUser`; testes de 401 sem token.
- **Ações decorrentes:** aplicar extractor em todos os controllers; E2E de acesso não autenticado.

### DEC-019 — Concorrência de vínculos no MVP (last-writer-wins)
- **ID:** DEC-019 · **Data:** 2026-12-13 · **Tema:** Consistência/persistência
- **Contexto:** `ProjectRepository::save` faz read-modify-write do aggregate e regrava o conjunto de vínculos (delete+insert) sem versionamento.
- **Decisão:** aceitar **last-writer-wins** no MVP; a integridade de **duplicidade** é garantida pelas PKs compostas/`UNIQUE`. Optimistic locking (`version`) fica para quando houver concorrência real (R2).
- **Motivação:** escala baixa e operações administrativas; evita complexidade prematura.
- **Participantes/Aprovadores:** dono.
- **Impactos:** dois vínculos distintos concorrentes podem perder um (janela rara); documentado como trade-off conhecido.
- **Ações decorrentes:** reavaliar `version`/lock por projeto se surgirem perdas observadas.

### DEC-020 — Trilha Modernização Protheus no Showcase (EP-106)
- **ID:** DEC-020 · **Data:** 2026-12-29 · **Tema:** Vitrine/contexto Showcase + ACL mock Protheus
- **Contexto:** plano de complemento propõe a trilha "Modernização Protheus" ligando ideias ↔ skills Protheus ↔ prova real; as 20 ideias existentes usam `idea_number` `1..=20` e o `mock-protheus` só tinha GETs estáticos.
- **Decisão:** (a) manter a trilha como capability `protheus-track` **dentro do BC-02 Showcase** (não criar novo BC), com 4 novas entradas `21..24` e `ShowcaseTrack` (`Portfolio`/`Protheus`) imutável, `IdeaNumber` `1..=24`, seed de 24 entradas e migration aditiva `0009_showcase_protheus_track.sql`; (b) catálogo curado `seed/protheus_track.json` (problema/método/prova) composto com as entradas `21..24`; (c) prova viva sem cache via `ProtheusTrackProofPort` + `HttpProtheusTrackProofAdapter` (ACL HTTP ao mock, reutilizando `MOCK_PROTHEUS_URL` de `GatewaySettings`, timeout de 3s, `traceparent`), com `proof.status=Available|Unavailable` e HTTP 200 mesmo com mock fora; (d) mock ganha `POST /mock/protheus/pedidos` idempotente por `Idempotency-Key` (estado em memória) e `POST /mock/protheus/fiscal/validar` (`NCM`/`EAN`/`CSOSN` sempre da fonte, `422` em ausência/invalidade); (e) web `/protheus` público e filtro de trilha no Showcase; mobile ajustado para `1..=24` + `track` no detalhe.
- **Motivação:** entregar o critério de pronto "visitante entende problema → método → prova em uma tela" sem criar mais um BC nem acoplar domínio ao ERP; a trilha reutiliza o aggregate/read model do Showcase e isola a dependência externa na porta/ACL.
- **Participantes/Aprovadores:** dono do portfólio.
- **Impactos:** `idea_number` passa a `1..=24` (rollback operacional exige remover `21..24` antes de voltar o código anterior); `track` é aditivo e imutável; a rota pública `/api/protheus-track` executa 5 chamadas ao mock por acesso (aceito na vitrine local); mobile passa a aceitar `21..24`.
- **Ações decorrentes:** manter `seed/protheus_track.json` versionado; se um dia houver API real do Protheus, trocar o adapter sem alterar a porta/Showcase; monitorar via span `protheus_track_proof` e métricas por rota.

### DEC-021 — BC `ml-pricing` no monólito modular (EP-107, complemento MVP nº 1)
- **ID:** DEC-021 · **Data:** 2026-12-30 · **Tema:** Fronteira do BC do precificador
- **Contexto:** o plano de complemento propõe o precificador/auditor Mercado Livre como MVP nº 1; faltava fixar BC, módulo, rota e superfície web.
- **Decisão:** criar **BC-04 `ml-pricing`** (Core do produto precificador) como módulo `crates/api/src/modules/ml_pricing` no monólito modular, rota `/api/pricing`, tag `ml-pricing` no OpenAPI e feature web `features/ml-pricing` (Leptos).
- **Motivação:** domínio/vocabulário/regras próprias (margem/tarifa/frete/divergência) e superfície API+Web sem misturar com o catálogo do Hub (DEC-001/DEC-022).
- **Participantes/Aprovadores:** dono do portfólio + `domain-architect`.
- **Impactos:** novo módulo/schema (migration futura `0010_ml_pricing_offers.sql`); sem alteração nos BCs existentes; implementação na change `ep-107-ml-pricer` após `ml-pricer-mvp`.
- **Ações decorrentes:** seguir `config-new-module-rs` → `core-*-rs` → `backend-data-rs`/`backend-controller-rs` → `api-docs-rs` → `frontend-*-leptos`.

### DEC-022 — Subdomínio SD-07 Core e relações do BC-04
- **ID:** DEC-022 · **Data:** 2026-12-30 · **Tema:** Subdomínio/context map
- **Contexto:** definir se o precificador é BC novo ou capability de Catalog, e como conversa com Identity/Catalog/externos.
- **Decisão:** subdomínio **SD-07 Precificação/Auditoria Mercado Livre** como **Core do produto precificador** (BC-04, 1:1); **Identity OHS/Conformist** (`AuthUser`); **Catalog Separate Ways** no MVP (sem vínculo/join; futura referência por ID via `ProjectLookupPort`/`ProjectRef`); planilha/CSV via **ACL** de importação; Mercado Livre apenas porta futura de **leitura** (fora do MVP); Protheus Separate Ways.
- **Motivação:** preservar fronteiras e a opção de extração futura; evitar acoplamento prematuro a Catalog/ML (DEC-001/DEC-005).
- **Participantes/Aprovadores:** dono + `domain-architect`.
- **Impactos:** cartografia atualizada em `ddd-strategic-model.md` §3/§4/§5.4; nenhum dado de outro BC compartilhado.
- **Ações decorrentes:** validar vínculo ao Catalog no gate (PEND-016); se confirmado, T08/T09.

### DEC-023 — Modelagem monetária determinística
- **ID:** DEC-023 · **Data:** 2026-12-30 · **Tema:** Representação de dinheiro/percentual
- **Contexto:** planilha usa decimais; `f64` introduz erro de arredondamento em margem/preço.
- **Decisão:** dinheiro em **centavos `i64`** (BRL) e percentuais/tarifa/margem em **basis points `u32`** (10.000 = 100%); aritmética inteira com `i128` intermediário; arredondamento **half-up** `[suposição]` (PEND-018); **`f64` proibido** em cálculo/financeiro.
- **Motivação:** determinismo, testes estáveis e ausência de `NaN`/infinito.
- **Participantes/Aprovadores:** dono + `domain-architect`.
- **Impactos:** VOs `Money`/`BasisPoints`; colunas `*_cents`/`*_bps`; contrato HTTP em centavos/bps.
- **Ações decorrentes:** confirmar arredondamento no gate; testes com cenários A–F e tolerância de 1 bp.

### DEC-024 — Fórmula provisória de margem e preço sugerido (`[suposição]`)
- **ID:** DEC-024 · **Data:** 2026-12-30 · **Tema:** Regras de cálculo
- **Contexto:** fórmula exata da planilha do dono não foi validada (PEND-009/010/012).
- **Decisão:** adotar como hipótese: `você recebe = preço − tarifa − frete`; `lucro = você recebe − custo`; `margem = lucro / preço de venda`; `preço sugerido = (custo + frete + tarifa fixa) / (1 − tarifa % − margem alvo)`; denominador ≤ 0 → `DomainErrors`; impostos fora do MVP (PEND-011).
- **Motivação:** permite modelar VOs/domain services/testes e o backlog sem bloquear; hipótese fica explícita para validação no gate T10/T11.
- **Participantes/Aprovadores:** dono (validação pendente).
- **Impactos:** `MarginCalculator`/`PricingPolicy`; RN-011/RN-012/RN-013; cenários A–H.
- **Ações decorrentes:** validar com exemplos reais (PEND-017); mudança de fórmula após o gate entra por T08/T09.

### DEC-025 — Dados fiscais sempre da fonte, sem default
- **ID:** DEC-025 · **Data:** 2026-12-30 · **Tema:** Dados fiscais
- **Contexto:** plano exige "valor fiscal nunca inventado" (`NCM`/`EAN`/`CSOSN`).
- **Decisão:** `TaxData` opcional (`Ncm`/`Ean`/`Csosn`), validado por formato quando presente `[suposição]` (PEND-014); campo vazio = ausente (`None`/`NULL`), **nunca** valor padrão/derivado; ausência gera divergência `MissingTaxData`; formato inválido é rejeitado na entrada/importação (`InvalidTaxData` reservado ao diagnóstico).
- **Motivação:** confiabilidade fiscal e coerência com o mock Protheus (EP-106).
- **Participantes/Aprovadores:** dono.
- **Impactos:** VOs `Ncm`/`Ean`/`Csosn`; RN-015; importação; `DivergencePolicy`.
- **Ações decorrentes:** confirmar formatos/obrigatoriedade no gate; testes de ausência/invalidade.

### DEC-026 — Importação assistida somente leitura via CSV
- **ID:** DEC-026 · **Data:** 2026-12-30 · **Tema:** Entrada de dados
- **Contexto:** substituir a planilha sem digitação manual; sem API oficial do ML estável no MVP.
- **Decisão:** importação assistida em `POST /api/pricing/import` (`multipart/form-data`, `text/csv`) com cabeçalho canônico de 11 colunas, validação acumulada por linha/coluna, `upsert` por `code` `[suposição]` e relatório de linhas rejeitadas; **somente leitura** — sem escrita/ajuste automático/campanhas no Mercado Livre; sem export CSV/PDF no MVP `[suposição]` (PEND-016).
- **Motivação:** v1 segura e barata; porta `OfferImportPort` isola o parser.
- **Participantes/Aprovadores:** dono.
- **Impactos:** RN-017; `OfferImportPort`/`ImportOffersUseCase`; web `/pricing/import`; limites `PRICING_IMPORT_MAX_BYTES`/`PRICING_IMPORT_MAX_ROWS`.
- **Ações decorrentes:** confirmar formato real da planilha (PEND-012) e upload vs colar/export (PEND-016).

### DEC-027 — Acesso autenticado compartilhado (sem owner/multi-tenant)
- **ID:** DEC-027 · **Data:** 2026-12-30 · **Tema:** Autorização/escopo
- **Contexto:** não estava definido se o precificador é por owner ou compartilhado.
- **Decisão:** todas as rotas exigem Bearer JWT (`AuthUser`); usuários `admin` e `member` podem ler/criar/editar/excluir/simular/importar; sem escopo por dono nem multi-tenant no MVP `[suposição]` (PEND-015); nenhuma rota pública.
- **Motivação:** consistente com DEC-018 (Catalog) e com o uso solo/equipe pequena do dono.
- **Participantes/Aprovadores:** dono (validação pendente).
- **Impactos:** RN-018; handlers com `AuthUser`; E2E 401.
- **Ações decorrentes:** confirmar no gate; se owner/multi-tenant entrar, T08/T09.

### DEC-028 — Eventos internos no BC-04 como structs (sem bus)
- **ID:** DEC-028 · **Data:** 2026-12-30 · **Tema:** Eventos de domínio
- **Contexto:** coerência com DEC-017 (eventos do Catalog como structs, sem bus).
- **Decisão:** `OfferUpdated` e `OfferDivergenceDetected` são **structs internas** em `ml_pricing/domain/events.rs`, sem publicação/broker no MVP.
- **Motivação:** sem consumidor cross-context claro no MVP; evita infraestrutura prematura.
- **Participantes/Aprovadores:** dono + `domain-architect`.
- **Impactos:** §7 do tático (eventos consolidados); nenhuma dependência de mensageria.
- **Ações decorrentes:** reavaliar bus quando houver consumidor real (R2).

### DEC-029 — Persistência com ownership de schema do BC-04
- **ID:** DEC-029 · **Data:** 2026-12-30 · **Tema:** Persistência/migrations
- **Contexto:** DEC-001 exige ownership de schema por BC e proíbe join cross-BC.
- **Decisão:** tabela `ml_pricing_offers` (schema próprio), migration `0010_ml_pricing_offers.sql`; colunas em centavos/bps; `code` único; `ncm`/`ean`/`csosn` nullable; sem FK/join cross-BC.
- **Motivação:** isolamento do BC e portabilidade futura.
- **Participantes/Aprovadores:** dono + `domain-architect`.
- **Impactos:** migration aditiva na implementação; read models CQRS com SQL do próprio schema.
- **Ações decorrentes:** criar migration apenas em `ep-107-ml-pricer`.

### DEC-030 — Web do precificador em Leptos SSR; mobile fora do MVP
- **ID:** DEC-030 · **Data:** 2026-12-30 · **Tema:** Superfícies de entrega
- **Contexto:** perfil de entrega do Hub e custo do mobile.
- **Decisão:** **API = Sim**, **Web admin = Sim** (`/pricing`, `/pricing/offers/new`, `/pricing/offers/{id}`, `/pricing/import`, `/pricing/divergences`; item "Precificador" no shell, `RequireAuth`), **Mobile = Não** no MVP.
- **Motivação:** o critério de pronto é substituir a planilha na operação do dono via web; mobile não agrega ao MVP.
- **Participantes/Aprovadores:** dono.
- **Impactos:** `delivery-profile.md`; `features/ml-pricing`; sem tasks mobile no EP-107.
- **Ações decorrentes:** cadeia `frontend-entity-leptos → usecase → repository → page → form-leptos` no backlog.

### DEC-031 — Contrato, OpenAPI e observabilidade do BC-04
- **ID:** DEC-031 · **Data:** 2026-12-30 · **Tema:** Contrato/telemetria
- **Contexto:** padrão do Hub (EP-004/EP-105) exige OpenAPI, métricas e spans por BC.
- **Decisão:** endpoints do BC em `/api/pricing/*` com Bearer JWT, erros `{errors:[...]}` (RN-008), OpenAPI tag `ml-pricing` em `/docs`, span `pricing_calculate`/`pricing_import` e contadores `pricing_*` em `/metrics`; limites de importação via env (`PRICING_IMPORT_MAX_BYTES`, `PRICING_IMPORT_MAX_ROWS`).
- **Motivação:** consistência com EPs existentes e requisito de vitrine técnica (RNF-019/021).
- **Participantes/Aprovadores:** dono + `domain-architect`.
- **Impactos:** `openapi`/`telemetry`/`config.rs` na implementação; E2E de contrato.
- **Ações decorrentes:** incluir nas tasks `interface:docs` e `quality` do EP-107.

---

## 6. Dúvidas e Pendências (T07)

| ID | Descrição | Tipo | Origem | Impacto se não resolver | Responsável | Prazo/Marco | Status |
|---|---|---|---|---|---|---|---|
| **PEND-001** | Definir matriz final de `ProjectStatus` e transições permitidas (Planned→InProgress→Completed/Cancelled→Archived) | Validação | RN-001 / RF-003 | **Alto** — afeta invariante de arquivamento e UI | dono do portfólio | Antes do backlog (Fase 2) | Resolvida (Fase 2 — Planned→InProgress→Completed/Cancelled→Archived; só para frente, Archived terminal; DEC-011) |
| **PEND-002** | RN-004: unicidade de membro por **e-mail** ou por **MemberId**? Uma pessoa em 2 equipes é o mesmo membro? | Dúvida | RN-004 / RF-004 | **Médio** — afeta `Member` interno e dedupe | dono | Fase 2 | Resolvida (Fase 2 — membro único por e-mail normalizado dentro da equipe; mesma pessoa em N equipes; DEC-012) |
| **PEND-003** | RN-002: `owner` precisa existir em Identity no momento da criação (síncrono) ou validação otimista/eventual? | Dúvida | RN-002 | **Médio** — acoplamento Catalog↔Identity | dono | Fase 2 | Resolvida (Fase 2 — validação síncrona via `UserDirectoryPort`; falha com lista completa de `DomainErrors`; DEC-013) |
| **PEND-004** | Sup-01: `ShowcaseEntry` em `Done` exige README + demo link obrigatórios? | Validação | RF-009 | Baixo/Médio — invariante do Showcase | dono | Fase 2 | Resolvida (Fase 2 — `Done` exige README + link de demonstração obrigatórios; DEC-014) |
| **PEND-005** | Métricas: `axum-prometheus` vs implementação manual; versão do crate e compatibilidade | Ação | nfr.md | Baixo — escolha de implementação | ddd-implementer | EP-000/Observability | Resolvida (Fase 3 — métricas Prometheus manuais em `crates/api/src/telemetry/metrics.rs`, sem `axum-prometheus`) |
| **PEND-006** | Migrações: `sqlx` puro (`sqlx::migrate!`) vs `sqlx-cli` no CI | Ação | requirements.md | Baixo — pipeline/CI | ddd-implementer | EP-000 | Aberta |
| **PEND-007** | `web-leptos` consome a API via HTTP (`reqwest`/server fns) ou chama o domínio in-process no SSR? | Dúvida | apresentação | **Médio** — define `frontend-repository-leptos` vs server fn direto | ddd-lead | Fase 2/3 | Resolvida (Fase 2 — `web-leptos` consome a API Axum via HTTP com `frontend-repository-leptos`; DEC-015) |
| **PEND-008** | Escopo de unicidade de `TechTag`: catálogo global de tecnologias vs tags livres por projeto | Dúvida | RN-005 | Baixo/Médio — modelo `Technology` | dono | Fase 2 | Resolvida (Fase 2 — `Technology` é catálogo global normalizado com unicidade global; DEC-016) |
| **PEND-009** | Margem calculada sobre o preço de venda ou sobre o "você recebe"? | Regra | RF-016 / RN-011 | **Alto** — muda fórmula, preço sugerido, divergência e testes | dono do portfólio | Gate T10/T11 (antes de `ep-107-ml-pricer`) | Aberta — `[suposição]` sobre preço de venda; próxima ação: confirmar com exemplos reais |
| **PEND-010** | Tarifa do ML percentual/fixa/ambas (por categoria/faixa)? Frete fixo por item/pedido/calculado? Há subsídio? | Regra | RF-016/017 / RN-011/012 | **Alto** — altera VOs `MarketplaceFee`/`ShippingCost` e fórmula | dono do portfólio | Gate T10/T11 | Aberta — `[suposição]` percentual + fixa; frete fixo por item; confirmar por categoria |
| **PEND-011** | Impostos entram no cálculo do MVP? | Escopo | plano/design | **Médio** — pode adicionar alíquota/campo e nova fórmula | dono do portfólio | Gate T10/T11 | Aberta — `[suposição]` fora do MVP; se entrar, T08/T09 |
| **PEND-012** | Formato exato da planilha (colunas/abas/fórmulas) e múltiplos custos por quantidade/faixa? | Validação | análise da planilha | **Alto** — define contrato de importação e VOs | dono do portfólio | Gate T10/T11 | Aberta — `[suposição]` CSV 11 colunas (`spreadsheet-analysis.md`); custo único; dono enviar amostra anonimizada |
| **PEND-013** | Critério de "divergência de anúncio" e severidades. | Regra | RF-019 / RN-016 | **Médio** — afeta relatório, UI e testes | dono do portfólio | Gate T10/T11 | Aberta — `[suposição]` RN-016 (Loss Critical; gap 500 bps High/Medium; MissingCost Medium; fiscal Low); confirmar limiares |
| **PEND-014** | Dados fiscais obrigatórios/formatos e origem (`NCM`/`EAN`/`CSOSN`). | Regra | RF-021 / RN-015 | **Médio** — validação de VOs e divergência | dono do portfólio | Gate T10/T11 | Aberta — `[suposição]` NCM 8, EAN GTIN 8/12/13/14, CSOSN 3 dígitos; todos opcionais, sem default; sempre da fonte |
| **PEND-015** | Precificador compartilhado ou por usuário/owner? Multi-tenant? | Decisão | RF-023 / RN-018 | **Médio** — afeta autorização, schema e queries | dono do portfólio | Gate T10/T11 | Aberta — `[suposição]` compartilhado `admin`/`member`, sem owner/multi-tenant (DEC-027) |
| **PEND-016** | Importação por upload/colar? Export CSV/PDF no MVP? Vínculo ao Catalog? | Decisão | RF-020 / RN-017 | **Médio** — afeta endpoints, web e escopo | dono do portfólio | Gate T10/T11 | Aberta — `[suposição]` upload CSV multipart; export fora; Catalog Separate Ways (DEC-026) |
| **PEND-017** | Quais exemplos reais de margem/preço viram testes de aceitação? | Validação | design/Open Questions | **Médio** — fixtures e critérios | dono do portfólio | Início de `ep-107-ml-pricer` | Aberta — `[suposição]` cenários A–H; dono trocar/adicionar com números reais anonimizados |
| **PEND-018** | Arredondamento e limites numéricos (centavos/bps). | Regra | RN-013 | **Baixo/Médio** — diferença de 1 centavo/bp | dono + `ddd-implementer` | Início de `ep-107-ml-pricer` | Aberta — `[suposição]` half-up determinístico inteiro; validar com cenários B/C |

> Nenhuma pendência **impede** o início do backlog de bootstrap (EP-000) e do scaffold de domínio (VOs/entities). Pendências de impacto **Alto/Médio** devem ser resolvidas/decididas na Fase 2 antes das stories correspondentes. **Complemento `ml-pricing`:** PEND-009..PEND-017 têm responsável, marco (gate T10/T11 ou início de `ep-107-ml-pricer`) e próxima ação; nenhuma crítica sem plano.

---

## 7. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|---|---|---|---|
| Auth sem skill pronta (`config-auth-rs` inexistente) → mais esforço/erros de segurança | Média | Alto | Seguir `core-*-rs`+`backend-controller-rs`; portas para hash/JWT; testes E2E de 401/403 e RNF-005 |
| Acoplamento Catalog↔Identity (owner) | Média | Médio | `UserDirectoryPort` + referência por ID (DEC-005); validar owner na criação |
| Duplicação de conceito entre Catalog "Projeto" e Showcase "Entrada" | Média | Médio | Fronteira explícita (DEC-002) + `ProjectRef` por ID; linguagem ubíqua separada |
| Dashboard de saúde lento ao crescer | Baixa | Médio | Query SQL agregada (CQRS read), RNF-001 p95<200ms |
| Monólito modular "vira" monólito em espaguete | Média | Alto | Lint de dependência de camada; proibir join cross-BC; portas entre módulos (DEC-001, RNF-011) |
| `web-leptos` × API (latência/duplicação) | Média | Baixo/Médio | Definir estratégia SSR (PEND-007) |
| Sem credenciais Protheus → mock divergente do real | Baixa | Médio | ACL no R1; contrato documentado e versionado |
| Fórmula/tarifa/frete do precificador divergente da prática do dono | Média | Alto | Validar com exemplos numéricos no gate T10/T11; hipóteses `[suposição]`/PEND-009/010/012; mudança após o gate via T08/T09 |
| Planilha real heterogênea (colunas, vírgula decimal, abas, fórmulas) | Média | Médio | Amostra anonimizada + contrato mínimo de importação + validação/relatório de erros |
| Dados fiscais incompletos/conflitantes | Média | Médio | `NCM`/`EAN`/`CSOSN` sempre da fonte, sem default; ausência/invalidade vira divergência/erro (RN-015) |
| Dependência de API do Mercado Livre sem contrato estável | Média | Médio | v1 somente leitura/importação CSV; porta futura só leitura; sem escrita/campanhas (RN-019) |
| Dispersão entre Hub, precificador ML e Protheus | Média | Médio | Foco no MVP nº 1 do plano; 20 ideias seguem vitrine; nada novo sem cliente pagante |
| LGPD/dados de fornecedor na planilha | Média | Médio | Não versionar planilha real; amostras/fixtures sintéticas (RNF-023) |
| Escopo/estimativa do precificador superestimado por hipóteses | Média | Médio | Gate T10/T11 antes de aprovar; dúvidas viram PEND/fora do MVP |

---

## 8. Veredito de prontidão (gate Fase 1 → Fase 2)

| Critério do gate | Situação |
|---|---|
| Subdomínios classificados (Core/Supporting/Generic) com estratégia | ✅ |
| Bounded Contexts com cardinalidade **justificada** (1:1) | ✅ (BC-01/02/03) |
| Context Map ASCII com relações tipadas, incl. Protheus upstream | ✅ |
| Linguagem ubíqua por BC (Projeto/Equipe/Membro/TechTag/Período/Status/Showcase/Owner/Role) | ✅ |
| Modelo tático por BC (VOs, entities, aggregates, invariantes, services, events, ports) | ✅ |
| Superfícies de entrega + apresentação Web/Mobile por BC | ✅ |
| RN-001..RN-009 cobertas como invariantes/regras explícitas | ✅ (§8.1 do tático; RN-010..RN-019 do BC-04 também) |
| Enablers (OpenAPI/Observability/Auth guard) e Protheus esclarecidos | ✅ (DEC-004, DEC-009) |
| Mapeamento artefato → skill Rust | ✅ (§9 do tático) |
| Topologia + justificativa + 4 dimensões | ✅ |
| T06 e T07 registrados | ✅ (DEC-001..DEC-031, PEND-001..PEND-018) |

**Veredito:** 🟢 **PRONTO para o `delivery-planner` (Fase 2)**, com a ressalva de que **PEND-001, PEND-002, PEND-003 e PEND-007** (impacto Alto/Médio) devem ser decididas no início da Fase 2, antes das stories de arquivamento, membros, owner e apresentação web. Nenhuma delas bloqueia o **EP-000 Bootstrap** nem o scaffold de domínio (VOs/entities).

### 8.1 Veredito do complemento — BC-04 `ml-pricing` (gate modelagem → backlog)
| Critério do gate | Situação |
|---|---|
| BC/subdomínio (`SD-07` Core → `BC-04 ml-pricing`) com cardinalidade 1:1 justificada | ✅ (DEC-021/DEC-022) |
| Context map (Identity OHS/Conformist; Catalog Separate Ways; planilha/ML via ACL somente leitura) | ✅ (`ddd-strategic-model.md` §4) |
| Linguagem ubíqua do BC | ✅ (`ddd-strategic-model.md` §5.4) |
| Modelo tático (VOs, `Offer`, services, eventos, portas, read models) | ✅ (`ddd-tactical-model.md` BC-04) |
| Superfícies API+Web (Mobile = Não) e apresentação web | ✅ (DEC-030) |
| Dinheiro/percentual sem `f64`; dados fiscais sem default; fórmulas com exemplo numérico | ✅ (RN-010..RN-015, cenários A–H) |
| T06/T07 do complemento com responsável/prazo/status | ✅ (DEC-021..DEC-031; PEND-009..PEND-018) |
| Sem código nesta fase | ✅ (somente docs/openspec) |

**Veredito do complemento:** 🟢 **PRONTO para o backlog EP-107** (`ml-pricer-mvp`), com as hipóteses `[suposição]` (PEND-009..PEND-018) validadas no gate T10/T11 antes da change `ep-107-ml-pricer`.

---

## 9. Próximos passos

1. **Fase 2 — delivery-planner:** usar este modelo para `delivery-profile.md` (API+Web primeiro, Mobile depois), `stories.md`, `traceability.md`, `backlog.md` (EP-000 + EP por BC, tasks com Agent + Prompt).
2. **Resolver T07** de impacto Alto/Médio (PEND-001/002/003/007) no início da Fase 2.
3. **Bootstrap (Fase 3):** `config-project-rs` → `config-shared-core-rs` → `config-sqlx-rs` → `config-project-leptos` → `config-mobile-dioxus-rs` → docker/CI → `config-agents-md`.
4. **Core Catalog (Fase 4):** inside-out conforme §3 e §4 deste documento.
5. **Complemento `ml-pricing` (EP-107):** discovery/modelagem/backlog na change `ml-pricer-mvp` (em fechamento); após o gate T10/T11, implementar pela change `ep-107-ml-pricer` (inside-out em `crates/api/src/modules/ml_pricing` + `crates/web-leptos/src/features/ml-pricing`, migration `0010_ml_pricing_offers.sql`).
