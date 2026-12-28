# Portfolio Hub EskCti (`portfolio-base`)

Monorepo **Rust full-stack** (monólito modular, um módulo por Bounded Context) que é ao mesmo tempo **produto, vitrine e base reutilizável**: catálogo de projetos/equipes/tecnologias, vitrine de 20 ideias de produto/serviço e ponte para modernização **Totvs Protheus** (`crates/mock-protheus`).

**Problema que ele resolve:** mostrar — com código rodando, não só texto — como modernizar legado e construir produto novo com DDD e arquitetura limpa/hexagonal, usando agentes de IA com padrão.
**O que já roda:** bootstrap/CI/Docker, Identity (Argon2/JWT, RBAC), Catalog (projetos, equipes, tecnologias, dashboard de saúde), Showcase (vitrine das ideias), web Leptos SSR e mobile Dioxus.
**Método:** skills e agentes em [skills-ddd-clean-arch-hex](https://github.com/EskCti/skills-ddd-clean-arch-hex), incluindo a trilha de modernização Protheus/ADVPL/TLPP; análise antes de código e backlog aprovado antes de implementar.

Stack: Rust · Axum · Leptos · Dioxus · SQLx/Postgres · Docker · OpenSpec

## Para que serve

- **Vitrine técnica:** ideias, projetos e a trilha Protheus conectados a provas executáveis.
- **Base de projeto novo:** estrutura domain/application/infra, agentes por papel e padrões de testes/CI para começar sem reinventar.
- **Laboratório de MVP:** módulo novo entra no monólito reaproveitando Identity/Catalog (próximo: precificador/auditor Mercado Livre — ver `docs/planning/plano-complemento-portfolio-hub.md`).

## Como usar

1. Clone e suba o ambiente com Docker Compose (ver `.env.example`).
2. Atualize os submódulos (skills) com `git submodule update --init --recursive`.
3. Planejamento e modelagem vivem em `docs/planning/` e `docs/modeling/`; o backlog canônico é `docs/planning/portfolio-base/backlog.md`.

> Modernização de legado é o meu trabalho: Protheus/ADVPL/TLPP e sistemas PHP/Java/C# para arquitetura limpa com DDD, usando agentes de IA com padrão.
