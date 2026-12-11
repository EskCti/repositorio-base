# Definition of Ready (DoR) — Portfolio Hub (MVP)

**Baseado em**: T11 (Checklist de Prontidão para Desenvolvimento) + `stories.md` + `prioritization.md` + `traceability.md`
**Data**: 2026-12-11
**Gate**: nenhuma story entra em sprint/implementação sem **PRONTO** aqui.
**Totais**: 24 stories · **24 PRONTO** · 0 NÃO PRONTO.

> Critérios T11: (1) Necessidade · (2) Clareza · (3) Critérios de aceite · (4) Regras relacionadas · (5) Dependências · (6) Dúvidas críticas · (7) Viabilidade técnica · (8) Dados/integrações · (9) Prioridade · (10) Validador.

---

## 1. Checklist DoR por story

### EP-000 — Bootstrap

| Story | 1 Nec. | 2 Clareza | 3 CA (GWT) | 4 RN | 5 Dep. | 6 Dúvidas | 7 Viab. | 8 Dados/Integr. | 9 Prior. | 10 Validador | Veredito |
|---|---|---|---|---|---|---|---|---|---|---|---|
| US-000 Scaffold + `/health` | Sim | Sim | Sim | N/A | Sim | Sim | Sim | Sim | Sim (Must) | Dono/TI | **PRONTO** |
| US-001 Shared kernel | Sim | Sim | Sim | Sim (RN-008/009) | Sim | Sim | Sim | N/A | Sim (Must) | Dono/TI | **PRONTO** |
| US-002 Docker + mock Protheus | Sim | Sim | Sim | N/A | Sim | Sim | Sim | Sim | Sim (Must) | Dono/TI | **PRONTO** |
| US-003 CI/CD | Sim | Sim | Sim | N/A | Sim | Sim | Sim | Sim | Sim (Must) | Dono/TI | **PRONTO** |
| US-004 SQLx + migrations + AGENTS | Sim | Sim | Sim | Sim (RNF-006) | Sim | Sim¹ | Sim | Sim | Sim (Must) | Dono/TI | **PRONTO** |

¹ PEND-006 (sqlx puro vs sqlx-cli no CI) segue aberta como **escolha de implementação** de baixo impacto; não bloqueia o DoR (viabilidade conhecida, decisão no `ddd-implementer`).

### EP-001 — Identity

| Story | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | Veredito |
|---|---|---|---|---|---|---|---|---|---|---|---|
| US-010 Registro + hash | Sim | Sim | Sim | RN-007/009 | Sim | Sim | Sim | Sim | Must | Dono/TI | **PRONTO** |
| US-011 Login + JWT | Sim | Sim | Sim | RN-007 | Sim | Sim | Sim | Sim | Must | Dono/TI | **PRONTO** |
| US-012 RBAC admin | Sim | Sim | Sim | RN-006 | Sim | Sim | Sim | Sim | Must | Dono/TI | **PRONTO** |
| US-013 Perfil + senha | Sim | Sim | Sim | RN-007 | Sim | Sim | Sim | Sim | Must | Dono/TI | **PRONTO** |
| US-014 Web auth | Sim | Sim | Sim | RN-006/008 | Sim | Sim² | Sim | Sim | Must | Dono/TI | **PRONTO** |

² PEND-007 resolvida (DEC-015: web consome API via HTTP) — dúvida fechada.

### EP-002 — Catalog

| Story | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | Veredito |
|---|---|---|---|---|---|---|---|---|---|---|---|
| US-020 VOs Catalog | Sim | Sim | Sim | RN-003/005/009 | Sim | Sim | Sim | N/A | Must | Dono/TI | **PRONTO** |
| US-021 Project + owner | Sim | Sim | Sim | RN-001/002/003 | Sim | Sim³ | Sim | Sim | Must | Dono/TI | **PRONTO** |
| US-022 Team + Member | Sim | Sim | Sim | RN-004 | Sim | Sim⁴ | Sim | Sim | Must | Dono/TI | **PRONTO** |
| US-023 Technology | Sim | Sim | Sim | RN-005 | Sim | Sim⁵ | Sim | Sim | Must | Dono/TI | **PRONTO** |
| US-024 Vínculos N:N | Sim | Sim | Sim | N/A | Sim | Sim | Sim | Sim | Must | Dono/TI | **PRONTO** |
| US-025 Listagem | Sim | Sim | Sim | RNF-001 | Sim | Sim | Sim | Sim | Must | Dono/TI | **PRONTO** |
| US-026 Dashboard | Sim | Sim | Sim | RNF-001 | Sim | Sim | Sim | Sim | Must | Dono/TI | **PRONTO** |
| US-027 Web Catalog | Sim | Sim | Sim | RN-001/008 | Sim | Sim | Sim | Sim | Must | Dono/TI | **PRONTO** |

