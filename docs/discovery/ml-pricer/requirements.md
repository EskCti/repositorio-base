# Requisitos — Precificador/Auditor Mercado Livre (MVP nº 1)

**Fonte**: operação real do dono (vendedor de marketplace com drop), hoje em planilha de margens + `docs/planning/plano-complemento-portfolio-hub.md` + `openspec/changes/ml-pricer-mvp/design.md`
**Data da análise**: 2026-12-30
**Método**: elicitação assistida (T01/T02 em `elicitation.md`) + análise da planilha/amostra anonimizada sintética (`spreadsheet-analysis.md`); hipóteses marcadas `[suposição]` validadas no gate T10/T11 (`validation.md`)
**Escopo**: MVP nº 1 do complemento — BC-04 `ml-pricing` (API + Web; mobile = Não)
**Rastreabilidade**: RF-015..RF-023 / RN-010..RN-019 / RNF-016..RNF-025 → `stories.md` (US-050..US-055) → `traceability.md` → `backlog.md` §EP-107

---

## 1. Visão geral

O precificador/auditor Mercado Livre é o **MVP nº 1** do complemento do Portfolio Hub. Seu critério de pronto objetivo é: **substituir a planilha de margens atual pela tela do Hub** na operação do próprio dono (vendedor de marketplace com drop).

O produto calcula, para cada anúncio/oferta, o que o vendedor realmente recebe (`você recebe`), o lucro e a margem atual, sugere um preço para atingir a margem alvo e aponta **divergências** de anúncio (margem abaixo do alvo, prejuízo, custo ausente, dado fiscal ausente/inválido). A entrada de dados no MVP é manual ou por **importação assistida** de planilha/CSV (somente leitura). **Não há escrita/ajuste automático no Mercado Livre, campanhas nem publicação.**

- **Usuário**: dono/operador autenticado no Hub (`admin` ou `member`).
- **Valor**: fim do retrabalho/erro de fórmula da planilha; visão única de margens e divergências; dados fiscais (`NCM`/`EAN`/`CSOSN`) sempre copiados da fonte, **nunca inventados**.
- **Fora do MVP**: escrita/ajuste automático no Mercado Livre, campanhas, API real do ML, multi-tenant, mobile, vínculo ao Catalog, impostos, faturamento/emissão fiscal, exportação CSV/PDF, múltiplos custos por faixa/quantidade.

---

## 2. Stack tecnológica

| Camada | Tecnologia |
|---|---|
| Backend | Rust · Axum 0.8 · sqlx 0.8 + Postgres · utoipa · `shared-kernel` |
| Web admin | Leptos SSR + Tailwind CSS v4 (shell admin existente) |
| Mobile | **Não** no MVP (Dioxus fora do escopo) |
| Segurança | Identity existente — Bearer JWT (`AuthUser`), RBAC `admin`/`member` |
| Observabilidade | `telemetry` existente (`/metrics`, tracing/OTel, `X-Trace-Id`) |
| Persistência | Postgres — schema próprio do BC `ml_pricing` (`ml_pricing_offers`) |
| Externo | Planilha/CSV enviada pelo dono (sem API do Mercado Livre no MVP; porta futura de leitura, sem escrita) |

---

## 3. Módulos identificados (BC-04 `ml-pricing`)

### 3.1 Ofertas/Anúncios
Cadastro e manutenção das ofertas monitoradas: código/SKU, título, custo do fornecedor, tarifa do marketplace (percentual e fixa), frete, preço atual, margem alvo, dados fiscais opcionais (`NCM`/`EAN`/`CSOSN`) e status.

