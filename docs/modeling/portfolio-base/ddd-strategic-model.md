# Modelo Estratégico — Portfolio Hub (AdvPL Moderno em Rust)

> Fase 1 (Modelagem DDD) · Fonte: `docs/discovery/portfolio-base/*` + `docs/planning/portfolio-base/PLANO-MESTRE.md`
> Stack fixa: backend Rust (Axum + sqlx + Postgres), web admin Leptos SSR + Tailwind, mobile Dioxus (fase posterior), `shared-kernel`, Redis, `utoipa`/OpenAPI.
> Escopo do MVP: **EP-000 Bootstrap + EP-001 Catalog + Auth + OpenAPI + Observability + CI/CD**.
> Escopo desta modelagem: **catálogo de projetos/equipes/membros/tecnologias/vínculos + showcase das 20 ideias + auth**. Módulos R1–R4 (Gateway, Bulk, Feature Flags, PDF, IA…) são apenas referenciados como roadmap, não modelados em detalhe.

---

## 1. Domínio

| Item | Descrição |
|---|---|
| **Nome** | Portfolio Hub — Catálogo de Portfólio de TI (AdvPL Moderno) |
| **Propósito** | Ser o **ponto único** para catalogar projetos, equipes, membros, tecnologias e entregas da TI, expor a **saúde do portfólio** e servir de **vitrine técnica** (arquitetura + padrões de integração Protheus/AdvPL) para recrutadores, CTOs, clientes e uso interno. |
| **Escopo incluído (MVP)** | CRUD de Projeto/Equipe/Membro/Tecnologia; vínculos N:N; dashboard de saúde; catálogo de Showcase das 20 ideias; autenticação JWT + RBAC (admin/member); OpenAPI em `/docs`; health/métricas/traces; mock Protheus. |
| **Escopo excluído (MVP)** | Mobile Dioxus, eventos (Kafka/RabbitMQ), IA/RAG, gRPC, Wasm, scraping, análise preditiva, gateway real, sync NoSQL — todos em R1–R4. |

**Visão de produto vs domínio:** o "produto vitrine" (mostrar arquitetura) é um objetivo de negócio, mas o **domínio** modelado aqui é o catálogo de portfólio + identidade. O Showcase é o elo explícito entre "o que o produto demonstra" e o catálogo.

---

## 2. Subdomínios

| ID | Subdomínio | Tipo | Responsabilidade | Complexidade | Estratégia |
|---|---|---|---|---|---|
| SD-01 | **Catálogo de Portfólio** | **Core** | Projetos, equipes, membros, tecnologias, vínculos e regras de status/saúde. É o diferencial do produto e onde vivem as regras únicas (RN-001..RN-005). | Alta | **Build** (interno, Rust) |
| SD-02 | **Showcase das Ideias** | Supporting | Catálogo das 24 entradas de vitrine (20 ideias + trilha Modernização Protheus `21..24`) com status, release, trilha (`Portfolio`/`Protheus`), link e README "Por que esta arquitetura?". Suporta o Core (narrativa comercial) e a vitrine Protheus (problema → método → prova). | Média | **Build** (interno, Rust) |
| SD-03 | **Identidade e Acesso** | Generic | Usuários, roles (admin/member), senha (hash), emissão/validação de JWT e RBAC. Commodity de qualquer sistema. | Média | **Build** (não há `config-auth-rs`; implementar com `core-*-rs` + `backend-*`) |
| SD-04 | **Documentação de API** (enabler) | Generic | OpenAPI/Swagger derivado dos DTOs/handlers (`utoipa`), publicado em `/docs`. | Baixa | **Buy** (biblioteca `utoipa`) |
| SD-05 | **Observabilidade** (enabler) | Generic | Health, métricas Prometheus, traces OpenTelemetry. | Baixa | **Buy** (crates `tracing`, `axum-prometheus`, `opentelemetry`) |
| SD-06 | **Protheus (mock)** (sistema externo) | Generic / externo | Simula endpoints REST do Protheus (pedidos/clientes) para demonstração; consumido no R1 (Gateway). | Baixa | **Build mock** (`crates/mock-protheus`), sem credenciais reais |
| — | Gateway, Bulk Process, Feature Flags, PDF, BFF, Events, Vault, IA… | (futuro) | Módulos de vitrine R1–R4. Não são subdomínios do catálogo; entram como BCs/enablers adicionais nas releases. | — | — |

