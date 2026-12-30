# Matriz de Rastreabilidade — Portfolio Hub (MVP + complemento EP-107)

**Baseado em**: `docs/discovery/portfolio-base/requirements.md` (RF-001..RF-014, RN-001..RN-009), `nfr.md` (RNF-001..RNF-015), `docs/discovery/ml-pricer/requirements.md` (RF-015..RF-023, RN-010..RN-019, RNF-016..RNF-025), `stories.md`, `backlog.md`
**Data**: 2026-12-11 (MVP) · 2026-12-30 (EP-107)
**Escopo**: Release 0 (Bootstrap) + Release 1 (MVP) + complemento EP-107 (`ml-pricing`)
**Método**: forward (requisito → story → teste) e backward (teste → requisito)

> **Testes** são referenciados pelo par `unit`/`e2e` mapeado às tasks `test:unit` / `test:e2e` de cada story no `backlog.md`.

---

## 1. Objetivos de negócio (product-brief)

| ID | Objetivo |
|---|---|
| OBJ-1 | Catalogar projetos, equipes, membros, tecnologias e vínculos (fonte única) |
| OBJ-2 | Servir de vitrine técnica (showcase + OpenAPI) para recrutadores/CTOs/clientes |
| OBJ-3 | Expor a saúde do portfólio (dashboard) |
| OBJ-4 | Garantir acesso seguro (autenticação JWT + RBAC) |
| OBJ-5 | Entregar com reprodutibilidade, qualidade e observabilidade (Rust/DevOps) |

---

## 2. Matriz Requisitos Funcionais → Story → Teste

| RF | Descrição | Objetivo | Story(ies) | Teste (unit / e2e) | Coberto? |
|---|---|---|---|---|---|
| RF-001 | Bootstrap monorepo + docker-compose + `/health` | OBJ-5 | US-000, US-002, US-004 | unit health (US-000) · e2e `/health` (US-041) | ✅ |
| RF-002 | CI/CD: fmt, clippy, test, coverage, build | OBJ-5 | US-003 | quality:ci-verify (US-003) | ✅ |
| RF-003 | CRUD/arquivar Projeto (nome, descrição, status, período, dono) | OBJ-1 | US-021, US-027 | unit entity/usecase (US-021) · e2e CRUD (US-021) | ✅ |
| RF-004 | CRUD Equipe e Membros (papéis) | OBJ-1 | US-022, US-027 | unit Team::add_member (US-022) · e2e (US-022) | ✅ |
| RF-005 | Cadastrar Tecnologias (tags) + vincular a projetos | OBJ-1 | US-023, US-024, US-027 | unit TechTag (US-023) · e2e (US-023/024) | ✅ |
| RF-006 | Vincular projeto ↔ equipe(s) e ↔ tecnologia(s) | OBJ-1 | US-024 | unit idempotência (US-024) · e2e (US-024) | ✅ |
| RF-007 | Listar/filtrar/paginar projetos | OBJ-1 | US-025 | unit query (US-025) · e2e filtro/paginação (US-025) | ✅ |
| RF-008 | Dashboard de saúde (totais por status/equipe/tech) | OBJ-3 | US-026 | unit query (US-026) · e2e dashboard (US-026) | ✅ |
| RF-009 | Showcase das 20 ideias (status, link, README) | OBJ-2 | US-030, US-031, US-032, US-033 | unit publish/seed (US-030/031) · e2e leitura/edição (US-032/031) | ✅ |
| RF-010 | Registro/login + JWT | OBJ-4 | US-010, US-011, US-014 | unit usecase (US-010/011) · e2e login 200/401 (US-011) | ✅ |
| RF-011 | RBAC admin/member | OBJ-4 | US-012, US-013, US-014 | unit RbacPolicy (US-012) · e2e 403 (US-012) | ✅ |
| RF-012 | OpenAPI/Swagger em `/docs` | OBJ-2 | US-040 (+ `interface:docs` por BC) | e2e `/docs` (US-040) | ✅ |
| RF-013 | Métricas Prometheus + traces OTel | OBJ-5 | US-041 | e2e `/metrics`/traces (US-041) | ✅ |
| RF-014 | Mock Protheus (pedidos/clientes) | OBJ-2/OBJ-5 | US-002 | unit mock (US-002) · e2e mock (US-002) | ✅ |

