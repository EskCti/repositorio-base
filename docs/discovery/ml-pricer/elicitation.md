# Elicitação — Precificador/Auditor Mercado Livre (MVP nº 1)

**Projeto**: complemento do Portfolio Hub — precificador/auditor Mercado Livre (ideias 1+2 do Showcase)
**Data**: 2026-12-30
**Método**: elicitação assistida a partir do plano de complemento (`docs/planning/plano-complemento-portfolio-hub.md`) e do design da change `ml-pricer-mvp`. As respostas preliminares estão marcadas `[suposição]` e **precisam ser confirmadas pelo dono** no gate T10/T11 (`validation.md`) antes da change de implementação `ep-107-ml-pricer`.
**Stakeholder**: Edson (dono do portfólio — vendedor de marketplace com drop; também operador e validador)
**Fontes**: `docs/planning/plano-complemento-portfolio-hub.md`, `openspec/changes/ml-pricer-mvp/{proposal,design}.md`

> **Nota de honestidade**: não houve gravação de entrevista nesta rodada. Esta elicitação consolida o que o plano/design já afirmam como intenção do dono e transforma cada lacuna em hipótese explícita (`[suposição]`) + pendência T07 com responsável e próxima ação. Nenhuma hipótese deve ser tratada como requisito aprovado sem o aceite do dono no gate.

---

## T01 — Roteiro de entrevista/workshop com o dono

| Campo T01 | Conteúdo |
|---|---|
| **Projeto/Iniciativa** | Precificador/auditor Mercado Livre — substituir a planilha de margens atual pela tela do Hub na operação do dono. |
| **Stakeholder** | Edson — dono do portfólio; vendedor ML com drop; opera a planilha de margens hoje. |
| **Objetivo da conversa** | Entender o fluxo atual da planilha, confirmar fórmulas (margem, tarifa, frete, preço sugerido), critérios de divergência, dados fiscais, formato de importação e permissões; validar o escopo do MVP e o que fica fora. |
| **Processo atual** | Planilha de margens mantida pelo dono: por anúncio/oferta, informa custo do fornecedor, tarifa do marketplace, frete, preço atual e margem alvo; calcula "você recebe", margem e preço sugerido; aponta anúncios fora do alvo. `[suposição]` |
| **Problemas e dores** | Erro manual de fórmula, colunas divergentes entre versões, retrabalho para achar anúncios com margem baixa/prejuízo, dados fiscais ausentes sem alerta, dificuldade de importar catálogo do fornecedor. `[suposição]` |
| **Regras de negócio** | Fórmula de margem e preço sugerido, tarifa percentual/fixa, frete, arredondamento, critérios/severidade de divergência, dados fiscais sempre da fonte. |
| **Exceções** | Custo ausente/zero; preço atual ≤ 0; tarifa % + margem alvo ≥ 100% (preço sugerido inviável); planilha com vírgula decimal, acentos, linhas vazias/duplicadas; produto sem NCM/EAN/CSOSN. |
| **Dados e documentos** | Amostra anonimizada da planilha (colunas, abas, fórmulas, formatos, exemplos numéricos); dados de fornecedor não podem ser versionados (LGPD). |
| **Sistemas e integrações** | Mercado Livre (somente leitura/importação assistida no MVP; **sem escrita**); fornecedor (custo informado/importado); Hub (Identity/JWT; Catalog sem vínculo no MVP); sem ERP Protheus. |
| **Dúvidas/Pendências** | PEND-009..PEND-018 (matriz T07 abaixo). |
| **Próximas ações** | Dono valida as hipóteses no gate T10/T11; qualquer alteração de fórmula/escopo vira T08/T09 antes da implementação. |

### Blocos e perguntas (90 min)

**Bloco 1 — Processo atual (15 min)**
1. Como você usa a planilha de margens hoje, passo a passo, do custo do fornecedor até decidir/ajustar o preço?
2. Quais abas existem (ofertas, fornecedores, parâmetros, histórico)? Quem mais acessa?
3. Com que frequência os custos/preços mudam? Você reajusta por lote ou anúncio a anúncio?
4. O que hoje é mais lento ou mais sujeito a erro?