### Justificativa de classificação
- **SD-01 Core:** se o catálogo parar, o produto perde o propósito; as regras (arquivamento condicionado, período, unicidade de membro, normalização de tag) são específicas do negócio — não há SaaS que resolva o modelo exato.
- **SD-02 Supporting:** necessário para a proposta de vitrine, mas não é o diferencial de gestão; qualquer portfólio teria algo similar. Mantido separado do Core (ver DEC-002).
- **SD-03 Generic:** autenticação/RBAC é commodity; o valor está em integrar bem, não em reinventar. Aqui **build** por restrição de stack (Rust) e ausência de skill pronta.
- **SD-04/SD-05 enablers:** são capacidades transversais (não têm linguagem de negócio própria) → ver DEC-004.

---

## 3. Bounded Contexts

| BC | Subdomínio(s) | Cardinalidade | Responsabilidade | Módulo no código |
|---|---|---|---|---|
| **BC-01 Catalog** | SD-01 | **1:1** | Modelo de Projeto, Equipe, Membro e Tecnologia; vínculos N:N; regras de status/arquivamento/período; porta de leitura para dashboard de saúde. | `crates/api/src/modules/catalog` |
| **BC-02 Showcase** | SD-02 | **1:1** | Entradas das 24 ideias (`1..=24`) com status/release/trilha/link/README; trilha pública Modernização Protheus (4 passos + prova viva via ACL ao mock); referência opcional a um Projeto do Catalog. | `crates/api/src/modules/showcase` |
| **BC-03 Identity** | SD-03 | **1:1** | Usuários, roles, hash de senha, emissão/validação de JWT e política RBAC. | `crates/api/src/modules/identity` |
| **Enabler — Docs** | SD-04 | n/a (cross-cutting) | Anotações `utoipa` nos DTOs/controllers + endpoint `/docs`. Sem modelo de domínio. | `crates/api` (transversal) |
| **Enabler — Observability** | SD-05 | n/a (cross-cutting) | Middleware `tower`: `/health`, `/metrics`, tracing OTel. Sem modelo de domínio. | `crates/api` (`telemetry`) |
| **Externo — mock Protheus** | SD-06 | n/a (externo) | API Axum simulada (pedidos/clientes); no MVP não é consumida pelos BCs. | `crates/mock-protheus` |

> **Cardinalidade preferida 1:1** (default do skill). Nenhum subdomínio do MVP foi dividido (1:N) nem agrupado (N:1); as fronteiras são coesas e justificadas abaixo. Ver **DEC-002** (Showcase separado) e **DEC-003** (Identity separado, não embutido na API).

### Justificativa das fronteiras

**BC-01 Catalog (Core)**
- Fronteira justificada por: (a) vocabulário próprio (Projeto/Equipe/Membro/Tecnologia/Período/Status/Owner); (b) invariantes concentradas (RN-001..RN-005); (c) ciclo de vida CRUD intenso e evolução própria.
- Projeto, Equipe e Tecnologia são **aggregates distintos** que se relacionam **por ID** (não por objeto) — mantém transações pequenas e permite extrair serviços no futuro.
- O **dashboard de saúde** (RF-008) **não** é BC: é um **read model** (CQRS query) que agrega dados do próprio Catalog.

**BC-02 Showcase (Supporting)**
- Fronteira justificada por: (a) **aggregate root distinto** (`ShowcaseEntry`) com invariantes próprias (nº da ideia único `1..=24`, release, trilha coerente e imutável, README obrigatório em `Done`); (b) **ritmo de escrita diferente** (seed único de 24 entradas + edições esporádicas) vs CRUD contínuo do Catalog; (c) linguagem distinta: no Catalog "Projeto" é unidade organizacional com saúde; no Showcase "Entrada" é módulo/ideia demonstrável com release, trilha e README. A trilha Modernização Protheus (EP-106) é uma capability de vitrine dentro do BC: passos curados (`21..24`) + prova viva via ACL ao `mock-protheus` (DEC-020).
- Comunica-se com o Catalog apenas por `ProjectRef` (ID) — ver DEC-002.

**BC-03 Identity (Generic)**
- Fronteira justificada por: (a) credenciais/segredos têm ciclo e requisitos de segurança próprios (RN-006, RN-007); (b) é consumido por **todos** os BCs via tokens; (c) é commodity e candidato a extração/terceirização futura.
- Não embutir no Catalog para não misturar segurança com regra de portfólio. Ver DEC-003.

---

## 4. Context Map