³ PEND-001 resolvida (DEC-011: status só para frente, Archived terminal). ⁴ PEND-002 resolvida (DEC-012). ⁵ PEND-008 resolvida (DEC-016).

### EP-003 — Showcase

| Story | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | Veredito |
|---|---|---|---|---|---|---|---|---|---|---|---|
| US-030 Seed 20 ideias | Sim | Sim | Sim | N/A | Sim | Sim | Sim | Sim (seed) | Must | Dono | **PRONTO** |
| US-031 ShowcaseEntry + publish | Sim | Sim | Sim | DEC-014 | Sim | Sim⁶ | Sim | Sim | Must | Dono | **PRONTO** |
| US-032 Leitura pública | Sim | Sim | Sim | N/A | Sim | Sim | Sim | Sim | Must | Dono/Recrutador | **PRONTO** |
| US-033 Web Showcase | Sim | Sim | Sim | DEC-014/RN-008 | Sim | Sim | Sim | Sim | Must | Dono | **PRONTO** |

⁶ PEND-004 resolvida (DEC-014: `Done` exige README + demo link).

### EP-004 — Enablers

| Story | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | Veredito |
|---|---|---|---|---|---|---|---|---|---|---|---|
| US-040 OpenAPI `/docs` | Sim | Sim | Sim | N/A | Sim | Sim | Sim | Sim | Must | Recrutador/CTO | **PRONTO** |
| US-041 Observability | Sim | Sim | Sim | RNF-008 | Sim | Sim⁷ | Sim | Sim | Must | Dono/TI | **PRONTO** |

⁷ PEND-005 (axum-prometheus vs manual) é escolha de implementação de baixo impacto; viabilidade conhecida; decisão no `ddd-implementer`. Não bloqueia DoR.

---

## 2. Matriz de Validação (visão do Coordenador de TI)

| Épico/Story | Validador | Status | Pendência/Ressalva | Próxima Ação |
|---|---|---|---|---|
| EP-000 (US-000..004) | Dono / TI | **Validado** | PEND-006 (migração no CI) é escolha técnica | Decidir no inicio da Fase 3 |
| EP-001 (US-010..014) | Dono / TI | **Validado** | — | Iniciar após EP-000 |
| EP-002 (US-020..027) | Dono / TI | **Validado** | US-027 é o maior esforço (13 pts) | Fatiar em sessões; sem corte |
| EP-003 (US-030..033) | Dono | **Validado** | — | Iniciar após Catalog |
| EP-004 (US-040..041) | Recrutador/CTO / Dono | **Validado** | PEND-005 (crate de métricas) | Decidir no inicio da Fase 3 |
| RNF-003 (uptime) | Dono/TI | **Com ressalva** | É SLO operacional, não feature | Monitorar em produção |
| RNF-007 (exclusão LGPD) | Dono | **Pendente** | Fluxo "delete my data" fora do escopo do MVP | Avaliar US-015 ou adiar para R2 |
| RNF-013 (WCAG AA) | TI | **Com ressalva** | Sem critério explícito por tela | Incluir no DoD das tasks de UI |

---

## 3. Resumo do Gate DoR

| Resultado | Quantidade |
|---|---|
| PRONTO | **24** |
| NÃO PRONTO | 0 |

**Veredito:** 🟢 **24/24 stories PRONTAS**. As pendências remanescentes (PEND-005, PEND-006) são **decisões de implementação** de baixo impacto e não impedem o início da Fase 3. As ressalvas de RNF-003/RNF-007/RNF-013 estão registradas em `traceability.md` §6 e **não bloqueiam** o backlog do MVP.

---

## 4. Riscos herdados que afetam o DoR (registro)

| Risco | Impacto | Mitigação / decisão |
|---|---|---|
| Auth sem `config-auth-rs` | Médio | Construir com `core-*-rs` + `backend-controller-rs`; portas `PasswordHasher`/`TokenIssuer`; E2E 401/403. |
| PEND-005 (crate de métricas) | Baixo | Decidir no `ddd-implementer`; wrapper isola a escolha. |
| PEND-006 (migração no CI) | Baixo | Decidir no `ddd-implementer`; `sqlx::migrate!` é default. |
| RNF-007 exclusão LGPD | Médio (compliance) | Registrar como dívida; avaliar US-015 se o dono exigir no MVP. |
| RNF-013 acessibilidade | Baixo/Médio | Checklist WCAG no DoD de `interface:page`/`form-web`. |
| Web SSR × API (latência) | Baixo | DEC-015 (HTTP client); cache/otimização se necessário (R1). |

---

## 5. Conclusão

O DoR está **satisfeito** para as 24 stories do MVP. As decisões do dono de 2026-12-11 (PEND-001/002/003/004/007/008) **fecharam** as dúvidas de impacto Alto/Médio que a Fase 1 indicava como bloqueantes. O gate "sem código antes de backlog + DoR aprovados" está **atendido** — ver `backlog.md` §"Veredito de prontidão".