**Cobertura RF: 14/14 (100%) — 0 órfãos.**

---

## 3. Matriz Regras de Negócio → Story → Teste (domínio)

| RN | Regra | Onde é garantida | Story(ies) | Teste (unit / e2e) | Coberto? |
|---|---|---|---|---|---|
| RN-001 | Arquivar só se Completed/Cancelled | `Project::archive()` | US-021 | unit `Project::archive` (US-021) · e2e archive (US-021) | ✅ |
| RN-002 | Owner válido obrigatório | `OwnerId` + `UserDirectoryPort` (DEC-013) | US-021 | unit usecase owner inválido (US-021) · e2e (US-021) | ✅ |
| RN-003 | Período `start <= end` | `Period` VO | US-020, US-021 | unit VO (US-020) | ✅ |
| RN-004 | Membro único por e-mail na equipe (DEC-012) | `Team::add_member` | US-022 | unit dedupe (US-022) · e2e (US-022) | ✅ |
| RN-005 | TechTag normalizada + unicidade global (DEC-016) | `TechTag` VO + índice único | US-020, US-023 | unit VO (US-020) · unit/migration (US-023) | ✅ |
| RN-006 | Só admin gerencia usuários/roles | `RbacPolicy` + guard (DEC-008) | US-012 | unit RbacPolicy (US-012) · e2e 403 (US-012) | ✅ |
| RN-007 | Senha nunca em texto puro | `PasswordHasher` port + `User` | US-010, US-011, US-013 | unit usecase (US-010/013) · e2e (US-011) | ✅ |
| RN-008 | Lista completa de `DomainErrors` | `DomainResult`/`DomainErrors` | US-001 (+ todas) | unit shared-kernel (US-001) · e2e contrato (US-027) | ✅ |
| RN-009 | Validação por VO antes de persistir | Todos os use cases | US-020 (+ todas) | unit VOs (US-020) | ✅ |

**Cobertura RN: 9/9 (100%) — 0 órfãos.**

---

## 4. Matriz Requisitos Não Funcionais → Story/Tarefa → Verificação

| RNF | Métrica/Alvo | Story/Tarefa | Verificação | Status |
|---|---|---|---|---|
| RNF-001 | p95 listagem < 200 ms (10k) | US-025, US-026 | criterion/k6 | ✅ (a validar na implementação) |
| RNF-002 | p95 `/health` < 20 ms | US-000, US-041 | benchmark | ✅ |
| RNF-003 | uptime ≥ 99,5% | — (operacional) | monitoração/SLO | ⚠️ órfão (operacional, fora de story) |
| RNF-004 | JWT em 100% das rotas protegidas | US-011, US-014 | e2e autorização | ✅ |
| RNF-005 | senha em hash | US-010, US-011, US-013 | revisão + teste | ✅ |
| RNF-006 | segredos via env | US-002, US-003 | `gitleaks` (CI) | ✅ |
| RNF-007 | LGPD: dados mínimos + exclusão sob demanda | US-010 (mínimos) | teste + auditoria | ⚠️ **parcial** — fluxo de exclusão não é story do MVP (ver §6) |
| RNF-008 | traces em 100% das rotas + métricas | US-041 | `/metrics` + tracing | ✅ |
| RNF-009 | cobertura domain+app ≥ 95% | fechamento EP-000..EP-003 | `cargo llvm-cov` | ✅ |
| RNF-010 | fmt + clippy -D warnings | US-003 | CI | ✅ |
| RNF-011 | fronteiras de camada (0 violações) | US-001 | revisão/cargo-depgraph | ✅ |
| RNF-012 | build linux amd64/arm64 | US-002 | Docker multi-stage | ✅ |
| RNF-013 | WCAG 2.2 AA em telas críticas | US-014, US-027, US-033 | auditoria automatizada | ⚠️ **parcial** (critério de aceite implícito nas telas) |
| RNF-014 | ambiente dev com 1 comando | US-002 | teste de onboarding | ✅ |
| RNF-015 | sem vazamento óbvio por épico | fechamento (memory-check) | `cargo-valgrind`/miri | ✅ |