**Bloco 2 — Regras de cálculo e exemplos numéricos (25 min)**
5. O que entra em "custo do fornecedor"? Embalagem/frete de compra entram ou só o custo do produto?
6. A tarifa do Mercado Livre é sempre percentual, sempre fixa ou depende da categoria/faixa de preço? Há tarifa fixa por item?
7. O frete é custo fixo por item, por pedido, calculado por peso/dimensão ou há subsídio? Quem paga o frete?
8. Como você calcula "você recebe"? É `preço − tarifa − frete`?
9. A margem é calculada sobre o **preço de venda** ou sobre o **"você recebe"**? Qual alvo você usa?
10. Como você chega ao preço sugerido? Pode dar 2–3 exemplos reais (custo, tarifa, frete, preço atual, margem alvo, preço sugerido)?
11. Impostos entram no cálculo do MVP ou só custo + tarifa + frete?
12. Como você arredonda centavos e percentuais (ex.: `R$ 176,47` vs `R$ 176,46`)?

**Bloco 3 — Divergências e dados fiscais (15 min)**
13. O que você chama de "divergência de anúncio"? (margem abaixo do alvo? prejuízo? anúncio sem custo? dado fiscal ausente/inválido?)
14. Quais severidades importam e o que você faz com cada uma?
15. Quais dados fiscais você guarda (`NCM`, `EAN`, `CSOSN`)? De onde vêm? O que fazer quando faltam ou estão inválidos?
16. Qual o formato esperado de cada um (dígitos, GTIN, CSOSN)?

**Bloco 4 — Importação e dados (15 min)**
17. Qual o formato real da planilha (colunas/abas/fórmulas)? Pode disponibilizar uma amostra anonimizada?
18. Prefere **upload de CSV** ou **colar dados** na tela? Precisa exportar CSV/PDF no MVP?
19. Há múltiplos custos por quantidade/faixa de fornecedor? Como tratar SKU duplicado?
20. Precisa vincular oferta a um projeto do Catalog ou fica separado?

**Bloco 5 — Acesso e escopo (10 min)**
21. O precificador é visão compartilhada da operação ou por usuário/owner? Quem pode criar/editar/excluir?
22. Precisa de mobile no MVP ou só web admin?
23. Confirma que o MVP é somente leitura/importação assistida, sem escrita/ajuste automático no Mercado Livre, campanhas ou publicação?

**Bloco 6 — Exceções e fechamento (10 min)**
24. O que deve acontecer com custo zero/ausente, preço ≤ 0, tarifa % + margem ≥ 100%?
25. Quais exemplos numéricos reais devem virar testes de aceitação?
26. Quem valida e qual o critério para considerar a planilha substituída pela tela do Hub?

---

## T02 — Ata de elicitação (pré-validação)

| Campo T02 | Conteúdo |
|---|---|
| **Data/Horário** | 2026-12-30 (consolidação documental; sem reunião gravada) |
| **Participantes** | Edson (dono/validador) — respostas preliminares derivadas do plano/design; a confirmar no gate T10/T11. |
| **Objetivo** | Estruturar requisitos do precificador/auditor Mercado Livre para o MVP nº 1. |
| **Contexto** | Portfolio Hub pós-EP-106; plano de complemento define o precificador como MVP nº 1 com critério de pronto "substituir a planilha de margens atual pela tela do Hub". |

### Requisitos identificados (preliminares)
- **RF-015**: cadastrar/editar/listar/detalhar/excluir ofertas (SKU/código, título, custo do fornecedor, tarifa percentual e/ou fixa, frete, preço atual, margem alvo, dados fiscais `NCM`/`EAN`/`CSOSN`, status).
- **RF-016**: calcular "você recebe", lucro e margem atual por oferta e em simulação.
- **RF-017**: calcular preço sugerido a partir de custo, tarifa, frete e margem alvo, com erro quando inviável.
- **RF-018**: listar/filtrar/paginar ofertas com visão de margens (painel).
- **RF-019**: relatório de divergências de anúncio com severidade e filtros.
- **RF-020**: importação assistida de planilha/CSV com validação acumulada e relatório de linhas rejeitadas.
- **RF-021**: dados fiscais copiados da fonte, validados por formato e opcionais, nunca inventados.
- **RF-022**: web admin do precificador (painel, detalhe/edição/importação/divergências) + item no shell.
- **RF-023**: endpoints autenticados (Bearer JWT), erros `{errors:[...]}`, OpenAPI `/docs`, métricas/telemetria.

