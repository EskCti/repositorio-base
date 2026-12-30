# Análise DDD / Clean Architecture — Precificador/Auditor Mercado Livre

**Baseado em**: `docs/discovery/ml-pricer/requirements.md` (RF-015..RF-023, RN-010..RN-019, RNF-016..RNF-025)
**Data da análise**: 2026-12-30
**Método**: análise greenfield sobre operação/planilha do dono (hipóteses `[suposição]` validadas no gate T10/T11)
**BC alvo**: **BC-04 `ml-pricing`** (Core do produto precificador) — módulo `crates/api/src/modules/ml_pricing`; rota `/api/pricing`; web `features/ml-pricing`

---

## 1. Context Map

```
┌──────────────────────────────────────────────────────────────────────────────┐
│        CONTEXT MAP — Portfolio Hub + precificador ML (complemento MVP)       │
└──────────────────────────────────────────────────────────────────────────────┘

  ┌──────────────────────────────┐          ┌──────────────────────────────┐
  │  [Externo] Planilha/CSV      │          │  BC-03 Identity (Generic)    │
  │  do dono (somente leitura)   │          │  User · Role · JWT · RBAC    │
  └──────────────┬───────────────┘          └───────────────┬──────────────┘
                 │ [ACL de importação]                      │ [OHS] JWT/claims
                 │ (upload multipart, parser,                │ (Conformist: Bearer
                 │  validação acumulada)                     │  AuthUser admin/member)
                 ▼                                           ▼
  ┌──────────────────────────────────────────────────────────────────────────┐
  │                         BC-04 ml-pricing (Core)                          │
  │   Offer · SupplierCost · MarketplaceFee · ShippingCost · SalePrice       │
  │   TargetMargin · TaxData · MarginCalculator · DivergencePolicy           │
  │   OfferRepository · OfferReadRepository · OfferImportPort                │
  └───────────────┬──────────────────────────────────────┬───────────────────┘
                  │ Separate Ways (MVP)                  │ porta futura (fora do MVP)
                  ▼                                      ▼
  ┌──────────────────────────────┐          ┌──────────────────────────────┐
  │ BC-01 Catalog (Core)         │          │ [Externo] Mercado Livre      │
  │ (sem vínculo/join no MVP;    │          │ (somente leitura futura;     │
  │  ProjectLookupPort se surgir)│          │  sem escrita/campanhas)      │
  └──────────────────────────────┘          └──────────────────────────────┘

  [Externo] Protheus mock .......... Separate Ways (sem integração no MVP)

  Enablers transversais (NÃO são BCs):
  ┌──────────────────────────────────────────────────────────────────────────┐
  │ OpenAPI/utoipa (tag ml-pricing) · Observability (/metrics, spans)        │
  │ Auth guard (wrapper AuthUser) · shared-kernel (DomainResult/DomainErrors)│
  └──────────────────────────────────────────────────────────────────────────┘
```

### Relações tipadas
| Upstream | Relação | Downstream | Contrato/Observação |
|---|---|---|---|
| Identity (BC-03) | **OHS + Conformist** | ml-pricing (BC-04) | JWT com claims `sub`/`role`/`exp`; `AuthUser` extrai `sub`/`role`; sem tradução (DEC-010/DEC-027) |
| Planilha/CSV do dono | **ACL** | ml-pricing (BC-04) | Tradução explícita CSV → `Offer`/`TaxData`; validação acumulada; somente leitura (RN-017) |
| ml-pricing (BC-04) | **Separate Ways** | Catalog (BC-01) | Sem vínculo/join no MVP; futura referência por ID via `ProjectLookupPort`/`ProjectRef` se confirmado (PEND-016/DEC-022) |
| Mercado Livre | **ACL futura (somente leitura)** | ml-pricing | Fora do MVP; porta `MarketplaceCatalogPort` apenas desenhada, sem escrita (RN-019) |
| Identity | **OHS** | Catalog/Showcase/ml-pricing | Mesmo guard de borda para todos os BCs |

---

## 2. Bounded Contexts

### BC-04: `ml-pricing` (Core — produto precificador)

**Descrição**: gestão de ofertas/anúncios de marketplace, cálculo de margem e preço sugerido, auditoria de divergências e importação assistida de planilha/CSV.
**Relação**: downstream de Identity (OHS/Conformist); ACL da planilha/CSV; Separate Ways de Catalog e Protheus no MVP.
**Subdomínio**: SD-07 (Core do precificador) — regras de margem/tarifa/frete/divergência são o diferencial, não commodity.

#### Entities
| Entity | Atributos principais | Aggregate Root? |
|---|---|---|
| `Offer` | id, code (SKU), title, supplier_cost, fee (percent+fixed), shipping_cost, current_price, target_margin, tax_data (ncm?, ean?, csosn?), status, created_at (e updated_at) | **Sim** |