---

## 5. Backward — teste órfão (sem requisito)?

| Teste | Origem | Órfão? |
|---|---|---|
| unit shared-kernel | RN-008/RN-009 | Não |
| unit VOs Catalog | RN-003/RN-005/RN-009 | Não |
| unit `Project::archive` | RN-001 | Não |
| unit `Team::add_member` | RN-004 | Não |
| unit RbacPolicy | RN-006 | Não |
| e2e login 401/403 | RF-010/RF-011 | Não |
| e2e CRUD projeto | RF-003 | Não |
| e2e dashboard | RF-008 | Não |
| e2e `/docs` | RF-012 | Não |
| e2e `/metrics` | RF-013 | Não |
| e2e mock Protheus | RF-014 | Não |

**Nenhum teste órfão** identificado no planejamento (testes são criados a partir de stories rastreadas).

---

## 6. Órfãos e lacunas (registro honesto)

| Item | Tipo | Situação | Recomendação |
|---|---|---|---|
| RNF-003 (uptime ≥ 99,5%) | RNF operacional | Não mapeado a story (é SLO de operação, não feature) | Monitorar em produção (R1/Observability avançada). Não bloqueia DoR. |
| RNF-007 (exclusão de dados sob demanda) | RNF (LGPD) | **Parcial**: minimização coberta; fluxo de "delete my data" não é story do MVP | Registrar como **dívida de escopo** para R2 (EP-203 Vault/LGPD) ou criar US-015 (DeleteUserUseCase) se o dono exigir no MVP. |
| RNF-013 (WCAG 2.2 AA) | RNF de UI | Coberto implicitamente nas telas (US-014/027/033), sem critério de aceite explícito por tela | Adicionar checklist de acessibilidade ao DoD das tasks `interface:page`/`form-web`. |

> **Decisão:** os 3 itens acima **não bloqueiam** o DoR das 24 stories (RNF-003 é operacional; RNF-007 exclusão está fora do escopo declarado do MVP; RNF-013 é transversal e entra no DoD de UI). Ficam registrados como riscos/dívidas (ver `dor.md` §4).

---

## 7. Relatório de cobertura (resumo)

| Categoria | Total | Cobertos | Cobertura |
|---|---|---|---|
| RF (RF-001..RF-014) | 14 | 14 | **100%** |
| RN (RN-001..RN-009) | 9 | 9 | **100%** |
| RNF (RNF-001..RNF-015) | 15 | 12 plenos + 3 com ressalva | 80% plena / 100% mapeada |
| Stories com teste associado | 24 | 24 | **100%** |
| Testes órfãos | — | 0 | — |

**Veredito de rastreabilidade:** 🟢 RF e RN **sem órfãos**; RNF com 2 ressalvas (RNF-003 operacional, RNF-007 exclusão fora do escopo MVP) e 1 parcial (RNF-013 tratado no DoD de UI). Todas as 24 stories têm teste associado.

---

## 8. Complemento EP-107 — `ml-pricing` (rastreabilidade)

**Baseado em**: `docs/discovery/ml-pricer/requirements.md`, `stories.md` §EP-107 (US-050..US-055), `backlog.md` §EP-107
**Data**: 2026-12-30

### 8.1 RF → Story → Teste

