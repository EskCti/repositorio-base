# Revisão final e lições aprendidas (T12) — Precificador/Auditor Mercado Livre

**Data**: 2026-12-30
**Escopo**: fechamento da change de planejamento `ml-pricer-mvp` (discovery + modelagem DDD + backlog EP-107; `skip_specs: true`)
**Referências**: `docs/discovery/ml-pricer/*`, `docs/modeling/portfolio-base/*`, `docs/planning/portfolio-base/*`, `docs/planning/plano-complemento-portfolio-hub.md`, `openspec/changes/ml-pricer-mvp/*`

---

## 1. Checklist de consistência ponta a ponta

| Item | Resultado |
|---|---|
| BC/VOs/rotas/fórmulas com o **mesmo nome** em discovery, modelagem e backlog (`BC-04 ml-pricing`, `Offer`, `OfferCode`, `SupplierCost`, `MarketplaceFee`, `ShippingCost`, `SalePrice`, `TargetMargin`, `TaxData`, `MarginCalculator`, `DivergencePolicy`, `/api/pricing/*`, `/pricing*`) | ✅ |
| RF-015..RF-023 rastreados em `requirements.md` → `stories.md` (US-050..US-055) → `traceability.md` §8 → `backlog.md` §EP-107 | ✅ 9/9, 0 órfãos |
| RN-010..RN-019 registrados como T05 (`requirements.md` §4, `ddd-tactical-model.md` §8) e rastreados a story/task/teste | ✅ 10/10, 0 órfãos |
| RNF-016..RNF-025 com métrica/forma de verificação e mapeados | ✅ 10/10 mapeados (RNF-016 a medir na implementação; RNF-024 no DoD de UI) |
| PEND-009..PEND-018 com responsável, marco e próxima ação em `elicitation.md` (T07) e `ddd-operational-notes.md` §6 | ✅ |
| DEC-021..DEC-031 registrados em `ddd-operational-notes.md` §5 e referenciados em `ddd-strategic-model.md` §7 | ✅ |
| Sem requisito órfão (forward/backward em `traceability.md` §8) | ✅ |
| Sem planilha real/dados sensíveis versionados: amostra é sintética (`spreadsheet-analysis.md`); fixtures de teste devem ser sintéticas (RNF-023) | ✅ |
| DoR/T11 (`dor.md` + `validation.md`), traceability §8 e prioritization §8 completos | ✅ 6/6 stories PRONTO |
| Modelagem DDD (estratégico/tático/operacional) e `delivery-profile.md` atualizados com BC-04 | ✅ |
| Plano de complemento atualizado (item 2 concluído no planejamento; próximo passo `ep-107-ml-pricer`) | ✅ |

### 1.1 Quality gate (7 critérios) — resumo por grupo

| Grupo | Clareza | Completude | Consistência | Necessidade | Viabilidade | Verificabilidade | Rastreabilidade | Veredito |
|---|---|---|---|---|---|---|---|---|
| RF-015..RF-023 | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ (GWT + cenários A–H) | ✅ | **Aprovado com ressalvas** (hipóteses PEND) |
| RN-010..RN-019 | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ (exemplos numéricos) | ✅ | **Aprovado com ressalvas** (RN-011/012/013/016 `[suposição]`) |
| RNF-016..RNF-025 | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ (métricas/alvos) | ✅ | **Aprovado** (RNF-016/024 a verificar na implementação) |
| Stories US-050..US-055 | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ (GWT) | ✅ | **Aprovado com ressalvas** (PEND-009..PEND-018) |

**Ambiguidades/lacunas**: nenhuma aberta sem tratamento. Termos sensíveis a fórmula/limiares/planilha/fiscal foram explicitamente marcados `[suposição]` e associados a PEND com responsável e marco (gate T10/T11 / início de `ep-107-ml-pricer`); "rápido" foi quantificado em RNF-016 (p95 < 200 ms local, 10k ofertas).

---

## 2. T12 — Registro de lições aprendidas

| Campo T12 | Conteúdo |
|---|---|
| **Contexto** | Fechamento do planejamento do MVP nº 1 do complemento (precificador/auditor ML) na change `ml-pricer-mvp` (discovery → modelagem DDD → backlog EP-107). |
| **O que funcionou** | (1) Separar discovery/backlog (`skip_specs: true`) da implementação (`ep-107-ml-pricer`), respeitando o gate "sem código antes de backlog + DoR aprovados"; (2) transformar cada lacuna em hipótese explícita `[suposição]` + PEND com responsável/marco/próxima ação, em vez de inventar respostas; (3) exemplos numéricos A–H (incluindo inviável e divergências) como critérios de aceite testáveis; (4) fechar as fórmulas em domain services puros com dinheiro em centavos e percentual em bps desde o discovery. |
| **O que não funcionou** | Não houve entrevista/amostra real da planilha nesta rodada; a elicitação foi assistida por hipóteses documentais. |
| **Causa percebida** | Dependência de input do dono (planilha real e respostas às Open Questions) e ausência de gravação de entrevista. |
| **Impacto** | PEND-009..PEND-018 permanecem como ressalvas do gate; o backlog está pronto para desenvolvimento, mas a implementação não deve congelar fórmulas sem a confirmação do dono. |
| **Aprendizado** | Em produto cujo diferencial é fórmula de negócio, o discovery deve fixar exemplos numéricos e separar claramente "regra proposta" de "regra validada"; documentar o gate com ressalvas controladas evita bloquear o planejamento sem esconder risco. |
| **Ação de melhoria** | Na abertura de `ep-107-ml-pricer`: sessão curta com o dono para confirmar PEND-009/010/011/012/013/014/015/016/017/018 e substituir os cenários sintéticos por exemplos reais anonimizados; qualquer divergência vira T08/T09 antes de codar. |
| **Responsável** | Dono do portfólio + `delivery-planner`/`ddd-implementer` |
| **Evidência de sucesso** | PEND-009..PEND-018 fechadas (ou convertidas em T08/T09) nas primeiras tarefas de `ep-107-ml-pricer`; testes de aceite com os números confirmados pelo dono. |

---

## 3. Verificação final da change

| Verificação | Resultado |
|---|---|
| `git status --short` altera apenas `docs/` e `openspec/` | ✅ (11 arquivos modificados em `docs/`/`openspec/` + `docs/discovery/ml-pricer/` novo) |
| Nenhum código/API/migration/dependência alterado (sem mudanças em `crates/`, `migrations/`, `Cargo.toml`, `Cargo.lock`, `package.json`) | ✅ |
| `openspec validate ml-pricer-mvp --strict` (com `skip_specs: true`) | ✅ `Change 'ml-pricer-mvp' is valid` |
| Próximo passo documentado (`ep-107-ml-pricer`, após gate T10/T11) em `backlog.md`, `plano-complemento-portfolio-hub.md`, `ddd-operational-notes.md` e `validation.md` | ✅ |

**Conclusão:** a change de planejamento `ml-pricer-mvp` está **consistente e pronta para fechamento/arquivamento**; nenhum artefato de implementação foi criado. A implementação do MVP nº 1 deve começar pela change **`ep-107-ml-pricer`**, confirmando as ressalvas PEND-009..PEND-018 no seu início.