### Regras de negócio mencionadas (preliminares)
- **RN-010**: dinheiro em centavos inteiros (`i64`) e percentuais em basis points (`u32`); proibido `f64`.
- **RN-011**: `você recebe = preço − tarifa − frete`; `lucro = você recebe − custo`; `margem = lucro / preço` `[suposição]`.
- **RN-012**: `preço sugerido = (custo + frete + tarifa fixa) / (1 − tarifa % − margem alvo)` `[suposição]`; denominador ≤ 0 → erro de domínio.
- **RN-013**: arredondamento half-up determinístico em centavos/bps, sem `f64` `[suposição]`.
- **RN-014**: validação acumulada (`DomainErrors`, RN-008 global).
- **RN-015**: `NCM`/`EAN`/`CSOSN` sempre da fonte; sem default; ausência sinalizada, invalidade rejeitada.
- **RN-016**: critérios/severidade de divergência `[suposição]` (prejuízo crítico; margem abaixo do alvo; custo ausente; dado fiscal ausente/inválido).
- **RN-017**: importação somente leitura, validação por linha/coluna, relatório de rejeitadas; upsert por `code` `[suposição]`.
- **RN-018**: acesso só para autenticados (`admin`/`member`); sem multi-tenant no MVP.
- **RN-019**: sem escrita/ajuste automático no Mercado Livre, campanhas ou publicação no MVP.

### Decisões preliminares
- **DEC-021**: BC `ml-pricing` no monólito (`crates/api/src/modules/ml_pricing`; rota `/api/pricing`; web `features/ml-pricing`).
- **DEC-022**: SD-07 Core do precificador; Identity OHS/Conformist; Catalog Separate Ways no MVP.
- **DEC-023**: dinheiro em centavos + basis points; sem `f64`; arredondamento half-up `[suposição]`.
- **DEC-024**: fórmulas provisórias de margem/preço sugerido `[suposição]` (validadas no gate).
- **DEC-025**: dados fiscais sem valor padrão (PEND-014).
- **DEC-026**: importação assistida CSV multipart, somente leitura; sem API oficial do ML no MVP.
- **DEC-027**: acesso compartilhado autenticado (`AuthUser` admin/member; sem owner/multi-tenant).
- **DEC-028**: eventos internos como structs (sem bus).
- **DEC-029**: schema próprio (`ml_pricing_offers`; migration `0010_ml_pricing_offers.sql`; sem join cross-BC).
- **DEC-030**: web Leptos SSR no shell admin; mobile fora do MVP.
- **DEC-031**: OpenAPI tag `ml-pricing`, métricas `pricing_*`, spans `pricing_calculate`/`pricing_import`.

### Dúvidas
PEND-009..PEND-018 (matriz T07 abaixo). Nenhuma dúvida ficou sem responsável e próxima ação.

### Pendências e próximas ações
| Pendência | Responsável | Prazo/Marco | Próxima ação |
|---|---|---|---|
| PEND-009..PEND-018 | dono do portfólio + `ddd-implementer` | Gate T10/T11 (antes de `ep-107-ml-pricer`) | Confirmar hipóteses `[suposição]`; divergência vira T08/T09 |

### Próxima reunião/marco
Gate T10/T11 (`docs/discovery/ml-pricer/validation.md`) — validação do dono antes de abrir a change de implementação `ep-107-ml-pricer`.

---

## Exemplos numéricos (T05 — validação de fórmulas)

Premissas `[suposição]` (PEND-009/010/011/013/018): margem sobre o preço de venda; tarifa = percentual sobre a venda + valor fixo; frete fixo por item; impostos fora do MVP; arredondamento **half-up** (meio para cima; negativo com meio para longe do zero); dinheiro em centavos (`i64`) e percentual em basis points (`u32`, 10.000 = 100%).

