# Priorização — Portfolio Hub (MVP)

**Baseado em**: `docs/planning/portfolio-base/stories.md` + `docs/discovery/portfolio-base/requirements.md` + `nfr.md`
**Data**: 2026-12-11
**Método**: MoSCoW + Matriz Valor × Esforço × Risco × Urgência + quick wins + ROI relativo
**Total no MVP**: 24 stories · **124 story points** (Fibonacci)

> Priorização é **recomendação**; a validação final é do dono do portfólio (Edson) e da equipe de TI (stakeholders.md).

---

## 1. Classificação MoSCoW (por story)

| ID | Story | MoSCoW | Justificativa |
|---|---|---|---|
| US-000 | Scaffold workspace + `/health` | **Must** | Sem base não há nada; gate do MVP. |
| US-001 | Shared kernel | **Must** | Fundação de todos os BCs; RN-008/RN-009 dependem dele. |
| US-002 | Docker dev/prod + mock Protheus | **Must** | RNF-014 (1 comando) + RF-014 (mock) no MVP. |
| US-003 | CI/CD | **Must** | Gate de qualidade (RF-002); sem CI não há entrega confiável. |
| US-004 | SQLx + migrations + AGENTS.md | **Must** | Persistência e documentação para agentes são pré-requisito. |
| US-010 | Registro com hash | **Must** | RF-010; pré-requisito de login. |
| US-011 | Login + JWT | **Must** | RF-010; habilita todas as rotas protegidas. |
| US-012 | RBAC admin usuários/roles | **Must** | RF-011/RN-006. |
| US-013 | Perfil + troca de senha | **Must** | RF-011 (escopo próprio) e RN-007. |
| US-014 | Web admin de auth | **Must** | Painel web exigido pelo perfil (login/guards/RBAC). |
| US-020 | VOs do Catalog | **Must** | Fundação do Core; RN-003/RN-005/RN-009. |
| US-021 | Aggregate Project + owner | **Must** | RF-003 + RN-001/002/003 (valor central do Core). |
| US-022 | Team + Member | **Must** | RF-004 + RN-004. |
| US-023 | Technology | **Must** | RF-005 + RN-005. |
| US-024 | Vínculos N:N | **Must** | RF-006 (diferencial do catálogo). |
| US-025 | Listagem/filtro/paginação | **Must** | RF-007; usabilidade do catálogo. |
| US-026 | Dashboard de saúde | **Must** | RF-008; visão de portfólio (proposta de valor). |
| US-027 | Web admin Catalog | **Must** | Paridade web do Core (perfil Web=Sim). |
| US-030 | Seed 20 ideias | **Must** | RF-009; vitrine é objetivo do produto. |
| US-031 | ShowcaseEntry + publish | **Must** | RF-009 + DEC-014. |
| US-032 | Leitura pública Showcase | **Must** | Vitrine pública (recrutador/CTO/cliente). |
| US-033 | Web Showcase | **Must** | Paridade web do Showcase (perfil Web=Sim). |
| US-040 | OpenAPI `/docs` | **Must** | RF-012 (exigência de vitrine técnica). |
| US-041 | Observability | **Must** | RF-013/RNF-008. |
| — | **Mobile Dioxus (EP-100)** | **Won't (MVP)** | Fase posterior (R1); não bloqueia o MVP (plano mestre §6). |
| — | Módulos R1–R4 (Gateway, Bulk, Flags, PDF, IA…) | **Won't (MVP)** | Roadmap de vitrine; fora do escopo do catálogo. |

> **Should/Could no MVP**: nenhuma story rebaixada — o escopo do plano mestre §6 já é enxuto e todos os itens são necessários para os critérios de sucesso do MVP.

---

## 2. Matriz Valor × Esforço × Risco × Urgência

**Escala**: Valor A(lto)/M(édio)/B(aixo) · Esforço = pontos Fibonacci · Risco A/M/B · Urgência A/M/B.