#### Value Objects
| VO | Tipo | Validação |
|---|---|---|
| `OfferId` | UUID | wrapper de identidade |
| `OfferCode` | string | trim + maiúsculas `[suposição]`; 1..=64; único |
| `ProductTitle` | string | trim; 2..=200 `[suposição]` |
| `Money` | `i64` (centavos BRL) | operações inteiras; sem `f64` |
| `BasisPoints` | `u32` | 0..=10.000 (0..=100%) |
| `SupplierCost` | `Money` | `>= 0`; zero sinaliza custo ausente (RN-016) |
| `MarketplaceFee` | `percent: BasisPoints` + `fixed: Money` | ambos `>= 0`; percent ≤ 10.000 |
| `ShippingCost` | `Money` | `>= 0` (fixo por item `[suposição]`) |
| `SalePrice` | `Money` | `> 0` (preço atual) |
| `TargetMargin` | `BasisPoints` | 0..=10.000 `[suposição]` |
| `TaxData` | `ncm?: Ncm`, `ean?: Ean`, `csosn?: Csosn` | `Ncm` 8 dígitos; `Ean` GTIN 8/12/13/14; `Csosn` 3 dígitos `[suposição]`; **sem default** (RN-015) |
| `OfferStatus` | enum `Active \| Inactive` | valor do enum `[suposição]` |
| `DivergenceKind` | enum `Loss \| MarginBelowTarget \| MissingCost \| MissingTaxData \| InvalidTaxData` | enum fechado `[suposição]` |
| `DivergenceSeverity` | enum `Low \| Medium \| High \| Critical` | enum fechado `[suposição]` |

#### Domain Services
| Service | Regra |
|---|---|
| `MarginCalculator` (`PricingPolicy`) | `você recebe = preço − tarifa − frete`; `lucro = você recebe − custo`; `margem = lucro/preço`; `preço sugerido = (custo + frete + tarifa fixa)/(1 − tarifa% − margem alvo)`; arredondamento half-up inteiro; denominador ≤ 0 → `DomainErrors` (RN-011/RN-012/RN-013) |
| `DivergencePolicy` | Classifica divergências/severidades a partir de `Offer` + cálculo: `Loss` (Critical), `MarginBelowTarget` (High/Medium por gap), `MissingCost` (Medium), `MissingTaxData` (Low), `InvalidTaxData` (Low, diagnóstico) (RN-016) |

#### Repository Ports
| Repository | Operações |
|---|---|
| `OfferRepository` (escrita) | `save`, `find_by_id`, `find_by_code`, `delete`, `list_codes` (ou equivalente) |
| `OfferReadRepository` (CQRS leitura) | `list(filter, page) -> Page<OfferSummary>` (margem calculada), `find_detail(id)`, `list_divergences(filter, page) -> Page<DivergenceView>` |
| `OfferImportPort` / `OfferImportSource` | `parse_csv(bytes) -> Vec<ImportRow>` (erros por linha/campo acumulados); sem dependência de HTTP/CSV no domínio |
| `MarketplaceCatalogPort` (futuro, fora do MVP) | leitura de anúncios externos — **sem** implementação nem escrita no MVP |

#### Use Cases
| Use Case | Tipo | Descrição |
|---|---|---|
| `CreateOfferUseCase` | comando | valida VOs/`Offer`, garante `code` único, salva |
| `UpdateOfferUseCase` | comando | edita custo/tarifa/frete/preço/margem/título/fiscais/status |
| `DeleteOfferUseCase` | comando | exclui oferta |
| `SimulatePricingUseCase` | comando (sem persistência) | calcula `você recebe`, lucro, margem, preço sugerido e divergências |
| `ImportOffersUseCase` | comando | parse CSV → valida linhas (acumulado) → upsert por `code` → relatório |
| `GetOfferQuery` | query | detalhe com cálculo e divergências |
| `ListOffersQuery` | query | listagem/filtro/paginação com visão de margens |
| `ListDivergencesQuery` | query | relatório de divergências com filtro/severidade/paginação |

#### DTOs
| DTO | Direção | Campos |
|---|---|---|
| `OfferInDTO` | entrada | code, title, supplierCostCents, feePercentBps, feeFixedCents, shippingCostCents, currentPriceCents, targetMarginBps, taxData{ncm?,ean?,csosn?}, status? |
| `OfferOutDTO` | saída | id, code, title, custos/tarifa/frete/preço/margem alvo, pricing{youReceiveCents, profitCents, marginBps, suggestedPriceCents}, divergences[], taxData, status, createdAt |
| `OfferSummaryDTO` | saída | id, code, title, currentPriceCents, marginBps, targetMarginBps, suggestedPriceCents, divergenceCount/severity, status |
| `PricingSimulationInDTO`/`OutDTO` | entrada/saída | mesmo cálculo sem persistir; `OutDTO` inclui `errors`? não — erro é `{errors:[...]}` |
| `OfferImportReportDTO` | saída | totalRows, acceptedRows, rejectedRows, errors[{line, field, message}] |
| `DivergenceOutDTO`/`DivergenceReportDTO` | saída | offerId, code, title, kind, severity, message, currentPriceCents, suggestedPriceCents, currentMarginBps, targetMarginBps + page |
| `Page<T>`/`PageQuery` | DTO | paginação/filtros |