| RF | Descrição | Objetivo | Story(ies) | Teste (unit / e2e) | Coberto? |
|---|---|---|---|---|---|
| RF-015 | CRUD/listagem de Oferta/Anúncio (custo, tarifa, frete, preço, margem alvo, fiscais, status) | Precificar/auditar | US-050, US-054, US-055 | unit VOs/`Offer`/use cases (US-050) · e2e CRUD 201/200/204/400/404/409 (US-054) | ✅ |
| RF-016 | "Você recebe", lucro e margem atual (oferta e simulação) | Decidir preço | US-051, US-055 | unit `MarginCalculator` cenários A/B/C/E/F (US-051) · e2e simulação (US-054) | ✅ |
| RF-017 | Preço sugerido + erro de inviabilidade | Decidir preço | US-051, US-055 | unit cenários A/B/C/E/F e erro D (US-051) · e2e simulação (US-054) | ✅ |
| RF-018 | Listar/filtrar/paginar ofertas com visão de margens | Operar | US-051, US-054, US-055 | unit query (US-054) · e2e listagem/filtros (US-054) | ✅ |
| RF-019 | Relatório de divergências com severidade e filtros | Auditar | US-052, US-055 | unit `DivergencePolicy` E/F/G (US-052) · e2e divergências (US-054) | ✅ |
| RF-020 | Importação assistida CSV com validação e relatório de rejeitadas | Migrar planilha | US-053, US-055 | unit import/parser H (US-053) · e2e import 200/400/413 (US-054) | ✅ |
| RF-021 | Dados fiscais da fonte (opcionais, sem default, validados) | Confiabilidade fiscal | US-050, US-053 | unit `TaxData`/`Ncm`/`Ean`/`Csosn` H (US-050) · e2e import (US-053) | ✅ |
| RF-022 | Web admin do precificador (painel/CRUD/importação/divergências + shell) | Substituir planilha | US-055 | render/e2e web do fluxo crítico (US-055) | ✅ |
| RF-023 | API autenticada + `{errors}` + OpenAPI + métricas/spans | Segurança/contrato | US-054 | e2e 401/`/docs`/`/metrics` (US-054) | ✅ |

**Cobertura RF EP-107: 9/9 (100%) — 0 órfãos.**

### 8.2 RN → Story → Teste

| RN | Regra | Onde é garantida | Story(ies) | Teste (unit / e2e) | Coberto? |
|---|---|---|---|---|---|
| RN-010 | Dinheiro em centavos `i64` + bps `u32`; sem `f64` | VOs `Money`/`BasisPoints` + `MarginCalculator` | US-050, US-051 | unit VO/service (US-050/051) · revisão (US-051) | ✅ |
| RN-011 | "Você recebe"/lucro/margem (`[suposição]`) | `MarginCalculator` | US-051 | unit cenários A/B/C/E/F (US-051) | ✅ |
| RN-012 | Preço sugerido + erro de denominador ≤ 0 (`[suposição]`) | `MarginCalculator::suggested_price` | US-051 | unit cenários A/B/C/E/F/D (US-051) · e2e 400 (US-054) | ✅ |
| RN-013 | Arredondamento half-up determinístico (`[suposição]`) | `MarginCalculator` | US-051 | unit/property B/C (US-051) | ✅ |
| RN-014 | Validação acumulada (`DomainErrors`, RN-008 global) | VOs/`Offer`/importação/controllers | US-050, US-053, US-054 | unit H (US-050) · e2e `{errors}` (US-054) | ✅ |
| RN-015 | Dados fiscais sempre da fonte, sem default | `TaxData`/VOs/`DivergencePolicy` | US-050, US-052, US-053 | unit G/H (US-050/052) · e2e import H (US-053) | ✅ |
| RN-016 | Critérios/severidade de divergência (`[suposição]`) | `DivergencePolicy` | US-052 | unit E/F/G (US-052) · e2e filtros (US-054) | ✅ |
| RN-017 | Importação assistida somente leitura; upsert; relatório | `ImportOffersUseCase` + `OfferImportPort` | US-053 | unit H/upsert (US-053) · e2e import (US-054) | ✅ |
| RN-018 | Acesso autenticado compartilhado (`admin`/`member`) | `AuthUser` + handlers/use cases | US-050, US-054, US-055 | e2e 401 (US-054) · guard web (US-055) | ✅ |
| RN-019 | Limite do MVP (somente leitura ML) | Escopo/portas (sem adapter de escrita) | US-050, US-053, US-054 | revisão + testes (US-053/054) | ✅ |

**Cobertura RN EP-107: 10/10 (100%) — 0 órfãos.**

### 8.3 RNF → Story/Tarefa → Verificação

