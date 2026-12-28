# Repositório Base EskCti

Template de partida para projetos com DDD e arquitetura limpa/hexagonal, já com skills e agentes de IA configurados.

## Para que serve

Começar projeto novo (ou modernizar legado) sem reinventar estrutura: padrões de domínio, aplicação e infraestrutura, agentes de papel (analista, arquiteto, planejador, implementador, revisor) e regra de análise antes de código.

## Como usar

1. Clone este repositório como base do novo projeto.
2. Atualize os submódulos (skills) com `git submodule update --init --recursive`.
3. Peça ao agente a análise do problema; a implementação só começa com backlog aprovado.

## O que vem pronto

- Skills DDD/Clean/Hexagonal multi-stack (Rust, Java, C#, Kotlin, TypeScript) e trilha de modernização Protheus/ADVPL/TLPP — ver [skills-ddd-clean-arch-hex](https://github.com/EskCti/skills-ddd-clean-arch-hex)
- Agentes de IA por papel e fluxo requisito → análise → planejamento → desenvolvimento
- Estrutura Rust (crates domain/application/infra), migrations, Docker e OpenSpec
- Padrões de nomenclatura, testes e CI/CD

> Modernização de legado é o meu trabalho: Protheus/ADVPL/TLPP e sistemas PHP/Java/C# para arquitetura limpa com DDD, usando agentes de IA com padrão.