```
┌──────────────────────────────────────────────────────────────────────────────┐
│                    CONTEXT MAP — Portfolio Hub (MVP)                          │
└──────────────────────────────────────────────────────────────────────────────┘

  [Externo]                                   ┌────────────────────────────────┐
  ┌────────────────────┐                      │      BC-03 Identity (Generic)  │
  │ Protheus (mock)    │                      │  User · Role · JWT · RBAC      │
  │ crates/mock-protheus│                     └───────────────┬────────────────┘
  │ (Axum)             │                                     │
  └─────────┬──────────┘                                     │ [OHS] token/claims
            │                                                │ (Conformist: JWT padrão)
            │ [ACL]  (somente R1 — Gateway EP-101)           │
            │                                                ▼
            │                          ┌──────────────────────────────────────────┐
            │                          │        BC-01 Catalog (Core)              │
            │                          │  Project · Team · Member · Technology     │
            │                          │  + Health dashboard (read model)          │
            │                          └───────┬───────────────────────┬──────────┘
            │                                  │                       │
            │                       [OHS] ProjectRef (ID)        [OHS] UserDirectory
            │                                  │                       │
            │                                  ▼                       ▼
            │                          ┌───────────────────────┐  (owner válido: RN-002)
            │                          │  BC-02 Showcase       │
            │                          │  (Supporting)         │
            │                          │  ShowcaseEntry (20)   │
            │                          └───────────────────────┘
            │
   Separate Ways (MVP): o mock Protheus existe, mas nenhum BC do MVP o consome.
   O consumo acontece no R1 (Gateway), via ACL.

  Enablers transversais (NÃO são Bounded Contexts):
  ┌────────────────────────────────────────────────────────────────────────────┐
  │ OpenAPI/utoipa  → anotações nos DTOs/controllers de cada BC + endpoint /docs │
  │ Observability   → middleware tower em crates/api (/health, /metrics, OTel)   │
  │ Auth guard      → middleware de borda valida JWT emitido por Identity        │
  └────────────────────────────────────────────────────────────────────────────┘
```

### Relações tipadas

| Upstream | Relação | Downstream | Contrato / Observação |
|---|---|---|---|
| Identity (BC-03) | **OHS + Conformist** | Catalog (BC-01), Showcase (BC-02) | Emite JWT com claims padrão (sub, role, exp). Consumidores **conformam** ao formato e usam o guard de borda. Sem tradução. |
| Identity (BC-03) | **OHS (UserDirectory) / Customer-Supplier** | Catalog (BC-01) | Catalog referencia `OwnerId` (UserId) e valida o dono (RN-002) por porta; Identity é upstream, Catalog pode influenciar consultas de usuário. |
| Catalog (BC-01) | **OHS (Published Language: ProjectRef)** | Showcase (BC-02) | Showcase guarda `ProjectRef` (ProjectId) quando a ideia vira projeto real. Somente leitura por ID. |
| Protheus mock | **ACL** | Gateway (R1) | Tradução explícita do modelo Protheus → modelo do Gateway. **Fora do MVP.** |
| Protheus mock | **ACL** | Showcase (EP-106, `protheus-track`) | A trilha executa prova viva (contrato, idempotência e erro fiscal) via `HttpProtheusTrackProofAdapter`; indisponibilidade degrada para `proof.status=Unavailable`. |
| Protheus mock | **Separate Ways** | BCs do MVP | Nenhuma dependência no MVP; mock fica isolado em `crates/mock-protheus`. |
| Docs / Observability | (transversal) | Todos os BCs | Enablers, não contextos. Ver DEC-004. |

> **Regra de consistência:** comunicação entre BCs no monólito modular é **in-process via portas** (traits) e **referências por ID**, nunca compartilhando entidades entre módulos. Isso preserva a opção de extrair serviços (Strangler Fig futuro) sem reescrever o domínio.

---

## 5. Linguagem Ubíqua

### 5.1 BC-01 Catalog

| Termo | Significado neste contexto | Equivalente técnico |
|---|---|---|
| **Projeto** | Unidade organizacional catalogada, com nome, descrição, status, período e dono; pode ser vinculada a equipes e tecnologias | `Project` (Aggregate Root) |
| **Equipe** | Grupo de pessoas com um nome; contém membros e seus papéis | `Team` (Aggregate Root) |
| **Membro** | Pessoa que compõe uma equipe, com papel; único dentro da mesma equipe | `Member` (Entity interna de `Team`) |
| **Tecnologia / TechTag** | Rótulo tecnológico normalizado (trim, minúsculas, sem duplicatas), associável a projetos | `Technology` (Aggregate Root) + `TechTag` (VO) |
| **Período** | Intervalo de datas do projeto, com `start <= end` | `Period` (VO) |
| **Status** | Estado do projeto no seu ciclo de vida | `ProjectStatus` (VO enum) |
| **Owner (Dono)** | Usuário responsável pelo projeto (obrigatório) | `OwnerId` (VO → UserId) |
| **Arquivar** | Ação de tirar o projeto do portfólio ativo; só permitida se `Concluído`/`Cancelado` | `Project::archive()` (RN-001) |
| **Vínculo** | Associação N:N entre Projeto e Equipe, ou Projeto e Tecnologia | `link_team` / `link_tech` (por ID) |
| **Saúde do Portfólio** | Visão agregada (totais por status/equipe/tecnologia) | `HealthQuery` (read model) |

