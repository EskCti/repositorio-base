# Modelo de Domínio — Precificador/Auditor Mercado Livre

**Fonte**: `docs/discovery/ml-pricer/{requirements.md,ddd-analysis.md}` (2026-12-30)
**BC**: BC-04 `ml-pricing` · módulo `crates/api/src/modules/ml_pricing` · rota `/api/pricing`
**Tabela planejada**: `ml_pricing_offers` (migration `0010_ml_pricing_offers.sql`, a criar em `ep-107-ml-pricer`)

---

## 1. Entidades por Bounded Context

### BC-04 `ml-pricing`

#### `Offer` (Aggregate Root)

| Campo | Tipo | Obrigatório? | Candidato a VO | Observação |
|---|---|---|---|---|
| `id` | `Uuid` | Sim (gerado) | `OfferId` | identidade |
| `code` | `String` | Sim | `OfferCode` | SKU/código; trim + maiúsculas `[suposição]`; 1..=64; **único** |
| `title` | `String` | Sim | `ProductTitle` | trim; 2..=200 `[suposição]` |
| `supplier_cost` | `i64` (centavos) | Sim | `SupplierCost` | `>= 0`; `0` sinaliza custo ausente (RN-016) |
| `fee` | `{percent_bps: u32, fixed_cents: i64}` | Sim | `MarketplaceFee` | `percent_bps` 0..=10.000; `fixed_cents >= 0` |
| `shipping_cost` | `i64` (centavos) | Sim | `ShippingCost` | `>= 0`; frete fixo por item `[suposição]` |
| `current_price` | `i64` (centavos) | Sim | `SalePrice` | `> 0` (preço atual) |
| `target_margin` | `u32` (bps) | Sim | `TargetMargin` | 0..=10.000 `[suposição]` |
| `tax_data` | `{ncm?: String, ean?: String, csosn?: String}` | Não (cada campo opcional) | `TaxData` (`Ncm`/`Ean`/`Csosn`) | formatos validados; **sem default** (RN-015) |
| `status` | enum `Active \| Inactive` | Sim (default `Active`) | `OfferStatus` | valor do enum `[suposição]` |
| `created_at` | timestamp | Sim | — | auditoria básica |
| `updated_at` | timestamp | Sim | — | auditoria básica |

**Relações**: nenhuma referência a outro aggregate/BC no MVP (Catalog Separate Ways; sem `ProjectId`).
**Aggregate Root**: **Sim**.
**Regras de negócio internas**:
- Validação pelos VOs com **lista completa** de erros (`DomainErrors`, RN-008/RN-009/RN-014).
- `code` normalizado e único (unicidade no repositório + erro de conflito no use case).
- `tax_data` nunca recebe valor derivado/default; campos vazios = `None` (RN-015).
- `archive/delete`? Exclusão física via `DeleteOfferUseCase` `[suposição]`; `status` permite inativar sem excluir `[suposição]`.

**Comportamentos (métodos)**: `create(...)`, `reconstitute(...)`, `update_title`, `update_code`, `update_cost`, `update_fee`, `update_shipping`, `update_price`, `update_target_margin`, `update_tax_data`, `deactivate()`, `activate()`.

> Cálculos **não** ficam na entidade: ficam em `MarginCalculator`/`DivergencePolicy` (domain services puros).

---

## 2. Diagrama de Aggregates

```
┌──────────────────────────────────────────────────────────────────────┐
│ Aggregate `Offer` [root]                                             │
│  OfferId · OfferCode · ProductTitle                                   │
│  SupplierCost(Money) · MarketplaceFee(percent_bps + fixed_cents)      │
│  ShippingCost(Money) · SalePrice(Money) · TargetMargin(BasisPoints)   │
│  TaxData(ncm? · ean? · csosn?) · OfferStatus · created_at/updated_at  │
└──────────────────────────────────────────────────────────────────────┘
                     │ usa (puro, sem I/O)
                     ▼
┌───────────────────────────────┐   ┌───────────────────────────────────┐
│ `MarginCalculator`            │──▶│ `DivergencePolicy`                │
│ you_receive · profit · margin │   │ Loss · MarginBelowTarget ·        │
│ suggested_price · round_int   │   │ MissingCost · MissingTaxData ·    │
│ (RN-011/012/013)              │   │ InvalidTaxData (RN-016)           │
└───────────────────────────────┘   └───────────────────────────────────┘
                     │ portas (traits)
                     ▼
 OfferRepository · OfferReadRepository · OfferImportPort
```

