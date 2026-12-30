## Why

O plano de complemento (`docs/planning/plano-complemento-portfolio-hub.md`) define o **MVP nº 1 — precificador/auditor Mercado Livre** como o próximo produto depois do README e da trilha Protheus, com um critério de pronto objetivo: substituir a planilha de margens atual pela tela do Hub para a operação do próprio autor (vendedor de marketplace com drop). Hoje não existe discovery, modelagem DDD nem backlog aprovado do precificador; implementar direto violaria o gate do repositório ("sem código antes de backlog + DoR aprovados") e arriscaria errar definições centrais (fórmula de margem, tarifa, frete, impostos, divergência, dados fiscais e formato da planilha). Esta change produz **discovery + modelagem DDD + backlog aprovado** do MVP para fechar esse gate antes da implementação.

## What Changes

- **Discovery do precificador/auditor Mercado Livre** (`docs/discovery/ml-pricer/`):
  - elicitação com o dono (vendedor ML + drop) e análise da planilha de margens atual como fonte de requisitos (sem versionar dados sensíveis), registrando regras, exemplos numéricos, exceções e dúvidas;
  - `requirements.md` com RF/RN/RNF/PEND e critérios de aceite, `ddd-analysis.md` com o BC `ml-pricing`, entidades/VOs/serviços/ports/use cases/DTOs/endpoints, `delivery-inventory.md` (superfícies) e `domain-model.md` (detalhamento);
  - escopo funcional do MVP a validar: custo do fornecedor, tarifa do marketplace, frete, "você recebe", margem alvo, preço atual/sugerido, importação assistida (somente leitura/planilha) e relatório de divergências de anúncio; dados fiscais `NCM`/`EAN`/`CSOSN` sempre vindos da fonte, nunca inventados;
  - fora do MVP (registrado explicitamente): escrita/ajuste automático no Mercado Livre, campanhas, integração real de escrita com API do ML, multi-tenant, mobile e qualquer automação de publicação.
- **Modelagem DDD do novo BC `ml-pricing`** no monólito modular:
  - atualização de `docs/modeling/portfolio-base/{ddd-strategic-model,ddd-tactical-model,ddd-operational-notes}.md` com subdomínio/BC, linguagem ubíqua, context map (Identity OHS/Conformist para auth; Catalog sem acoplamento de dados no MVP; fontes externas/planilha via ACL/importação somente leitura), VOs/agregado `Offer`/`Listing`, domain services de cálculo e divergência, ports/read models CQRS, eventos internos (structs, sem bus — DEC-017), superfícies API + Web (mobile não) e apresentação web;
  - registro de decisões/pendências (T06/T07): fórmula de margem ("sobre preço de venda" vs "sobre você recebe") [suposição a validar], tarifa percentual/fixa, frete, impostos, preço sugerido, arredondamento (dinheiro em centavos/percentuais em basis points, sem `f64`), critérios de divergência, importação assistida CSV/planilha, vínculo opcional ao Catalog e RBAC/owner.
- **Perfil de entrega e backlog aprovado**:
  - atualização de `docs/planning/portfolio-base/{delivery-profile.md,stories.md,dor.md,traceability.md,prioritization.md}` para o BC `ml-pricing` (API + Web; sem mobile);
  - novo `EP-107 [MVP]: Precificador/Auditor Mercado Livre` no `docs/planning/portfolio-base/backlog.md` (canônico) com stories MoSCoW e Given/When/Then, **Telas e fluxos (web)**, tasks inside-out (`domain:*` → `app:*` → `infra:*` → `interface:controller` → `interface:entity/usecase/repository/page/form-web` → `test:unit` → `test:coverage` → `test:e2e` → `quality:ci-verify` → `quality:memory-leak`), cada uma com Agent + Prompt da stack Rust/Leptos, rastreabilidade RF/RN→story→task e DoR/T11;
  - gate de aprovação T10/T11 com o dono e atualização do `plano-complemento-portfolio-hub.md`; a implementação do MVP fica para change própria (`ep-107-ml-pricer`) após o backlog aprovado.
- **Sem código nesta change**: nenhum endpoint, migration, UI, crate ou dependência é criado/alterado; os gates de código (fmt/clippy/test/coverage/E2E/memory-check) pertencem à change de implementação futura.

## Capabilities

### New Capabilities
Nenhuma — esta change é de **discovery e backlog** (documentação/planejamento), sem mudança de comportamento do sistema; o `.openspec.yaml` declara `skip_specs: true`. O comportamento-alvo do MVP será especificado na change de implementação `ep-107-ml-pricer` depois do backlog aprovado.

### Modified Capabilities
Nenhuma — nenhum contrato de Identity, Catalog, Showcase, Bulk, Flags, PDF, Gateway, Observabilidade ou Mobile é alterado.

## Impact

- **Docs novos**: `docs/discovery/ml-pricer/{requirements.md,ddd-analysis.md,delivery-inventory.md,domain-model.md}` (e `screens.md` se a elicitação produzir telas/fluxos).
- **Docs atualizados**: `docs/modeling/portfolio-base/{ddd-strategic-model,ddd-tactical-model,ddd-operational-notes}.md` (BC `ml-pricing`, DEC-021+, PEND-009+), `docs/planning/portfolio-base/{delivery-profile,stories,dor,traceability,prioritization,backlog}.md` (EP-107), `docs/planning/plano-complemento-portfolio-hub.md` (status do item 2).
- **Código/API/banco/dependências**: nenhum; nenhum crate, migration, endpoint, tela ou env é alterado nesta change.
- **Skills e agents consultados**: `req-discovery`, `requirements-elicitation`, `stakeholder-analysis`, `nfr-specialist`, `legacy-code-analyzer`/`domain-model-extractor` (para a planilha/fonte), `req-ddd-modeling`, `architecture-assessment`, `req-agile-planning`, `user-story-generator`, `prioritization-agent`, `traceability-matrix-builder`, `validation-quality-gate`; agents `analysis-specialist`, `domain-architect`, `delivery-planner`. As skills de implementação Rust/Leptos serão referenciadas nas tasks do EP-107 produzidas pelo backlog.
- **Fora de escopo**: implementação/código do precificador (change futura `ep-107-ml-pricer`), integração real com a API do Mercado Livre ou fornecedores, escrita/ajuste automático de anúncios/campanhas, integração com o ERP Protheus, mobile, multi-tenant, faturamento/emissão fiscal real (NCM/EAN/CSOSN não são inventados) e alterações em Identity/Catalog/Showcase/trilha Protheus (change `ep-106-protheus-showcase-track`).