| ID | Valor | Esforço | Risco | Urgência | MoSCoW | ROI (Valor/Esforço) |
|---|---|---|---|---|---|---|
| US-000 | A | 5 | B | A | Must | Alto |
| US-001 | A | 3 | B | A | Must | **Muito alto (quick win)** |
| US-002 | A | 5 | M | A | Must | Alto |
| US-003 | A | 5 | M | A | Must | Alto |
| US-004 | A | 3 | B | A | Must | **Muito alto (quick win)** |
| US-010 | A | 8 | A | A | Must | Médio (auth sem skill pronta) |
| US-011 | A | 5 | A | A | Must | Médio-alto |
| US-012 | A | 5 | M | A | Must | Alto |
| US-013 | M | 3 | B | M | Must | **Alto (quick win)** |
| US-014 | A | 8 | M | A | Must | Médio-alto |
| US-020 | A | 5 | B | A | Must | **Alto (quick win)** |
| US-021 | A | 8 | M | A | Must | Médio-alto |
| US-022 | A | 5 | M | A | Must | Alto |
| US-023 | A | 3 | B | M | Must | **Muito alto (quick win)** |
| US-024 | A | 3 | B | M | Must | **Muito alto (quick win)** |
| US-025 | A | 3 | B | M | Must | **Muito alto (quick win)** |
| US-026 | A | 5 | M | M | Must | Alto |
| US-027 | A | 13 | M | A | Must | Médio (maior esforço do MVP) |
| US-030 | A | 5 | B | M | Must | Alto |
| US-031 | M | 5 | B | M | Must | Médio-alto |
| US-032 | A | 3 | B | M | Must | **Muito alto (quick win)** |
| US-033 | A | 8 | M | M | Must | Médio-alto |
| US-040 | M | 3 | B | M | Must | **Alto (quick win)** |
| US-041 | M | 5 | M | M | Must | Médio-alto |

### Quadrantes (Valor × Esforço)

```
        VALOR ALTO
            │
  Quick wins│  Grandes apostas
  (fazer já)│  (planejar/épico)
 ───────────┼─────────────── ESFORÇO
  Baixo/    │  Preencher
  fácil    │  (se sobrar)
            │
        VALOR BAIXO
```

- **Quick wins (Alto valor / Baixo esforço / Baixo risco)**: US-001, US-004, US-013, US-020, US-023, US-024, US-025, US-032, US-040.
- **Grandes apostas (Alto valor / Alto esforço)**: US-010, US-014, US-021, US-027, US-033 (auth e web admin são os maiores).
- **Sem itens "preencher"** no MVP — todo o escopo é Must.

---

## 3. Quick wins (ordem de execução sugerida dentro dos pré-requisitos)

1. **US-001** Shared kernel — fundação barata e destrava tudo.
2. **US-004** SQLx + AGENTS.md — habilita persistência e onboarding.
3. **US-020** VOs do Catalog — base de domínio com alto valor.
4. **US-023 / US-024 / US-025** Technology + vínculos + listagem — Core rápido e demonstrável.
5. **US-013** Perfil/senha — fecha o escopo de Identity rapidamente.
6. **US-032** Leitura pública do Showcase — vitrine pública com esforço baixo.
7. **US-040** OpenAPI — visibilidade técnica a custo baixo.

> Os quick wins **não furam dependências**: só entram na ordem acima quando seus `Bloqueada por` estiverem satisfeitos (ver `stories.md`).

---

## 4. ROI relativo (ordenado)

| Rank | Story | Valor | Esforço | ROI qualitativo |
|---|---|---|---|---|
| 1 | US-001 | A | 3 | ★★★★★ |
| 2 | US-004 | A | 3 | ★★★★★ |
| 3 | US-023 | A | 3 | ★★★★★ |
| 4 | US-024 | A | 3 | ★★★★★ |
| 5 | US-025 | A | 3 | ★★★★★ |
| 6 | US-032 | A | 3 | ★★★★★ |
| 7 | US-020 | A | 5 | ★★★★☆ |
| 8 | US-000 | A | 5 | ★★★★☆ |
| 9 | US-013 | M | 3 | ★★★★☆ |
| 10 | US-040 | M | 3 | ★★★★☆ |
| 11 | US-022 | A | 5 | ★★★☆☆ |
| 12 | US-026 | A | 5 | ★★★☆☆ |
| 13 | US-011 | A | 5 | ★★★☆☆ |
| 14 | US-031 | M | 5 | ★★★☆☆ |
| 15 | US-012 | A | 5 | ★★★☆☆ |
| 16 | US-030 | A | 5 | ★★★☆☆ |
| 17 | US-041 | M | 5 | ★★★☆☆ |
| 18 | US-021 | A | 8 | ★★☆☆☆ |
| 19 | US-014 | A | 8 | ★★☆☆☆ |
| 20 | US-010 | A | 8 | ★★☆☆☆ |
| 21 | US-033 | A | 8 | ★★☆☆☆ |
| 22 | US-027 | A | 13 | ★☆☆☆☆ |
| 23 | US-002 | A | 5 | ★★★☆☆ (infra crítica, ROI alto apesar do risco M) |
| 24 | US-003 | A | 5 | ★★★☆☆ (gate de qualidade) |