| Cenário | Entrada (centavos / bps) | Cálculo | Saída |
|---|---|---|---|
| **A — sem tarifa/frete** | custo 10000; tarifa 0 bps + fixa 0; frete 0; preço 12500; alvo 2000 | `você recebe = 12500 − 0 − 0 = 12500`; `lucro = 12500 − 10000 = 2500`; `margem = round(2500×10000/12500) = 2000`; `sugerido = round((10000+0+0)×10000/(10000−0−2000)) = 12500` | você recebe **12500**; lucro **2500**; margem **2000 bps (20%)**; sugerido **12500** |
| **B — tarifa % + frete** | custo 10000; tarifa 1200 bps + fixa 0; frete 2000; preço 20000; alvo 2000 | tarifa = `round(20000×1200/10000) = 2400`; `você recebe = 20000−2400−0−2000 = 15600`; `lucro = 5600`; `margem = round(5600×10000/20000) = 2800`; `sugerido = round((10000+2000+0)×10000/(10000−1200−2000)) = round(120000000/6800) = 17647` | você recebe **15600**; lucro **5600**; margem **2800 bps (28%)**; sugerido **17647** |
| **C — tarifa fixa** | custo 5000; tarifa 0 + fixa 400; frete 1000; preço 7111; alvo 1000 | `você recebe = 7111−0−400−1000 = 5711`; `lucro = 711`; `margem = round(711×10000/7111) = round(999,86) = 1000`; `sugerido = round((5000+1000+400)×10000/(10000−0−1000)) = round(64000000/9000) = 7111` | você recebe **5711**; lucro **711**; margem **1000 bps (10%)**; sugerido **7111** |
| **D — inviável** | custo 10000; tarifa 6000 bps; frete 0; alvo 4000 | denominador `10000−6000−4000 = 0` | **erro de domínio** (tarifa % + margem alvo ≥ 100%); nunca `NaN`/infinito (RN-012) |
| **E — prejuízo** | custo 10000; tarifa 1000 bps; fixa 0; frete 2000; preço 13000; alvo 2000 | tarifa = 1300; `você recebe = 9700`; `lucro = −300`; `margem = round(−300×10000/13000) = −231`; `sugerido = round(120000000/7000) = 17143` | divergência **Loss** (Critical); margem **−231 bps**; sugerido **17143** |
| **F — abaixo do alvo** | custo 10000; tarifa 1000 bps; fixa 0; frete 0; preço 14000; alvo 2000 | tarifa = 1400; `você recebe = 12600`; `lucro = 2600`; `margem = round(26000000/14000) = 1857`; gap = `2000−1857 = 143 bps`; `sugerido = round(100000000/7000) = 14286` | divergência **MarginBelowTarget** (Medium, gap < 500 bps); sugerido **14286** |
| **G — custo/fiscal ausente** | custo 0; tarifa 0; frete 0; preço 10000; alvo 2000; sem NCM/EAN/CSOSN | `você recebe = 10000`; `lucro = 10000`; `margem = 10000 bps` | divergências **MissingCost** (Medium) e **MissingTaxData** (Low); custo não é inventado |
| **H — dado fiscal inválido** | `NCM="123"`, `EAN="123"`, `CSOSN="12"` | VOs `Ncm`/`Ean`/`Csosn` validam formato | **erros acumulados** (lista completa, RN-008/RN-014); nada é salvo |

> Tolerância de arredondamento: no cenário **B**, recalcular a margem no preço sugerido `17647` resulta em `1999 bps` (≈20%), 1 bp abaixo do alvo — aceito como efeito de arredondamento determinístico (RN-013) e coberto por teste de propriedade/tolerância de 1 bp.

---

## T07 — Dúvidas e pendências (matriz de controle)