#### Requisitos Funcionais
- **RF-015**: Cadastrar, editar, listar, detalhar e excluir **Oferta/Anúncio**.
  - Campos: `code` (SKU/código), `title`, `supplierCost` (custo do fornecedor), `feePercent` (tarifa %), `feeFixed` (tarifa fixa), `shippingCost` (frete), `currentPrice` (preço atual), `targetMargin` (margem alvo), `taxData` (`ncm`, `ean`, `csosn` opcionais), `status`.
  - Validações: VOs obrigatórios (`OfferCode`, `ProductTitle`, `Money`/centavos, `BasisPoints`, `SupplierCost` ≥ 0, `MarketplaceFee` ≥ 0, `ShippingCost` ≥ 0, `SalePrice` > 0, `TargetMargin` 0..=10.000 bps, `TaxData` opcional com formato válido quando presente), **lista completa de erros** (RN-014).
  - Ações: criar (`201`), editar (`200`), listar/detalhar (`200`), excluir (`204`/`200`); `code` único (upsert/duplicata → `409` ou erro de validação `[suposição]`).
  - Tela/Endpoint: `/pricing`, `/pricing/offers/new`, `/pricing/offers/{id}`; `/api/pricing/offers*`.

#### Regras de Negócio
- **RN-010**, **RN-014**, **RN-015** (ver §4).

### 3.2 Precificação/Cálculo
Cálculo de "você recebe", lucro, margem atual e preço sugerido, por oferta e em simulação.

#### Requisitos Funcionais
- **RF-016**: Calcular **"você recebe"** (`preço − tarifa − frete`), **lucro** (`você recebe − custo`) e **margem atual** (`lucro / preço`) para cada oferta e em simulação sem persistência.
  - Critério de aceite: cenários numéricos A, B, C, E, F de `elicitation.md` reproduzidos em testes.
- **RF-017**: Calcular **preço sugerido** a partir de custo, tarifa (percentual e fixa), frete e margem alvo, com erro de domínio quando o denominador for ≤ 0 (nunca `NaN`/infinito).
  - Critério de aceite: cenários A/B/C/E/F e erro do cenário D.
  - Endpoint de simulação: `POST /api/pricing/simulate` (sem persistir) `[suposição]`.

#### Regras de Negócio
- **RN-011**, **RN-012**, **RN-013** (ver §4).

### 3.3 Divergências/Auditoria
Relatório de divergências de anúncio com severidade e filtros.

#### Requisitos Funcionais
- **RF-019**: Listar **divergências** por oferta (margem abaixo do alvo, prejuízo, custo ausente, dado fiscal ausente/inválido), com severidade, filtros (`severity`, `kind`), paginação e ordenação estável.
  - Endpoint: `GET /api/pricing/divergences`; tela `/pricing/divergences`.
  - Critério de aceite: cenários E (Loss Critical), F (MarginBelowTarget Medium), G (MissingCost Medium + MissingTaxData Low) e H (fiscal inválido → erro de entrada, não oferta).

#### Regras de Negócio
- **RN-016** (ver §4).

### 3.4 Importação assistida
Entrada em lote via CSV/planilha, somente leitura, com validação acumulada e relatório de linhas rejeitadas.

#### Requisitos Funcionais
- **RF-020**: Importar ofertas a partir de CSV (upload multipart `POST /api/pricing/import`, `text/csv`) com validação por linha/coluna, `upsert` por `code` `[suposição]` e relatório `{totalRows, acceptedRows, rejectedRows, errors[{line, field, message}]}`.
  - Critérios de aceite: CSV válido persiste ofertas; linha inválida não persiste parcialmente e aparece no relatório com linha/campo/motivo; todas as violações de uma linha são acumuladas (RN-014); arquivo acima do limite → `413`.
  - Contrato mínimo em `spreadsheet-analysis.md` §3.
  - Tela: `/pricing/import` (upload/colagem assistida + relatório de erros).

#### Regras de Negócio
- **RN-017** (ver §4).

### 3.5 Dados fiscais
`NCM`/`EAN`/`CSOSN` copiados da fonte, opcionais, validados por formato e **sem valor padrão**.

#### Requisitos Funcionais
- **RF-021**: Armazenar e validar dados fiscais quando fornecidos; nunca preencher/defaultar; ausência gera divergência `MissingTaxData`; formato inválido é rejeitado na entrada/importação (`InvalidTaxData` reservado ao relatório de diagnóstico).
  - Critérios de aceite: SKU-002/SKU-004 (ausentes) aceitos com divergência; SKU-003 (`NCM=123`, `EAN=123`, `CSOSN=12`) rejeitado com lista completa de erros; nenhum valor fiscal é derivado/inventado.

#### Regras de Negócio
- **RN-015** (ver §4).

