# Análise da planilha/operação — Precificador Mercado Livre

**Fonte**: operação real do dono (vendedor de marketplace com drop), hoje mantida em planilha de margens
**Data**: 2026-12-30
**Método**: análise documental a partir do plano/design + **amostra anonimizada sintética** (nenhuma planilha real ou dado de fornecedor foi versionado — PEND-012/LGPD)
**Marca**: `[inferido]` = dedução a partir do plano/design; `[suposição]` = hipótese a confirmar com o dono no gate T10/T11

> **Nota de honestidade**: nenhum arquivo de planilha real foi disponibilizado nesta rodada. O que está abaixo é a **estrutura mínima esperada** para a planilha de margens, usada para derivar o contrato de importação assistida e os VOs. A amostra é **sintética** (SKUs e números fictícios).

---

## 1. Amostra anonimizada sintética (CSV)

```csv
code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn
SKU-001,Organizador de Gaveta 4 Divisões,100.00,12,0,20.00,200.00,20,39249000,7891234567895,102
SKU-002,Suporte de Celular Ajustável,50.00,0,4.00,10.00,71.11,10,,,102
SKU-003,Kit Cabos USB-C 3un,0.00,10,0,0,100.00,20,123,123,12
SKU-004,Caneca Térmica 500ml,40.00,10,0,0,130.00,20,39241000,7891234567895,
```

SKU-001..004 são fictícios; os cenários numéricos batem com `elicitation.md` (B, C, G, H).

---

## 2. Estrutura da planilha `[inferido]`/`[suposição]`

### 2.1 Abas
| Aba | Conteúdo esperado | Status |
|---|---|---|
| `Ofertas` | uma linha por anúncio/oferta com custo, tarifa, frete, preço atual, margem alvo, fiscais | `[inferido]` |
| `Parâmetros` | tarifa padrão do ML, margem alvo padrão | `[suposição]` — pode não existir no MVP |
| `Fornecedores` | contatos/prazos/condições (dados sensíveis — **não** versionar) | `[suposição]` — fora do MVP |

### 2.2 Colunas da aba `Ofertas`
| Coluna (pt) | Campo de domínio | Tipo/Formato esperado | Obrigatória? | Observação |
|---|---|---|---|---|
| SKU / Código | `OfferCode` (`code`) | texto 1..=64, normalizado (trim + maiúsculas `[suposição]`) | Sim | chave natural/upsert `[suposição]` |
| Título | `ProductTitle` | texto 2..=200 | Sim | descrição do anúncio |
| Custo do fornecedor | `SupplierCost` | moeda BRL (R$ 1.234,56 ou 1234.56) | Sim (zero sinaliza ausência — PEND-013) | converter para centavos `i64` |
| Tarifa % | `MarketplaceFee.percent_bps` | percentual (12 ou 12,5) → bps `u32` | Sim (0 permitido) | 10.000 = 100% |
| Tarifa fixa | `MarketplaceFee.fixed_cents` | moeda BRL | Não (default 0? **não** — campo obrigatório com valor explícito `[suposição]`) | pode ser 0 |
| Frete | `ShippingCost` | moeda BRL | Sim (0 permitido) | fixo por item `[suposição]` |
| Preço atual | `SalePrice` | moeda BRL (> 0) | Sim | preço do anúncio hoje |
| Margem alvo | `TargetMargin` | percentual → bps | Sim (0..100) | `[suposição]` sobre preço de venda |
| NCM | `TaxData.ncm` | 8 dígitos | Não | opcional, sem default |
| EAN | `TaxData.ean` | GTIN 8/12/13/14 dígitos `[suposição]` | Não | opcional, sem default |
| CSOSN | `TaxData.csosn` | 3 dígitos `[suposição]` | Não | opcional, sem default |
| Você recebe / Margem / Preço sugerido | **calculados** | — | Não | a planilha pode ter fórmulas; na importação são **recalculados** pelo domínio e ignorados como entrada `[suposição]` |

### 2.3 Formatos e normalização `[inferido]`
- **Moeda**: vírgula decimal e ponto de milhar (`R$ 176,47`), eventualmente símbolo `R$`; aceitar também `176.47` no CSV (`[suposição]`). Parser converte para centavos sem `f64` (parse decimal por string → `i64`).
- **Percentual**: `12`, `12%`, `12,5` → `u32` bps (1200, 1250). Rejeitar negativos e > 100%.
- **Texto**: trim; preservar acentos; título limitado; SKU normalizado.
- **Linhas**: cabeçalho obrigatório; linhas vazias ignoradas; UTF-8 (BOM opcional); `;` ou `,` como separador `[suposição]`.
- **Fiscais**: campo vazio = ausente (não é default); preenchido = validar formato.

