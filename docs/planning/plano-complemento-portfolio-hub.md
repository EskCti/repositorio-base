# Plano de complemento do Portfolio Hub (`portfolio-base`)

Data: 2026-12-28. Status: aguardando aprovação para implementação. Nenhum código alterado por este plano.

## Contexto

O `portfolio-base` já é o **Portfolio Hub**: monorepo Rust full-stack (monólito modular, um módulo por Bounded Context em `crates/api`), catálogo de projetos/equipes/tecnologias, vitrine das 20 ideias de produto/serviço, ponte para Protheus (`crates/mock-protheus`) e mobile Dioxus. EP-000..EP-003 implementados; backlog canônico EP-000..EP-004 em `docs/planning/portfolio-base/backlog.md`.

As 20 ideias já estão na vitrine. O complemento não é adicionar ideias — é conectar **ideias ↔ método (skills Protheus) ↔ prova real (MVP)**.

## Ações propostas

### 1. Trilha "Modernização Protheus" no Showcase
- Seção/página ligando as ideias 6 (API REST TLPP), 7 (portal do cliente), 12 (modernização strangler) e 13 (integração Protheus × marketplaces) às skills publicadas em `skills-ddd-clean-arch-hex` (`req-protheus-discovery`, `req-protheus-migration-strategy`, `backend-protheus-api-tlpp`, `core-protheus-anticorruption`, `test-protheus-contract`).
- `mock-protheus` como demonstração viva da fronteira com o ERP (contrato, idempotência, erro fiscal simulado).
- Critério de pronto: visitante entende problema → método → prova em uma tela.

### 2. MVP nº 1: precificador/auditor Mercado Livre (ideias 1+2)
- Novo módulo no monólito reaproveitando Identity/Catalog: custo do fornecedor, tarifa, frete, "você recebe", margem alvo e relatório de divergências de anúncio.
- Domínio real vivido pelo autor (vendedor ML + drop), cliente conhecido: vendedor de marketplace.
- Fora do MVP: ajuste automático de campanha e escrita no ML (só leitura/relatório na v1).
- Critério de pronto: planilha de margens atual substituída pela tela do Hub para a própria operação.

### 3. Foco anti-dispersão
- 20 ideias permanecem vitrine; implementação apenas do MVP nº 1 e da trilha Protheus.
- Ideia nova só entra com uma saindo ou com cliente pagante.

### 4. Documentação
- README da raiz refletindo o Portfolio Hub (não só template).
- Este plano referenciado no backlog canônico após aprovação.

## Ordem sugerida

1. README + trilha Protheus no Showcase (vitrine, baixo risco).
2. Discovery do precificador com `req-discovery`/`analyse/*` e backlog aprovado.
3. Implementação do MVP por módulo, com testes de contrato onde houver integração.

## Riscos

- Dispersão entre Hub, ML e prospecção Protheus: mitigado pelo foco em 1 MVP.
- Integração real com ML/fornecedor sem API oficial estável: v1 somente leitura e importação assistida.
- Valor fiscal nunca inventado: NCM/EAN/CSOSN vêm da fonte, dúvida vira pergunta aberta.
