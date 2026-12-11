# Requisitos Não Funcionais — Portfolio Hub

| ID | Categoria | Métrica | Alvo | Verificação |
|---|---|---|---|---|
| RNF-001 | Performance | p95 de listagem de projetos | < 200 ms (local, 10k registros) | teste de carga (k6/criterion) |
| RNF-002 | Performance | p95 de `GET /health` | < 20 ms | benchmark |
| RNF-003 | Disponibilidade | uptime mensal (deploy) | ≥ 99,5% | monitoração/SLO |
| RNF-004 | Segurança | rotas protegidas exigem JWT válido | 100% | teste E2E/autorização |
| RNF-005 | Segurança | senha em hash (Argon2/bcrypt) | nenhum texto puro | revisão + teste |
| RNF-006 | Segurança | segredos via env, nunca no repo | 0 segredos commitados | `gitleaks`/revisão |
| RNF-007 | Privacidade (LGPD) | dados pessoais mínimos e exclusão sob demanda | fluxo completo | teste + auditoria |
| RNF-008 | Observabilidade | traces em 100% das rotas HTTP; métricas por rota | cobertura total | inspeção `/metrics` + tracing |
| RNF-009 | Qualidade | cobertura domain+application | ≥ 95% | `cargo llvm-cov` |
| RNF-010 | Qualidade | `fmt` + `clippy -D warnings` limpos | 0 warnings | CI |
| RNF-011 | Manutenibilidade | fronteiras de camada (domain não depende de infra) | 0 violações | revisão/`cargo-depgraph` |
| RNF-012 | Portabilidade | build em linux amd64/arm64 | ambos | Docker multi-stage |
| RNF-013 | Acessibilidade | WCAG 2.2 AA nas telas críticas (Leptos) | sem violações críticas | auditoria automatizada |
| RNF-014 | Reprodutibilidade | ambiente dev sobe com 1 comando | `docker compose up` | teste de onboarding |
| RNF-015 | Memória (Rust) | sem vazamento óbvio em fechamento de épico | memory-check sem findings críticos | `cargo-valgrind`/`miri` (schedule) |