### 3.6 Web admin do precificador
Painel de margens, detalhe/edição/novo, importação assistida e relatório de divergências dentro do shell admin.

#### Requisitos Funcionais
- **RF-022**: Telas web autenticadas:
  - `/pricing` — painel/lista de ofertas com filtros, paginação, margem calculada e estado vazio;
  - `/pricing/offers/new` — criar oferta (formulário);
  - `/pricing/offers/{id}` — detalhe/edição com cálculo ("você recebe", lucro, margem, preço sugerido) e divergências;
  - `/pricing/import` — importação assistida (upload/colagem) + relatório de erros;
  - `/pricing/divergences` — relatório de divergências com severidade/filtros;
  - item **"Precificador"** no menu do shell; guard de sessão (`RequireAuth`); erros `{errors:[...]}` exibidos por completo (RN-008).
  - Critérios de aceite: fluxo ponta a ponta login → importar/ criar → painel → detalhe → divergências; estado vazio claro; acessibilidade WCAG 2.2 AA (RNF-024).

#### Regras de Negócio
- **RN-008** global + RN-018/RN-019 (ver §4).

### 3.7 API REST, contrato e observabilidade
Endpoints autenticados do BC, OpenAPI e métricas/telemetria.

#### Requisitos Funcionais
- **RF-023**: Expor endpoints do BC com Bearer JWT (`AuthUser`), contrato `{errors:[...]}`, OpenAPI em `/docs` (tag `ml-pricing`) e telemetria (span/métricas).
  - Endpoints `[suposição]`: `GET/POST /api/pricing/offers`, `GET/PUT/DELETE /api/pricing/offers/{id}`, `POST /api/pricing/simulate`, `POST /api/pricing/import`, `GET /api/pricing/divergences`.
  - Critérios de aceite: sem Bearer → `401`; token inválido → `401`; `{errors:[...]}` em `400`/`404`/`409`/`413`; `/docs` lista rotas e schemas; `/metrics` reflete contadores `pricing_*`; span `pricing_calculate`/`pricing_import`.

#### Regras de Negócio
- **RN-018**, **RN-019** (ver §4).

---

## 4. Registro de Regras de Negócio (T05 — desacoplado)

