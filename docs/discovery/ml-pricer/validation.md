# Validação e Gate — Precificador/Auditor Mercado Livre (T10/T11)

**Data**: 2026-12-30
**Escopo**: MVP nº 1 do complemento — BC-04 `ml-pricing` (change de planejamento `ml-pricer-mvp`, `skip_specs: true`)
**Fontes**: `docs/discovery/ml-pricer/{elicitation.md,spreadsheet-analysis.md,requirements.md,ddd-analysis.md,delivery-inventory.md,domain-model.md,screens.md}` + `docs/modeling/portfolio-base/*` + `docs/planning/portfolio-base/{stories,dor,traceability,prioritization,backlog}.md` (§EP-107)

> **Nota de transparência**: o gate foi registrado pelo fluxo de planejamento a partir das hipóteses documentadas (`[suposição]`). O dono (Edson) é o validador; as pendências PEND-009..PEND-018 são confirmadas explicitamente no início da change `ep-107-ml-pricer` (ou viram T08/T09 se divergirem). Nenhum código foi escrito nesta change.

---

## T10 — Termo de Validação de Requisitos

| Campo T10 | Conteúdo |
|---|---|
| **Projeto/Versão** | Complemento Portfolio Hub — Precificador/Auditor Mercado Livre (MVP nº 1) · v0.1 (discovery + modelagem DDD + backlog) |
| **Escopo validado** | RF-015..RF-023, RN-010..RN-019, RNF-016..RNF-025; BC-04 `ml-pricing` (SD-07); EP-107 (US-050..US-055; 34 tasks); telas web `/pricing`, `/pricing/offers/new`, `/pricing/offers/{id}`, `/pricing/import`, `/pricing/divergences`; DEC-021..DEC-031; PEND-009..PEND-018. |
| **Stakeholders revisores** | Edson (dono do portfólio — vendedor ML + drop; operador e validador); `domain-architect`/`delivery-planner`/`quality-reviewer` (papéis de planejamento) |
| **Itens aprovados** | RF-015..RF-023; RN-010..RN-019; RNF-016..RNF-025; DEC-021..DEC-031; EP-107 e as 6 stories (US-050..US-055) no backlog/stories/dor/traceability/prioritization; escopo/fora de escopo (somente leitura/importação assistida; sem escrita no ML; sem impostos; sem mobile; sem multi-tenant; sem vínculo ao Catalog; sem export) |
| **Itens com ressalva** | Fórmula de margem (PEND-009), tarifa/frete (PEND-010), impostos fora do MVP (PEND-011), formato da planilha/importação (PEND-012), critérios/severidade de divergência (PEND-013), dados fiscais/formatos (PEND-014), acesso compartilhado (PEND-015), upload vs colar/export/Catalog (PEND-016), exemplos reais de aceite (PEND-017), arredondamento/limites (PEND-018) — todas `[suposição]` exploradas em cenários A–H e validadas no gate T10/T11/início de `ep-107-ml-pricer` |
| **Itens pendentes** | Nenhuma pendência crítica sem plano: PEND-009..PEND-017 têm responsável (dono), marco (gate T10/T11) e próxima ação; PEND-018 (baixo/médio) no início de `ep-107-ml-pricer` (dono + `ddd-implementer`) |
| **Decisões associadas** | DEC-021..DEC-031 (`ddd-operational-notes.md` §5) |
| **Riscos conhecidos** | Fórmula/tarifa/frete divergente da prática do dono; planilha heterogênea; dados fiscais incompletos; API ML sem contrato estável; dispersão Hub/ML/Protheus; LGPD/planilha real; escopo superestimado — mitigações registradas em `ddd-operational-notes.md` §7 |
| **Próximos passos** | (1) Confirmar PEND-009..PEND-018 no início de `ep-107-ml-pricer`; (2) abrir a change de implementação `ep-107-ml-pricer` (specs de comportamento observável + design + tasks inside-out derivadas do §EP-107); (3) implementar/validar DoD completo (fmt/clippy/test/coverage ≥95%/E2E/memory-check/CI) |
| **Data da validação** | 2026-12-30 |
| **Veredito** | 🟢 **PRONTO** (com ressalvas controladas — hipóteses PEND-009..PEND-018 com plano de confirmação) |
| **Aprovador/Validador** | Dono do portfólio (Edson) — **assinatura registrada no gate de planejamento**; confirmação das ressalvas no início de `ep-107-ml-pricer` |

---

## T11 — Checklist de prontidão para desenvolvimento (DoR) por story

Critérios: (1) Necessidade · (2) Clareza · (3) Critérios de aceite (GWT) · (4) Regras relacionadas · (5) Dependências · (6) Dúvidas críticas · (7) Viabilidade técnica · (8) Dados/integrações · (9) Prioridade · (10) Validador.

| Story | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | Veredito |
|---|---|---|---|---|---|---|---|---|---|---|---|
| US-050 VOs + `Offer` | Sim | Sim | Sim | RN-010/014/015 | Sim | Sim (PEND-014/018 com plano) | Sim | Sim | Must | Dono | **PRONTO** |
| US-051 Cálculo margem/preço sugerido | Sim | Sim | Sim | RN-011/012/013 | Sim | Sim (PEND-009/010/012/018 com plano) | Sim | Sim | Must | Dono | **PRONTO** |
| US-052 Divergências | Sim | Sim | Sim | RN-016 | Sim | Sim (PEND-013 com plano) | Sim | Sim | Must | Dono | **PRONTO** |
| US-053 Importação assistida CSV | Sim | Sim | Sim | RN-014/015/017 | Sim | Sim (PEND-012/016 com plano) | Sim | Sim | Must | Dono | **PRONTO** |
| US-054 API + OpenAPI + métricas | Sim | Sim | Sim | RN-018/019 | Sim | Sim | Sim | Sim | Must | Dono | **PRONTO** |
| US-055 Web admin do precificador | Sim | Sim | Sim | RN-008/018 | Sim | Sim | Sim | Sim | Must | Dono | **PRONTO** |