> US-027 (web Catalog) tem ROI baixo por story **isolada** (13 pts), mas é **obrigatória** pelo perfil Web=Sim e concentra várias telas; é grande aposta, não candidata a corte.

---

## 5. Roadmap por release

### Release 0 — Bootstrap (21 pts)
- **EP-000 [TECH]**: US-000, US-001, US-002, US-003, US-004.
- **Meta**: workspace compilando, `/health` verde, docker-compose, CI verde, shared kernel + SQLx + AGENTS.md.

### Release 1 — MVP (103 pts)
- **EP-001 Identity** (29 pts): US-010..US-014.
- **EP-002 Catalog** (45 pts): US-020..US-027.
- **EP-003 Showcase** (21 pts): US-030..US-033.
- **EP-004 Enablers** (8 pts): US-040, US-041.
- **Ordem recomendada**: EP-001 → EP-002 → EP-003 → EP-004 (fechamento).
- **Meta**: fluxo CRUD web↔API↔Postgres, `/docs` publicado, `/health`/`/metrics` verdes, cobertura ≥95% domain+app, E2E crítico.

### Release 2 — R1 (fora do MVP — Won't)
- **EP-100 Mobile Dioxus** [TECH/funcional]: Login, Perfil, Projects (list/detail/form), Showcase (galeria/detalhe). Stack `config-mobile-dioxus-rs` + `backend-dioxus-api-client-rs` + `core-dioxus-*` + `test-dioxus-*-rs`.
- **Módulos de vitrine R1**: Gateway (#1), Bulk Process (#11), Feature Flags (#19), PDF (#15), Observability avançada (#18) — via `openspec-propose` por release.

> Release 2/R1 **não** conta nos totais do MVP acima; está registrado para continuidade.

---

## 6. Trade-offs e itens Won't (motivo)

| Item | MoSCoW | Motivo |
|---|---|---|
| Mobile Dioxus no MVP | **Won't** | Custo alto (toolchain/assinatura/stores); não bloqueia critérios de sucesso; plano mestre §6 manda "Dioxus depois". |
| Módulos R1–R4 (Gateway/Bulk/Flags/PDF/IA…) | **Won't** | Roadmap de vitrine pós-MVP; exigem modelagem própria por release. |
| `PortfolioHealthCalculator` em memória | **Could** | Default é agregação SQL no `HealthQuery` (RNF-001); calculator só se necessário. |
| OAuth/social login | **Won't** | Fora do escopo do MVP (RF-010 só e-mail/senha). |
| OTel backend (Jaeger/Grafana) gerenciado | **Could** | Traces emitidos; backend de visualização fica para R1/Observability avançada. |

---

## 7. Decisões de priorização (T06 — registros do planner)

### DEC-011 — Matriz de status do Project (resolve PEND-001)
- **ID:** DEC-011 · **Data:** 2026-12-11 · **Tema:** Ciclo de vida do projeto
- **Contexto:** RN-001 exige status para arquivamento; faltava a matriz de transições.
- **Decisão:** `ProjectStatus = Planned → InProgress → Completed/Cancelled → Archived`. Transições **somente para frente**; `Archived` é **terminal** (reabertura futura via T08).
- **Motivação:** estados claros, evita reabertura acidental, alinha UI de arquivamento.
- **Impactos:** `Project::change_status(to)` valida transição; botão "Arquivar" só em `Completed/Cancelled`.
- **Ações decorrentes:** testes unitários de transição + E2E de arquivamento.
- **Aprovadores:** dono do portfólio.

### DEC-012 — Membro único por e-mail normalizado dentro da equipe (resolve PEND-002)
- **ID:** DEC-012 · **Data:** 2026-12-11 · **Tema:** Unicidade de membro
- **Contexto:** RN-004 não definia a chave de unicidade nem multi-equipe.
- **Decisão:** Membro é único **por e-mail normalizado dentro da equipe**; a mesma pessoa pode participar de N equipes (Member interno ao Team). RN-004 aplica-se **por equipe**.
- **Motivação:** e-mail é identidade natural e estável; Member interno simplifica o aggregate.
- **Impactos:** `Team::add_member` deduplica por `MemberEmail`; sem tabela global de membros.
- **Ações decorrentes:** teste unitário de dedupe + E2E.
- **Aprovadores:** dono.

### DEC-013 — Validação síncrona do owner via `UserDirectoryPort` (resolve PEND-003)
- **ID:** DEC-013 · **Data:** 2026-12-11 · **Tema:** Integração Catalog↔Identity
- **Contexto:** RN-002 exige dono válido; havia dúvida síncrono vs eventual.
- **Decisão:** Validação **síncrona** no create/assign via `UserDirectoryPort`; falha com a **lista completa** de `DomainErrors` se owner inexistente.
- **Motivação:** integridade forte do dono; consistência imediata no cadastro.
- **Impactos:** chamada leve in-process entre módulos; sem join cross-BC.
- **Ações decorrentes:** implementar `UserDirectoryPort` no módulo identity; testar caminho de erro.
- **Aprovadores:** dono.

### DEC-014 — ShowcaseEntry em `Done` exige README + demo link (resolve PEND-004)
- **ID:** DEC-014 · **Data:** 2026-12-11 · **Tema:** Invariante do Showcase
- **Contexto:** Sup-01 definia apenas README obrigatório em `Done`.
- **Decisão:** `status == Done` exige **README + link de demonstração** obrigatórios.
- **Motivação:** a vitrine só é útil com narrativa e demo acessível.
- **Impactos:** `ShowcaseEntry::publish()` valida ambos; seed deve prever links.
- **Ações decorrentes:** testes unitários de publish + E2E da edição.
- **Aprovadores:** dono.

### DEC-015 — `web-leptos` consome a API Axum via HTTP (resolve PEND-007)
- **ID:** DEC-015 · **Data:** 2026-12-11 · **Tema:** Arquitetura de apresentação
- **Contexto:** PEND-007: SSR in-process vs HTTP.
- **Decisão:** `web-leptos` consome a **API Axum via HTTP** usando `frontend-repository-leptos` (reqwest/server fns); **não** chama domínio in-process.
- **Motivação:** web como cliente; API como fonte da verdade; preserva extração/deploy independente e o mesmo contrato para o mobile futuro.
- **Impactos:** tasks `interface:repository` obrigatórias; erros HTTP preservam `{errors:[...]}` (RN-008).
- **Ações decorrentes:** mapear `DomainErrors`→DTO HTTP e exibir lista no web.
- **Aprovadores:** ddd-lead/dono.

### DEC-016 — `Technology` como catálogo global normalizado (resolve PEND-008)
- **ID:** DEC-016 · **Data:** 2026-12-11 · **Tema:** Modelo de tecnologia
- **Contexto:** RN-005 exigia tag normalizada; faltava escopo (global vs por projeto).
- **Decisão:** `Technology` é **catálogo global normalizado** (`TechTag` normalizada, reutilizável, unicidade global).
- **Motivação:** reuso e consistência; evita duplicação de tags equivalentes.
- **Impactos:** índice único em `technologies.tag`; `Project` referencia `TechId`.
- **Ações decorrentes:** migration com unique index; teste de duplicata.
- **Aprovadores:** dono.

---

## 8. Complemento — EP-107 Precificador/Auditor Mercado Livre (MVP nº 1)

**Baseado em**: `docs/discovery/ml-pricer/*` (RF-015..RF-023, RN-010..RN-019, RNF-016..RNF-025) + `stories.md` §EP-107
**Data**: 2026-12-30
**Método**: MoSCoW + Matriz Valor × Esforço × Risco × Urgência + quick wins + ROI relativo
**Total**: **6 stories** (US-050..US-055) · **50 story points** (Fibonacci)
**Critério de pronto**: substituir a planilha de margens atual pela tela do Hub na operação do dono.

### 8.1 Classificação MoSCoW

| ID | Story | MoSCoW | Justificativa |
|---|---|---|---|
| US-050 | VOs + aggregate `Offer` (gestão de ofertas) | **Must** | Base do BC-04; sem oferta validada não há cálculo/importação (RF-015/RN-009/010/014/015). |
| US-051 | Cálculo de "você recebe", lucro, margem e preço sugerido | **Must** | Valor central do precificador (RF-016/017/RN-011/012/013). |
| US-052 | Relatório de divergências de anúncio | **Must** | "Auditor" do produto; dor explícita da planilha (RF-019/RN-016). |
| US-053 | Importação assistida CSV com relatório de rejeitadas | **Must** | Migrar a base atual sem digitação manual (RF-020/RN-017). |
| US-054 | API REST autenticada + OpenAPI + métricas | **Must** | Contrato/segurança/telemetria do BC (RF-018/023, RNF-018/019/021). |
| US-055 | Web admin do precificador (painel/CRUD/importação/divergências) | **Must** | Critério de pronto é a tela do Hub substituir a planilha (RF-022/RNF-024). |
| — | Escrita/ajuste automático no ML, campanhas, publicação | **Won't (MVP)** | Fora do escopo explícito; v1 somente leitura/importação assistida (RN-019). |
| — | API real do Mercado Livre / fornecedor / Protheus | **Won't (MVP)** | Sem contrato estável; porta futura só leitura (DEC-026). |
| — | Impostos no cálculo | **Won't (MVP)** | Hipótese `[suposição]` fora do MVP (PEND-011); se entrar, T08/T09. |
| — | Mobile Dioxus do precificador | **Won't (MVP)** | DEC-030; web cobre o critério de pronto. |
| — | Multi-tenant/owner por usuário | **Won't (MVP)** | Acesso compartilhado `admin`/`member` (DEC-027/PEND-015). |
| — | Vínculo ao Catalog | **Won't (MVP)** | Catalog Separate Ways; futura referência por ID (DEC-022/PEND-016). |
| — | Exportação CSV/PDF no MVP | **Won't (MVP)** | `[suposição]` fora do MVP (PEND-016). |
| — | Múltiplos custos por quantidade/faixa | **Won't (MVP)** | `[suposição]` custo único por oferta (PEND-012). |

> **Should/Could no EP-107**: nenhuma story rebaixada — o escopo do MVP nº 1 já é enxuto e todas as 6 stories são necessárias para o critério de pronto.

### 8.2 Matriz Valor × Esforço × Risco × Urgência

**Escala**: Valor A(lto)/M(édio)/B(aixo) · Esforço = pontos Fibonacci · Risco A/M/B · Urgência A/M/B.

| ID | Valor | Esforço | Risco | Urgência | MoSCoW | ROI (Valor/Esforço) |
|---|---|---|---|---|---|---|
| US-050 | A | 8 | M | A | Must | Médio-alto |
| US-051 | A | 8 | M | A | Must | Médio-alto (regra central; risco de fórmula PEND-009) |
| US-052 | A | 5 | B | M | Must | **Alto (quick win)** |
| US-053 | A | 8 | M | A | Must | Médio-alto (risco de formato PEND-012) |
| US-054 | A | 8 | M | A | Must | Médio-alto |
| US-055 | A | 13 | M | M | Must | Médio (maior esforço do EP-107) |

### 8.3 Quick wins e ordem de execução sugerida

- **Quick win**: US-052 (Alto valor / 5 pts / Baixo risco) — depois de US-051.
- **Grandes apostas**: US-050 (fundação), US-051 (fórmula), US-053 (importação), US-054 (API), US-055 (web).
- **Ordem recomendada**: US-050 → US-051 → US-052 → US-053 → US-054 → US-055 (fechamento).
- **Pré-requisito de gate**: PEND-009/010/012/018 (fórmulas/arredondamento/planilha) validadas no T10/T11 antes de US-051/US-053.

### 8.4 Trade-offs e itens Won't (motivo)

| Item | MoSCoW | Motivo |
|---|---|---|
| Escrita/ajuste automático/campanhas no ML | **Won't** | Fora do MVP; risco de API/credenciais; v1 somente leitura (RN-019). |
| Impostos | **Won't** | Não citados no plano; `[suposição]` fora do MVP (PEND-011). |
| Mobile | **Won't** | DEC-030; custo alto sem ganho para o critério de pronto. |
| Multi-tenant/owner | **Won't** | Uso solo/equipe pequena; acesso compartilhado autenticado (DEC-027). |
| Export CSV/PDF | **Won't** | O relatório é a própria tela; export fica para depois (PEND-016). |
| Vínculo ao Catalog | **Won't** | Sem necessidade confirmada; Catalog Separate Ways (DEC-022). |