| ID | Nome | Descrição (condição/limite) | Origem | Aplicação | Exceções | Requisitos relacionados | Validador | Vigência |
|---|---|---|---|---|---|---|---|---|
| **RN-010** | Dinheiro e percentual determinísticos | Dinheiro em **centavos inteiros** (`i64`) em BRL; percentuais/tarifa/margem em **basis points** (`u32`, 10.000 = 100%); proibido `f64` em cálculo/financeiro | adotado do design/RN-008 | VOs `Money`/`BasisPoints` e domain services | — | RF-015..017, RF-019 | dono + arquitetura | Ativa |
| **RN-011** | "Você recebe" e margem | `você recebe = preço − tarifa − frete` (tarifa % sobre a venda + fixa); `lucro = você recebe − custo do fornecedor`; `margem = lucro / preço de venda` `[suposição]` (PEND-009) | planilha/design | `MarginCalculator`; oferta/simulação/listagem | margem negativa permitida (prejuízo) | RF-016, RF-018 | dono | Ativa (hipótese) |
| **RN-012** | Preço sugerido e inviabilidade | `P = (custo + frete + tarifa fixa) / (1 − tarifa % − margem alvo)` `[suposição]` (PEND-010/012); se `1 − tarifa% − margem alvo ≤ 0` → **erro de domínio** acumulado; nunca `NaN`/infinito | design/planilha | `MarginCalculator::suggested_price` | tarifa fixa ausente = 0 | RF-017 | dono | Ativa (hipótese) |
| **RN-013** | Arredondamento determinístico | Centavos e bps arredondados **half-up** (meio para cima; negativo meio para longe do zero) com aritmética inteira (`i128` intermediário) `[suposição]` (PEND-018); tolerância de 1 bp na conferência do alvo | design | `MarginCalculator` + testes de propriedade | cenário B (1 bp de diferença) | RF-016, RF-017 | dono + implementador | Ativa (hipótese) |
| **RN-014** | Validação acumulada | Toda validação de VOs/linhas retorna a **lista completa** de erros (`DomainErrors`, RN-008 global); nunca só o primeiro | RN-008 global | VOs, aggregate, importação, controllers | — | RF-015, RF-020, RF-021, RF-023 | arquitetura | Ativa |
| **RN-015** | Dados fiscais da fonte | `NCM`/`EAN`/`CSOSN` são copiados da fonte quando existirem; **nunca** há valor padrão/derivado; ausência = divergência `MissingTaxData`; formato inválido = erro de entrada/importação `[suposição]` (PEND-014) | plano/design + mock-protheus (EP-106) | `TaxData`, `Ncm`/`Ean`/`Csosn`, importação, `DivergencePolicy` | campo vazio é ausente, não inválido | RF-021, RF-020 | dono | Ativa |
| **RN-016** | Critérios e severidade de divergência | `Loss` (lucro < 0) = Critical; `MarginBelowTarget` (margem < alvo, sem prejuízo) = High se gap ≥ 500 bps e Medium se gap < 500 bps; `MissingCost` (custo = 0) = Medium; `MissingTaxData` = Low; `InvalidTaxData` (diagnóstico) = Low `[suposição]` (PEND-013) | design | `DivergencePolicy` + relatório | oferta sem custo e sem preço? preço > 0 é obrigatório | RF-019 | dono | Ativa (hipótese) |
| **RN-017** | Importação assistida somente leitura | Cada linha é validada (erros acumulados); linha inválida não persiste; linha válida faz `upsert` por `code` `[suposição]` (PEND-012); relatório com `line`/`field`/`message`; sem escrita no Mercado Livre | design | `ImportOffersUseCase` + parser CSV | cabeçalho ausente/arquivo vazio → 400 | RF-020 | dono | Ativa |
| **RN-018** | Acesso autenticado compartilhado | Somente usuários autenticados (`admin`/`member`) operam o precificador; sem owner/multi-tenant no MVP `[suposição]` (PEND-015); rotas públicas: nenhuma | DEC-018 + design | `AuthUser` + handlers/use cases | — | RF-022, RF-023 | dono/segurança | Ativa |
| **RN-019** | Limite do MVP (somente leitura ML) | Nenhuma escrita/ajuste automático de anúncio, campanha, publicação ou integração real de escrita com o Mercado Livre no MVP; eventual API futura é porta de **leitura** | plano/design | Escopo do BC / portas | — | RF-015..RF-023 | dono | Ativa |

### Fichas T03 (requisitos críticos)

#### RF-016/017 — Cálculo de margem e preço sugerido
- **Origem**: planilha de margens do dono / design.
- **Necessidade**: decidir preço e auditar margens sem erro manual.
- **Descrição**: para os dados de uma oferta (ou simulação), calcular `você recebe`, lucro, margem atual e preço sugerido com aritmética inteira determinística; retornar erro acumulado quando inviável.
- **Regras relacionadas**: RN-010, RN-011, RN-012, RN-013, RN-014.
- **Critérios de aceite**: cenários A–H de `elicitation.md`; denominador ≤ 0 → erro com mensagem clara; não usar `f64`.
- **Dependências**: `Offer`/VOs (RF-015).
- **Prioridade**: Must.
- **Validador**: dono do portfólio.

#### RF-020 — Importação assistida
- **Origem**: plano/design (UX da planilha atual).
- **Necessidade**: trazer a base atual de ofertas sem digitação manual.
- **Descrição**: upload CSV multipart com validação linha/coluna acumulada, `upsert` por `code` e relatório de rejeitadas.
- **Regras relacionadas**: RN-014, RN-015, RN-017.
- **Critérios de aceite**: CSV de exemplo (`spreadsheet-analysis.md`) → SKU-001/002/004 aceitos (SKU-002/004 com divergência fiscal), SKU-003 rejeitado com 3 erros (NCM/EAN/CSOSN); relatório por linha/campo; `413` acima do limite; `400` cabeçalho inválido.
- **Dependências**: `Offer`/VOs (RF-015).
- **Prioridade**: Must.
- **Validador**: dono do portfólio.