**Resultado:** 6/6 **PRONTO** (com ressalvas controladas).

---

## Matriz de validação (T10/T11 — visão do dono/coordenador)

| Épico/Story | Validador | Status | Pendência/Ressalva | Próxima ação |
|---|---|---|---|---|
| EP-107 (US-050..US-055) | Dono | **Validado com ressalvas** | PEND-009..PEND-018 são hipóteses `[suposição]` (fórmula/tarifa/frete/impostos/planilha/divergência/fiscal/acesso/importação/arredondamento) | Confirmar no início de `ep-107-ml-pricer`; divergência vira T08/T09 |
| US-050 (`Offer`/VOs) | Dono | **Validado** | RN-015 sem default; `NCM`/`EAN`/`CSOSN` sempre da fonte | Confirmar formatos (PEND-014) |
| US-051 (Cálculo) | Dono | **Validado com ressalva** | Fórmula/tarifa/frete/arredondamento `[suposição]` | Validar com exemplos reais (PEND-009/010/017/018) |
| US-052 (Divergências) | Dono | **Validado com ressalva** | Limiares/severidades `[suposição]` | Confirmar RN-016 (PEND-013) |
| US-053 (Importação CSV) | Dono | **Validado com ressalva** | Formato real da planilha/upsert/limites | Enviar amostra anonimizada (PEND-012/016) |
| US-054 (API/OpenAPI/métricas) | Dono | **Validado** | — | Incluir no E2E `ml_pricing_e2e.rs` |
| US-055 (Web admin) | Dono | **Validado** | WCAG 2.2 AA no DoD das tasks de UI | Checklist no DoD de `interface:page`/`form-web` |
| RNF-016 (performance) | Dono/TI | **Com ressalva** | A medir na implementação (p95 < 200 ms local, 10k) | Benchmark/k6 no fechamento do EP-107 |
| RNF-024 (WCAG 2.2 AA) | TI | **Com ressalva** | Critério entra no DoD das tasks de UI | Auditoria/checklist no DoD |

---

## Veredito do gate

| Critério | Situação |
|---|---|
| Discovery com RF/RN/RNF/PEND e critérios testáveis + exemplos numéricos A–H | ✅ |
| Modelagem DDD (BC-04 `ml-pricing`, SD-07, context map, tático, DEC-021..DEC-031, PEND-009..PEND-018) | ✅ |
| Backlog EP-107 com escopo/fora de escopo, critério de pronto, stories com telas e 34 tasks inside-out (Agent + Prompt) | ✅ |
| DoR/T11 e rastreabilidade RF/RN/RNF sem órfãos (`traceability.md` §8) | ✅ (6/6 stories PRONTO; 9/9 RF, 10/10 RN, 10/10 RNF mapeados) |
| Pendências de impacto Alto/Médio com responsável, marco e próxima ação | ✅ (PEND-009..PEND-018) |
| Nenhum código/API/migration/dependência alterado nesta change | ✅ (somente `docs/` e `openspec/`) |
| Próximo passo documentado | ✅ change de implementação `ep-107-ml-pricer` após o backlog aprovado |

**Veredito:** 🟢 **PRONTO** para abrir a change de implementação **`ep-107-ml-pricer`** (com as ressalvas PEND-009..PEND-018 confirmadas no seu início).

**Assinatura (registro de gate):** Dono do portfólio — Edson · **Data:** 2026-12-30

---

## Confirmação de ressalvas no início de `ep-107-ml-pricer` (2026-12-31)

**Registro**: o dono do portfólio (Edson) confirmou explicitamente, no início da execução da change `ep-107-ml-pricer`, **todas** as hipóteses PEND-009..PEND-018 aprovadas com ressalva no gate T10/T11, sem divergência que exija T08/T09:

| Pendência | Confirmação (2026-12-31) |
|---|---|
| PEND-009 | Margem calculada sobre o preço de venda; lucro = "você recebe" − custo. |
| PEND-010 | Tarifa percentual + fixa; frete fixo por item; sem impostos. |
| PEND-011 | Impostos fora do MVP. |
| PEND-012 | CSV canônico de 11 colunas, upload multipart e upsert por `code`; amostra sintética é a referência. |
| PEND-013 | Divergências: `Loss` Critical; `MarginBelowTarget` High (gap ≥ 500 bps) / Medium (< 500 bps); `MissingCost` Medium; `MissingTaxData` Low; `InvalidTaxData` Low. |
| PEND-014 | `NCM` 8 dígitos, `EAN` 8/12/13/14 dígitos, `CSOSN` 3 dígitos; opcionais, sem default. |
| PEND-015 | Acesso compartilhado `admin`/`member`; sem owner/multi-tenant. |
| PEND-016 | Upload/colagem CSV; sem exportação CSV/PDF; Catalog Separate Ways (sem vínculo). |
| PEND-017 | Cenários A–H sintéticos seguem como critérios de aceite do MVP. |
| PEND-018 | Arredondamento half-up inteiro; limites `PRICING_IMPORT_MAX_BYTES` default 2 MiB e `PRICING_IMPORT_MAX_ROWS` default 10.000. |

**Veredito:** 🟢 hipóteses confirmadas; implementação da change `ep-107-ml-pricer` liberada sem T08/T09.