### 2.4 Fórmulas encontradas/esperadas `[inferido]`/`[suposição]`
| Célula da planilha | Fórmula esperada | Regra no domínio |
|---|---|---|
| Você recebe | `preço − (preço × tarifa%) − tarifa fixa − frete` | RN-011 (`MarginCalculator`) |
| Lucro | `você recebe − custo` | RN-011 |
| Margem atual | `lucro / preço` (formatada %) | RN-011 `[suposição]` sobre preço de venda (PEND-009) |
| Preço sugerido | `(custo + frete + tarifa fixa) / (1 − tarifa% − margem alvo)` | RN-012 `[suposição]` (PEND-010) |
| Alerta de divergência | compara margem atual × alvo / lucro < 0 | RN-016 (PEND-013) |

### 2.5 Casos de borda e inconsistências observáveis `[inferido]`
| Caso | Exemplo | Tratamento esperado |
|---|---|---|
| Custo ausente/zero | SKU-003 | aceito com `supplier_cost=0` e sinalizado como `MissingCost` (divergência) — não inventar custo (RN-015/RN-016) |
| Dado fiscal inválido | SKU-003 (`NCM=123`, `EAN=123`, `CSOSN=12`) | **rejeitar linha** com erros acumulados por campo (RN-014) |
| Dado fiscal ausente | SKU-002 sem NCM/EAN; SKU-004 sem CSOSN | aceito; sinalizado como `MissingTaxData` (Low) — sem default |
| Tarifa % + margem ≥ 100% | tarifa 60%, alvo 40% | erro de cálculo (RN-012), não `NaN`/infinito |
| Preço ≤ 0 | `current_price = 0` | rejeitar no VO `SalePrice` (RN-009 global/RN-014) |
| SKU duplicado | duas linhas `SKU-001` | upsert pela última linha válida + aviso no relatório `[suposição]` (PEND-012) |
| Vírgula/ponto decimal | `100,00` vs `100.00` | parser determinístico para centavos; rejeitar formato ambíguo |
| Múltiplos custos por faixa/quantidade | — | **fora do MVP** `[suposição]`; custo único por oferta |
| Impostos | — | fora do MVP `[suposição]` (PEND-011) |

---

## 3. Contrato mínimo de importação assistida (CSV)

- **Endpoint** (a criar em `ep-107-ml-pricer`): `POST /api/pricing/import` (`multipart/form-data`, campo `file`, `text/csv`), Bearer JWT (`AuthUser`, `admin`/`member`).
- **Cabeçalho obrigatório** (nomes canônicos em inglês; aliases pt-BR aceitos `[suposição]`):
  `code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn`
- **Obrigatórias**: `code`, `title`, `supplier_cost`, `marketplace_fee_percent`, `marketplace_fee_fixed`, `shipping_cost`, `current_price`, `target_margin`.
- **Opcionais**: `ncm`, `ean`, `csosn` (vazio = ausente; nunca default).
- **Validação acumulada por linha e por campo**; resposta `OfferImportReportDTO` com `totalRows`, `acceptedRows`, `rejectedRows`, `errors[{line, field, message}]`.
- **Persistência**: apenas linhas válidas; `upsert` por `code` `[suposição]`; linha rejeitada não persiste parcialmente.
- **Somente leitura**: nenhuma chamada de escrita ao Mercado Livre; nenhum upload de planilha real versionado.

---

## 4. Lacunas e PENDs

| Lacuna | PEND | Próxima ação |
|---|---|---|
| Planilha real (colunas/abas/fórmulas) não analisada | PEND-012 | Dono disponibiliza amostra anonimizada antes de `ep-107-ml-pricer` |
| Fórmula de margem (preço vs você recebe) | PEND-009 | Confirmar com exemplos reais |
| Tarifa/frete (percentual/fixa/faixa) | PEND-010 | Confirmar por categoria |
| Impostos no cálculo | PEND-011 | Confirmar fora do MVP |
| Critérios/limiares de divergência | PEND-013 | Confirmar tabela RN-016 |
| Formatos fiscais | PEND-014 | Confirmar NCM/EAN/CSOSN |
| Exemplos reais de aceite | PEND-017 | Trocar cenários A–H por números reais anonimizados |

> Nenhum dado real de fornecedor foi versionado; fixtures de teste devem ser sintéticas (RNF-023).