#### RF-021 — Dados fiscais da fonte
- **Origem**: plano ("valor fiscal nunca inventado").
- **Necessidade**: confiar que o dado fiscal exibido é o da fonte.
- **Descrição**: copiar `NCM`/`EAN`/`CSOSN` quando existirem; validar formato; nunca defaultar; sinalizar ausência.
- **Regras relacionadas**: RN-015, RN-014.
- **Critérios de aceite**: campo vazio permanece `None`/`NULL`; formato inválido rejeita com lista completa; ausência gera `MissingTaxData`; nenhum valor é preenchido automaticamente.
- **Dependências**: `TaxData`.
- **Prioridade**: Must.
- **Validador**: dono do portfólio.

---

## 5. Requisitos Não-Funcionais (mensuráveis)

| ID | Categoria | Descrição | Métrica/Alvo | Forma de verificação |
|---|---|---|---|---|
| **RNF-016** | Performance | Listagem/painel de margens e simulação responsivos | p95 < 200 ms (local, 10k ofertas) | benchmark/criterion ou k6 |
| **RNF-017** | Qualidade | Cobertura de domínio+aplicação | ≥ 95% lines | `cargo llvm-cov` |
| **RNF-018** | Segurança | Rotas do precificador exigem JWT válido | 100% protegidas; sem token → 401; token inválido → 401 | E2E de autorização |
| **RNF-019** | Contrato | OpenAPI publicado e completo | 100% endpoints/schemas do BC em `/docs` (tag `ml-pricing`) | E2E `/docs` + inspeção do JSON |
| **RNF-020** | Limites de entrada | Importação protegida contra arquivo/linhas excessivas | `PRICING_IMPORT_MAX_BYTES` → `413`; `PRICING_IMPORT_MAX_ROWS` → `400` | E2E com arquivo/linhas acima do limite |
| **RNF-021** | Observabilidade | Spans e métricas de negócio | span `pricing_calculate`/`pricing_import`; contadores `pricing_*` em `/metrics` | inspeção `/metrics` + tracing |
| **RNF-022** | Manutenibilidade | `fmt` + `clippy -D warnings` limpos e fronteiras de camada | 0 warnings; 0 violações domain/application → infra | CI + revisão |
| **RNF-023** | Privacidade (LGPD) | Nenhuma planilha/dado real de fornecedor versionado | 0 arquivos com dados reais; fixtures sintéticas | revisão + `gitleaks` |
| **RNF-024** | Acessibilidade | Telas do precificador acessíveis | WCAG 2.2 AA sem violações críticas | auditoria automatizada/checklist no DoD de UI |
| **RNF-025** | Memória (Rust) | Sem vazamento óbvio no fechamento do épico | memory-check sem findings críticos | `scripts/check-memory-rs.sh` |

---

## 6. Integrações

| Sistema | Tipo | Descrição | MVP? |
|---|---|---|---|
| **Identity** (BC-03) | OHS/Conformist (in-process) | Bearer JWT (`AuthUser`) e papel `admin`/`member` (RN-018) | Sim |
| **Planilha/CSV do dono** | ACL de entrada (upload multipart) | Importação assistida somente leitura (RF-020/RN-017) | Sim |
| **Mercado Livre** | ACL futura de leitura | Sem API real nem escrita no MVP; porta `MarketplaceCatalogPort` apenas desenhada (RN-019) | Não |
| **Fornecedor** | Dados informados/importados | Custo do fornecedor na oferta/planilha; sem integração dedicada | Não |
| **Catalog** (BC-01) | Separate Ways | Sem vínculo/join no MVP; se confirmado depois, `ProjectLookupPort`/`ProjectRef` por ID (PEND-016) | Não |
| **Protheus** | — | Sem integração | Não |

---

## 7. Perfis de acesso

| Perfil | Permissões |
|---|---|
| `admin` | Ler, criar, editar, excluir ofertas; simular; importar; ver divergências |
| `member` | Ler, criar, editar, excluir ofertas; simular; importar; ver divergências |
| Anônimo | Nenhum acesso (todas as rotas exigem Bearer JWT → `401`) |

> Sem escopo por dono/multi-tenant no MVP (RN-018/DEC-027); divergência para T08/T09 se o dono exigir.

---

## 8. Fluxos principais