| RNF | Métrica/Alvo | Story/Tarefa | Verificação | Status |
|---|---|---|---|---|
| RNF-016 | p95 listagem/simulação < 200 ms (local, 10k) | US-051, US-054 | benchmark/criterion ou k6 | ✅ (a validar na implementação) |
| RNF-017 | cobertura domain+app ≥ 95% | Fechamento EP-107 | `cargo llvm-cov` | ✅ |
| RNF-018 | 100% rotas protegidas; 401 sem token/inválido | US-054, US-055 | e2e autorização | ✅ |
| RNF-019 | OpenAPI `/docs` com tag `ml-pricing` e 100% endpoints/schemas | US-054 | e2e `/docs` + inspeção JSON | ✅ |
| RNF-020 | Limites de importação (`PRICING_IMPORT_MAX_BYTES` → 413; `ROWS` → 400) | US-053, US-054 | e2e arquivo/linhas acima do limite | ✅ |
| RNF-021 | Spans `pricing_calculate`/`pricing_import` + contadores `pricing_*` | US-054 | inspeção `/metrics` + tracing | ✅ |
| RNF-022 | `fmt` + `clippy -D warnings`; 0 violações de fronteira | Fechamento EP-107 / US-054 | CI + revisão | ✅ |
| RNF-023 | 0 planilha/dado real versionado; fixtures sintéticas | US-053, Fechamento | revisão + `gitleaks` | ✅ |
| RNF-024 | WCAG 2.2 AA nas telas do precificador | US-055 | auditoria/checklist no DoD de UI | ✅ (checklist no DoD) |
| RNF-025 | Memory-check sem findings críticos | Fechamento EP-107 | `scripts/check-memory-rs.sh` | ✅ |

### 8.4 Backward — teste órfão (EP-107)

| Teste | Origem | Órfão? |
|---|---|---|
| unit VOs/`Offer` (US-050) | RF-015/RN-010/014/015 | Não |
| unit `MarginCalculator` A–F (US-051) | RF-016/017/RN-011/012/013 | Não |
| unit `DivergencePolicy` E/F/G (US-052) | RF-019/RN-016 | Não |
| unit importação/upsert H (US-053) | RF-020/021/RN-014/015/017 | Não |
| e2e API CRUD/simulate/import/divergences (US-054) | RF-015..023/RN-018 | Não |
| e2e web fluxo crítico (US-055) | RF-022/RNF-024 | Não |

**Nenhum teste órfão** no planejamento do EP-107.

### 8.5 Órfãos e lacunas (EP-107)

| Item | Tipo | Situação | Recomendação |
|---|---|---|---|
| PEND-009..PEND-018 | Hipóteses de regra/escopo | Não são requisitos órfãos: cada uma tem requisito relacionado, responsável, marco e próxima ação | Validar no gate T10/T11 (`docs/discovery/ml-pricer/validation.md`) antes de `ep-107-ml-pricer` |
| RNF-024 (WCAG 2.2 AA) | RNF de UI | Critério explícito nas tasks de UI do EP-107 (checklist WCAG no DoD) | Manter no DoD de `interface:page`/`form-web` |
| RNF-016 (performance) | RNF de performance | Depende de implementação | Medir com benchmark/k6 no fechamento do EP-107 |

### 8.6 Relatório de cobertura (EP-107)

| Categoria | Total | Cobertos | Cobertura |
|---|---|---|---|
| RF (RF-015..RF-023) | 9 | 9 | **100%** |
| RN (RN-010..RN-019) | 10 | 10 | **100%** |
| RNF (RNF-016..RNF-025) | 10 | 10 mapeados | **100% mapeada** (1 a medir na implementação; 1 no DoD de UI) |
| Stories com teste associado | 6 | 6 | **100%** |
| Testes órfãos | — | 0 | — |

**Veredito de rastreabilidade (EP-107):** 🟢 RF-015..RF-023 e RN-010..RN-019 **sem órfãos**; RNF-016..RNF-025 todos mapeados a story/tarefa/verificação; 6/6 stories com teste associado.