| ID | Descrição da dúvida/pendência | Tipo | Origem | Impacto se não resolver | Responsável | Prazo/Marco | Status | Resposta/evidência preliminar (`[suposição]`) e próxima ação |
|---|---|---|---|---|---|---|---|---|
| **PEND-009** | Margem é calculada sobre o **preço de venda** ou sobre o "você recebe"? | Regra | RF-016 / RN-011 | **Alto** — muda fórmula, preço sugerido, divergência e testes | dono do portfólio | Gate T10/T11 (antes de `ep-107-ml-pricer`) | Aberta | `[suposição]` sobre preço de venda (`lucro/preço`); dono confirmar com 2–3 exemplos reais |
| **PEND-010** | Tarifa do ML é percentual, fixa ou ambas (por categoria/faixa)? Frete é fixo por item/pedido/calculado? Há subsídio? | Regra | RF-016/017 / RN-011/012 | **Alto** — altera VOs `MarketplaceFee`/`ShippingCost` e fórmula | dono do portfólio | Gate T10/T11 | Aberta | `[suposição]` percentual + fixa; frete fixo por item, sem subsídio; confirmar por categoria |
| **PEND-011** | Impostos entram no cálculo do MVP? | Escopo | plano/design | **Médio** — pode adicionar alíquota/campo e nova fórmula | dono do portfólio | Gate T10/T11 | Aberta | `[suposição]` fora do MVP (custo + tarifa + frete); registrar T08/T09 se entrar |
| **PEND-012** | Formato exato da planilha atual (colunas/abas/fórmulas) e múltiplos custos por quantidade/faixa de fornecedor? | Validação | análise da planilha | **Alto** — define contrato de importação e VOs | dono do portfólio | Gate T10/T11 | Aberta | `[suposição]` CSV com cabeçalho de 11 colunas (`spreadsheet-analysis.md`); custo único; dono enviar amostra anonimizada |
| **PEND-013** | O que caracteriza "divergência de anúncio" e quais severidades importam? | Regra | RF-019 / RN-016 | **Médio** — afeta relatório, UI e testes | dono do portfólio | Gate T10/T11 | Aberta | `[suposição]` Loss(Critical), MarginBelowTarget(High se gap ≥ 500 bps; senão Medium), MissingCost(Medium), MissingTaxData/Low; confirmar limiares |
| **PEND-014** | Quais dados fiscais são obrigatórios, formatos e de onde vêm? | Regra | RF-021 / RN-015 | **Médio** — validação de VOs e divergência | dono do portfólio | Gate T10/T11 | Aberta | `[suposição]` `NCM` 8 dígitos, `EAN` GTIN 8/12/13/14, `CSOSN` 3 dígitos; todos opcionais, sem default; sempre da fonte |
| **PEND-015** | Precificador compartilhado ou por usuário/owner? Permissões além de `admin`/`member`? Multi-tenant? | Decisão | RF-023 / RN-018 | **Médio** — afeta autorização, schema e queries | dono do portfólio | Gate T10/T11 | Aberta | `[suposição]` compartilhado entre autenticados `admin`/`member`; sem owner/multi-tenant no MVP (DEC-027) |
| **PEND-016** | Importação por upload ou colar dados? Exportar CSV/PDF no MVP? Vínculo a projeto do Catalog? | Decisão | RF-020 / RN-017 | **Médio** — afeta endpoints, web e escopo | dono do portfólio | Gate T10/T11 | Aberta | `[suposição]` upload CSV multipart; export fora do MVP; Catalog Separate Ways (sem vínculo) |
| **PEND-017** | Quais exemplos reais de margem/preço devem virar testes de aceitação? | Validação | design/Open Questions | **Médio** — fixtures e critérios de aceite | dono do portfólio | Início de `ep-107-ml-pricer` | Aberta | `[suposição]` cenários A–H acima; dono trocar/adicionar com números reais anonimizados |
| **PEND-018** | Regra de arredondamento e limites numéricos (centavos/bps). | Regra | RN-013 | **Baixo/Médio** — diferença de 1 centavo/bp | dono do portfólio + `ddd-implementer` | Início de `ep-107-ml-pricer` | Aberta | `[suposição]` half-up determinístico com inteiros; validar com exemplo C/B |

### Verificação do bloco T07
- Cada dúvida tem **responsável**, **prazo/marco** e **próxima ação** (nenhuma órfã).
- Toda regra de cálculo citada tem **exemplo numérico** (cenários A–H).
- Nenhuma pendência crítica sem plano: as de impacto Alto/Médio são validadas no gate T10/T11 antes da implementação; mudanças posteriores entram por T08/T09.
