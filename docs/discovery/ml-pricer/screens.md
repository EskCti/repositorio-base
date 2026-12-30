# Mapeamento de Telas — Precificador/Auditor Mercado Livre (Web)

**Fonte**: `docs/discovery/ml-pricer/{requirements.md,delivery-inventory.md}` (2026-12-30)
**Stack**: Leptos SSR + Tailwind CSS v4 no shell admin existente · consome a API Axum via HTTP (`frontend-repository-leptos`, DEC-015) · todas as rotas protegidas por `RequireAuth` (RN-018)
**BC**: BC-04 `ml-pricing` · feature web `features/ml-pricing` · item **"Precificador"** no menu

---

## `/pricing` — Painel/lista de margens

**Tipo**: listagem/painel com filtros
**Persona**: dono/operador autenticado
**Endpoints**: `GET /api/pricing/offers?code=&severity=&page=&pageSize=`

### Elementos
- Filtros: `code`/título (busca), severidade de divergência (`Low/Medium/High/Critical`), status (`Active/Inactive`), paginação.
- Tabela: código, título, preço atual, "você recebe", margem atual, margem alvo, preço sugerido, contagem/seviridade máxima de divergências, status.
- Botões: "Nova oferta" (`/pricing/offers/new`), "Importar" (`/pricing/import`), "Divergências" (`/pricing/divergences`), abrir detalhe.
- **Estado vazio**: "Nenhuma oferta cadastrada. Importe uma planilha CSV ou crie a primeira oferta." com CTAs para `/pricing/import` e `/pricing/offers/new`.
- **Erros**: lista completa de `{errors:[...]}` (RN-008); estado de carregando/erro com retry.

### Ações disponíveis
- Filtrar/paginar → atualiza query.
- Criar oferta → `/pricing/offers/new`.
- Importar → `/pricing/import`.
- Abrir detalhe → `/pricing/offers/{id}`.
- Ver divergências → `/pricing/divergences`.

---

## `/pricing/offers/new` — Nova oferta

**Tipo**: formulário
**Persona**: operador autenticado
**Endpoints**: `POST /api/pricing/offers`

### Campos
- `code` (SKU/código, obrigatório), `title` (obrigatório).
- `supplierCost` (R$), `feePercent` (%), `feeFixed` (R$), `shippingCost` (R$), `currentPrice` (R$), `targetMargin` (%) — obrigatórios.
- `taxData.ncm`, `taxData.ean`, `taxData.csosn` — opcionais; vazio permanece ausente (sem default).
- `status` (Active/Inactive, default Active).

### Ações e erros
- Salvar (`201`) → redireciona para `/pricing/offers/{id}`.
- Erros de validação acumulados exibidos por campo + lista completa no topo (RN-008/RN-014); `409` para `code` duplicado.
- Acessibilidade: labels, foco visível, mensagens associadas (RNF-024).

---

## `/pricing/offers/{id}` — Detalhe/edição e cálculo

**Tipo**: detalhe + formulário de edição
**Persona**: operador autenticado
**Endpoints**: `GET/PUT/DELETE /api/pricing/offers/{id}` · `POST /api/pricing/simulate` (opcional para pré-visualizar sem salvar)

### Elementos
- Bloco de cálculo: "você recebe", lucro, margem atual, margem alvo, preço sugerido (centavos/bps formatados em R$/%).
- Bloco de divergências: kind, severity, mensagem (cores/ícones acessíveis, não só cor).
- Formulário de edição dos mesmos campos de `/pricing/offers/new`.
- Ações: Salvar (`PUT`), Simular (`POST /simulate`), Excluir (`DELETE` com confirmação) → volta a `/pricing`.
- **Erros**: `404` oferta inexistente → estado "Oferta não encontrada"; `400` lista completa; `409` duplicidade de código.

---

## `/pricing/import` — Importação assistida

**Tipo**: upload/colagem + relatório
**Persona**: operador autenticado
**Endpoints**: `POST /api/pricing/import` (`multipart/form-data`, campo `file`, `text/csv`)

### Elementos
- Input de arquivo CSV (ou textarea de colagem assistida `[suposição]`), dica do cabeçalho esperado (`code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn`).
- Botão "Importar" → `200` com `OfferImportReportDTO` (`totalRows`, `acceptedRows`, `rejectedRows`, `errors[{line, field, message}]`).
- Relatório de erros em tabela paginada/lista; destaque de linhas rejeitadas; link para `/pricing` após importação.
- **Erros**: `400` cabeçalho/arquivo inválido; `413` arquivo acima do limite (`PRICING_IMPORT_MAX_BYTES`); `401` sem sessão.
- **Estado vazio**: nenhum arquivo selecionado → botão desabilitado.

---

## `/pricing/divergences` — Relatório de divergências

**Tipo**: listagem/relatório
**Persona**: operador autenticado
**Endpoints**: `GET /api/pricing/divergences?severity=&kind=&page=&pageSize=`

### Elementos
- Filtros: severidade (`Critical/High/Medium/Low`), tipo (`Loss/MarginBelowTarget/MissingCost/MissingTaxData/InvalidTaxData`), paginação.
- Tabela: oferta (código/título), tipo, severidade, mensagem, preço atual, preço sugerido, margem atual, margem alvo; link para `/pricing/offers/{id}`.
- **Estado vazio**: "Nenhuma divergência encontrada com os filtros atuais."
- **Erros**: lista completa `{errors:[...]}`; estado de erro/retry.

---

## Navegação e shell

- Item **"Precificador"** no menu do shell admin (visível com sessão ativa; guard `RequireAuth`).
- Sub-navegação/atalhos: Painel (`/pricing`), Nova oferta (`/pricing/offers/new`), Importar (`/pricing/import`), Divergências (`/pricing/divergences`).
- **Entidades UI** (`frontend-entity-leptos`): `OfferSummary`, `OfferDetail`, `OfferForm`, `PricingCalculation`, `DivergenceItem`, `ImportReport`.
- **Use cases UI** (`frontend-usecase-leptos`): `ListOffersUseCase`, `GetOfferUseCase`, `SaveOfferUseCase`, `DeleteOfferUseCase`, `SimulatePricingUseCase`, `ImportOffersUseCase`, `ListDivergencesUseCase`.
- **Repositories HTTP** (`frontend-repository-leptos`): `IOfferApi`/`OfferApi`, `IDivergenceApi`/`DivergenceApi`, `IImportApi`/`ImportApi` — preservam `{errors:[...]}` (RN-008).
- **Formulários** (`frontend-form-leptos`): validação de apresentação apenas; regra real no backend (DEC-015).
- **Mobile**: não há telas no MVP.

> Rotas e nomes de DTO são `[suposição]` até o gate T10/T11; a implementação (`ep-107-ml-pricer`) pode ajustar nomes sem mudar comportamento, registrando em T08/T09 se afetar contrato.