#### Controllers/Endpoints
| Verbo | Rota | Use Case | Auth |
|---|---|---|---|
| GET | `/api/pricing/offers` | `ListOffersQuery` | Bearer (`AuthUser`) |
| POST | `/api/pricing/offers` | `CreateOfferUseCase` | Bearer |
| GET | `/api/pricing/offers/{id}` | `GetOfferQuery` | Bearer |
| PUT | `/api/pricing/offers/{id}` | `UpdateOfferUseCase` | Bearer |
| DELETE | `/api/pricing/offers/{id}` | `DeleteOfferUseCase` | Bearer |
| POST | `/api/pricing/simulate` | `SimulatePricingUseCase` | Bearer |
| POST | `/api/pricing/import` | `ImportOffersUseCase` | Bearer (`multipart`, CSV) |
| GET | `/api/pricing/divergences` | `ListDivergencesQuery` | Bearer |

> Status HTTP: `201` create; `200` leitura/edição/simulação/import; `204` delete; `400` validação/CSV inválido com `{errors:[...]}`; `401` sem token; `404` oferta inexistente; `409` `code` duplicado `[suposição]`; `413` arquivo acima de `PRICING_IMPORT_MAX_BYTES`.

---

## 3. Mapeamento de camadas (Clean Architecture)

| Camada | Artefatos identificados | Skill Rust |
|---|---|---|
| Domain | VOs (`OfferId`, `OfferCode`, `ProductTitle`, `Money`, `BasisPoints`, `SupplierCost`, `MarketplaceFee`, `ShippingCost`, `SalePrice`, `TargetMargin`, `TaxData`, `DivergenceKind`, `DivergenceSeverity`), `Offer`, `MarginCalculator`, `DivergencePolicy`, eventos internos, portas | `core-value-object-rs`, `core-entity-rs`, `core-domain-service-rs`, `core-repository-rs` |
| Application | DTOs, `Create/Update/Delete/Simulate/ImportOffer(s)` use cases, `GetOfferQuery`/`ListOffersQuery`/`ListDivergencesQuery` | `core-dto-rs`, `core-use-case-rs`, `core-query-cqrs-rs` |
| Infrastructure | `OfferSqlxRepository`, `OfferReadSqlxRepository`, parser CSV (`OfferImportSource`), migration `0010_ml_pricing_offers.sql` | `backend-data-rs`, `config-sqlx-rs` |
| Interface | Handlers Axum/routes, `AuthUser`, OpenAPI/utoipa (tag `ml-pricing`) | `backend-controller-rs`, `api-docs-rs` |
| Web (Leptos) | `features/ml-pricing`: entity/usecase/repository HTTP/pages/forms | `frontend-entity-leptos`, `frontend-usecase-leptos`, `frontend-repository-leptos`, `frontend-page-leptos`, `frontend-form-leptos` |
| Mobile | **Não** no MVP | — |

---

## 4. Dependências entre contexts

| De | Para | Tipo | Dados compartilhados |
|---|---|---|---|
| ml-pricing | Identity | OHS/Conformist | `sub`/`role` do JWT (`AuthUser`) |
| ml-pricing | planilha/CSV (externo) | ACL | linhas CSV → `Offer`/`TaxData` |
| Catalog | — | Separate Ways (MVP) | nenhum (futuro `ProjectId` por ID) |
| Showcase | — | — | nenhum (a ideia 1+2 permanece na vitrine; sem dado compartilhado) |

> Sem join cross-BC; sem escrita em tabelas de outro BC; schema `ml_pricing_offers` pertence ao BC-04 (DEC-029).

---

## 5. Recomendações arquiteturais

1. **Inside-out** conforme `AGENTS.md`: VOs → `Offer` → domain services/portas → DTOs/use cases/queries → persistence/migration → controllers/docs → web.
2. **Aritmética inteira** (`i64` centavos / `u32` bps; `i128` intermediário) nos domain services; nunca `f64` (RN-010).
3. **Regras nos domain services**, não em handlers/UI; web apenas exibe/valida invariantes de apresentação (DEC-015).
4. **Erros acumulados** via `shared_kernel::DomainResult`/`DomainErrors` e `{errors:[...]}` (RN-008/RN-014).
5. **Importação via porta/ACL** (`OfferImportPort`) com parser CSV isolado na infraestrutura; validação/rejeição acumulada por linha e campo.
6. **Schema próprio** (`ml_pricing_offers`), sem FK/join cross-BC; `code` único; `TaxData` em colunas opcionais `NULL` (sem default).
7. **Segurança**: `AuthUser` em todas as rotas; sem rotas públicas (RN-018).
8. **Observabilidade**: span `pricing_calculate`/`pricing_import`, contadores `pricing_*`, OpenAPI tag `ml-pricing`.
9. **Fora do MVP**: sem `MarketplaceCatalogPort` implementado/escrita, sem impostos, sem export CSV/PDF, sem mobile, sem multi-tenant; registrar mudanças por T08/T09.