### 5.2 BC-02 Showcase

| Termo | Significado neste contexto | Equivalente técnico |
|---|---|---|
| **Entrada de Showcase** | Item de vitrine que representa uma das 24 entradas (20 ideias + trilha Protheus) | `ShowcaseEntry` (Aggregate Root) |
| **Ideia** | Número/identificador de uma das 24 entradas do Showcase | `IdeaNumber` (VO, 1..=24) |
| **Trilha** | Classificação da entrada: `Portfolio` (1..20) ou `Protheus` (21..24); imutável | `ShowcaseTrack` (VO enum) |
| **Passo da trilha Protheus** | Problema → método (skills Protheus) → prova; 4 passos curados `21..24` | `ProtheusTrackStep`/`ProtheusTrackCatalog` |
| **Prova viva** | Snapshot real (contrato, idempotência, erro fiscal) executado no mock | `ProtheusProofSnapshot` (`Available`/`Unavailable`) |
| **Release** | Onda de entrega a que a ideia pertence | `ReleaseTag` (VO enum: MVP, R1..R4) |
| **Showcase Status** | Estado de vitrine: Planejado / Em andamento / Concluído | `ShowcaseStatus` (VO enum) |
| **Link de demonstração** | URL pública de demo/docs do módulo | `DemoLink` (VO) |
| **README** | Texto "Por que esta arquitetura?" da entrada | `ReadmeMarkdown` (VO) |
| **ProjectRef** | Referência opcional à entrada do Catalog quando a ideia virou projeto | `ProjectRef` (Option<ProjectId>) |

> ⚠️ **Polissemia:** "Status" no Catalog é o estado do **Projeto** (Planned..Archived); no Showcase é o estado da **Entrada** (Planned/InProgress/Done). São enums diferentes — não unificar.

### 5.3 BC-03 Identity

| Termo | Significado neste contexto | Equivalente técnico |
|---|---|---|
| **Usuário** | Identidade autenticável com nome, e-mail e papel | `User` (Aggregate Root) |
| **Role** | Papel de acesso: `admin` (gerencia usuários/roles) ou `member` (escopo próprio) | `Role` (VO enum) |
| **Senha** | Segredo textual **efêmero**, aceito só na borda e convertido em hash | `RawPassword` → `PasswordHash` (VO) |
| **Hash de senha** | Representação persistida da senha; nunca texto puro | `PasswordHash` (VO, RN-007) |
| **Token / JWT** | Credencial assinada que carrega `sub`, `role`, `exp` | `Jwt` (emissão/validação via porta) |
| **RBAC** | Regra de autorização por papel | `RbacPolicy` (Domain Service, RN-006) |
| **E-mail** | Identificador de login, normalizado (minúsculas) e único | `Email` (VO) |

---

## 6. Roadmap de BCs futuros (não modelados em detalhe)

| Release | BCs/Enablers adicionais previstos |
|---|---|
| R1 | Gateway (consumidor do mock Protheus via ACL), Bulk Process, Feature Flags, PDF, Observability avançada |
| R2 | BFF, Events (EDA), Vault/LGPD, Pipelines Protheus, Integration Tests |
| R3 | Sync NoSQL, gRPC, Doc AI, RAG, Narratives, Scraping, Wasm |
| R4 | Onboarding/Offboarding, Predictive |

> Estes módulos devem ser modelados em `openspec-propose` por release (Fase 5 do plano mestre), reutilizando este mapa como referência. Não impactam as fronteiras do MVP.

---

## 7. Decisões e pendências

- **Decisões arquiteturais (T06):** registradas em `ddd-operational-notes.md` — DEC-001..DEC-010.
- **Dúvidas/pendências (T07):** registradas em `ddd-operational-notes.md` — PEND-001..PEND-008.

### Referência cruzada de decisões que afetam fronteiras
| Decisão | Tema | Impacto neste documento |
|---|---|---|
| DEC-001 | Monólito modular | Módulos por BC no workspace Cargo |
| DEC-002 | Showcase como BC próprio | Seção 3 (BC-02) |
| DEC-003 | Identity como BC Generic | Seção 3 (BC-03) |
| DEC-004 | OpenAPI/Observability como enablers | Seções 2 e 4 |
| DEC-005 | Catalog → Identity por ID + porta de validação | Seção 4 |
| DEC-020 | Trilha Protheus no Showcase (24/track + prova viva ACL) | Seções 3/4/5.2 |