### Domain Events (internos, structs — sem bus)
| Evento | Quando | Reação |
|---|---|---|
| `OfferUpdated { offer_id }` | oferta criada/atualizada/excluída | auditoria/observabilidade (sem consumidor no MVP) |
| `OfferDivergenceDetected { offer_id, kind, severity }` | cálculo/importação detecta divergência | observabilidade; sem broker (DEC-028/DEC-017) |

---

## 3. Domain Services — algoritmos (determinísticos, inteiros)

### 3.1 `MarginCalculator` / `PricingPolicy`

Premissas `[suposição]` (PEND-009/010/012/018): margem sobre o preço de venda; tarifa percentual sobre a venda + tarifa fixa; frete fixo por item; impostos fora do MVP; arredondamento **half-up** (meio para cima; negativo meio para longe do zero).

```
fee_percent_cents   = round_half_up(sale_price_cents * fee_percent_bps / 10000)   // i128 intermediário
you_receive_cents   = sale_price_cents - fee_percent_cents - fee_fixed_cents - shipping_cents
profit_cents        = you_receive_cents - supplier_cost_cents
margin_bps          = round_half_up(profit_cents * 10000 / sale_price_cents)

denominator_bps     = 10000 - fee_percent_bps - target_margin_bps
if denominator_bps <= 0 -> DomainErrors (preço sugerido inviável: tarifa % + margem >= 100%)
suggested_price_cents =
    round_half_up((supplier_cost_cents + shipping_cents + fee_fixed_cents) * 10000 / denominator_bps)
```

- `sale_price_cents > 0` é invariante de `SalePrice`; entradas de simulação também validam VOs.
- Tolerância de conferência do alvo: 1 bp (arredondamento) — coberto por teste de propriedade.

### 3.2 `DivergencePolicy`
| Condição | Kind | Severity `[suposição]` |
|---|---|---|
| `profit_cents < 0` | `Loss` | `Critical` |
| `margin_bps < target_margin_bps` e `profit >= 0` | `MarginBelowTarget` | `High` se `target_margin_bps - margin_bps >= 500`; senão `Medium` |
| `supplier_cost_cents == 0` | `MissingCost` | `Medium` |
| algum de `ncm`/`ean`/`csosn` ausente | `MissingTaxData` | `Low` |
| dado fiscal inválido (diagnóstico de importação) | `InvalidTaxData` | `Low` |

> Regras/limiares são `[suposição]` (PEND-013); mudanças posteriores via T08/T09.

---

## 4. Mapeamento Entity ↔ Tabela (planejado — não criar neste change)

| Entity | Tabela | Observações |
|---|---|---|
| `Offer` | `ml_pricing_offers` | schema próprio do BC-04 (DEC-029); `id uuid pk`; `code text not null unique`; `supplier_cost_cents bigint`; `fee_percent_bps int`; `fee_fixed_cents bigint`; `shipping_cost_cents bigint`; `current_price_cents bigint`; `target_margin_bps int`; `ncm text null`; `ean text null`; `csosn text null`; `status text`; `created_at/updated_at timestamptz` |

- Sem FK/join cross-BC (Catalog não referenciado no MVP).
- Decimais representados em inteiros (`*_cents`, `*_bps`); `NULL` nos fiscais = ausente (nunca default).

---

## 5. Exemplos numéricos de referência

| Cenário | Entrada | Saída |
|---|---|---|
| A | custo 10000c; tarifa 0 bps + fixa 0; frete 0; preço 12500c; alvo 2000 bps | recebe 12500; lucro 2500; margem 2000 bps; sugerido 12500 |
| B | custo 10000c; tarifa 1200 bps + fixa 0; frete 2000c; preço 20000c; alvo 2000 bps | recebe 15600; lucro 5600; margem 2800 bps; sugerido 17647 |
| C | custo 5000c; tarifa 0 + fixa 400c; frete 1000c; preço 7111c; alvo 1000 bps | recebe 5711; lucro 711; margem 1000 bps; sugerido 7111 |
| D | custo 10000c; tarifa 6000 bps; frete 0; alvo 4000 bps | erro de domínio (denominador 0) |
| E | custo 10000c; tarifa 1000 bps; fixa 0; frete 2000c; preço 13000c; alvo 2000 bps | recebe 9700; lucro −300; margem −231 bps; sugerido 17143; `Loss`/Critical |
| F | custo 10000c; tarifa 1000 bps; fixa 0; frete 0; preço 14000c; alvo 2000 bps | recebe 12600; lucro 2600; margem 1857 bps; sugerido 14286; `MarginBelowTarget`/Medium |
| G | custo 0; sem NCM/EAN/CSOSN; preço 10000c; alvo 2000 bps | `MissingCost`/Medium + `MissingTaxData`/Low |
| H | `NCM=123`, `EAN=123`, `CSOSN=12` | 3 erros acumulados; nada persistido |