### 8.1 Importar a planilha e auditar margens
`/pricing/import` → upload CSV → validação acumulada por linha → relatório (`acceptedRows`/`rejectedRows`/`errors`) → `/pricing` (painel de margens) → `/pricing/divergences` (severidade/filtros) → `/pricing/offers/{id}` (detalhe/edição/preço sugerido)

### 8.2 Cadastrar/editar oferta e simular preço
`/pricing` → "Nova oferta" (`/pricing/offers/new`) → salvar (`POST /api/pricing/offers`) → detalhe (`/pricing/offers/{id}`) → editar custo/tarifa/frete/preço/margem → cálculo exibido ("você recebe", lucro, margem, preço sugerido, divergências) → salvar (`PUT`) ou simular (`POST /api/pricing/simulate`)

### 8.3 Tratar divergência
`/pricing/divergences` → filtrar por severidade/tipo → abrir oferta → ajustar custo/tarifa/frete/preço/margem alvo → salvar → divergência recalculada

---

## 9. Lacunas e observações

- **Planilha real**: estrutura/colunas/fórmulas reais ainda não validadas (PEND-012); a amostra é sintética.
- **Fórmulas**: margem sobre preço vs "você recebe" (PEND-009), tarifa/frete (PEND-010), impostos (PEND-011), arredondamento (PEND-018) são hipóteses `[suposição]`.
- **Divergências**: limiares/severidades (PEND-013) e formatos fiscais (PEND-014) a confirmar.
- **Acesso/importação**: compartilhado vs owner (PEND-015), upload vs colar/export (PEND-016), exemplos reais (PEND-017).
- **Fora do escopo explícito**: escrita/campanhas/publicação no ML, API real, multi-tenant, mobile, impostos, vínculo ao Catalog, exportação CSV/PDF, múltiplos custos por faixa.
- Nenhuma pendência de impacto Alto/Médio está sem responsável, prazo/marco e próxima ação (§10); mudanças após o gate entram por T08/T09.

---

## 10. Matriz de dúvidas e pendências (T07 — visão resumida)

> Fonte completa em `elicitation.md` (T07) e `docs/modeling/portfolio-base/ddd-operational-notes.md` §6.

| ID | Dúvida/pendência | Impacto | Responsável | Prazo/Marco | Status | Próxima ação |
|---|---|---|---|---|---|---|
| PEND-009 | Margem sobre preço vs "você recebe" | Alto | dono | Gate T10/T11 | Aberta | Confirmar com exemplos reais |
| PEND-010 | Tarifa percentual/fixa e frete | Alto | dono | Gate T10/T11 | Aberta | Confirmar por categoria |
| PEND-011 | Impostos no MVP | Médio | dono | Gate T10/T11 | Aberta | Confirmar; se entrar, T08/T09 |
| PEND-012 | Formato real da planilha / custos por faixa | Alto | dono | Gate T10/T11 | Aberta | Enviar amostra anonimizada |
| PEND-013 | Critérios/limiares de divergência | Médio | dono | Gate T10/T11 | Aberta | Confirmar RN-016 |
| PEND-014 | Dados fiscais obrigatórios/formatos | Médio | dono | Gate T10/T11 | Aberta | Confirmar formatos NCM/EAN/CSOSN |
| PEND-015 | Compartilhado vs owner/multi-tenant | Médio | dono | Gate T10/T11 | Aberta | Confirmar RN-018/DEC-027 |
| PEND-016 | Upload/colar, export, vínculo Catalog | Médio | dono | Gate T10/T11 | Aberta | Confirmar DEC-026 |
| PEND-017 | Exemplos reais de aceite | Médio | dono | Início de `ep-107-ml-pricer` | Aberta | Trocar cenários A–H por reais |
| PEND-018 | Arredondamento/limites | Baixo/Médio | dono + implementador | Início de `ep-107-ml-pricer` | Aberta | Confirmar RN-013 |

> **Critério de aceite geral do MVP**: as 6 stories (US-050..US-055) entregues com cenários A–H verdes, cobertura ≥95% domain+application, E2E do fluxo importar→painel→detalhe→divergências, `/docs` e métricas, e a planilha de margens do dono reproduzida na tela do Hub.
