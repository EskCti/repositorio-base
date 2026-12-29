# `mock-protheus` — mock do ERP Protheus

Mock HTTP em **Rust + Axum** que simula a fronteira com o ERP **Protheus** para demonstração e testes locais, **sem credenciais nem dados reais** (RF-014, DEC-009). É um crate isolado: não depende de domínio, banco ou outros módulos da API.

Ele é usado por dois consumidores do Portfolio Hub:

- **Gateway (EP-101)**: consultas autenticadas `GET /api/gateway/protheus/{pedidos,clientes}` via ACL.
- **Trilha Modernização Protheus (EP-106)**: prova viva de contrato, idempotência e erro fiscal exibida em `/protheus` e retornada por `GET /api/protheus-track`.

> Este crate é uma **simulação local**. Não é o Protheus real, não executa AdvPL/TLPP e não deve ser exposto na internet.

---

## Como funciona

```
                        ┌──────────────────────────────┐
                        │  crates/mock-protheus        │
                        │  (Axum, :4001)               │
                        │  estado em memória           │
                        └──────────────┬───────────────┘
                                       ▲
        GET /api/gateway/protheus/*    │    GET /api/protheus-track
        (Gateway EP-101 + ACL)         │    (Trilha EP-106 + ACL)
                     │                 │
                     ▼                 │
        HttpProtheusAdapter    HttpProtheusTrackProofAdapter
        (só GET; cache/rate    (GET contrato + POST idempotência
         limit no Gateway)      + POST erro fiscal; timeout 3s)
```

- O servidor sobe com `cargo run -p mock-protheus` ou pelo Docker Compose (`--profile dev`) e escuta em `MOCK_BIND_ADDR` (default `0.0.0.0:4001`).
- `router()` monta as rotas e cria um `MockState` em memória (`Arc<Mutex<MockState>>`), compartilhado entre clones do router (os testes reutilizam o mesmo router).
- O estado guarda os pedidos já criados por `Idempotency-Key` (`HashMap<String, StoredOrder>`) e um contador sequencial de pedidos (`next_order_seq`, iniciado em `2`; o primeiro pedido criado é `C000003`).
- **O estado vive apenas no processo**: reiniciar o mock zera pedidos idempotentes e a sequência de números.
- Os `GET` devolvem dados estáticos fictícios; os `POST` validam o payload, acumulam erros e respondem no envelope `{ "errors": [...] }` (RN-008).
- Em `main.rs`, `tracing_subscriber::fmt::init()` registra os logs e `axum::serve(listener, router())` sobe o serviço.

---

## Como subir

### Local (Cargo)

```bash
cargo run -p mock-protheus          # http://localhost:4001 (MOCK_BIND_ADDR default)
# personalizar porta/endereço:
MOCK_BIND_ADDR=127.0.0.1:4010 cargo run -p mock-protheus
```

### Docker Compose (perfil `dev`)

```bash
docker compose --profile dev up -d mock-protheus
curl -fsS http://localhost:4001/mock/protheus/pedidos
```

Variável do serviço no Compose: `MOCK_BIND_ADDR=0.0.0.0:4001`, porta publicada `4001:4001`.

### Ligação com a API

A API consome o mock por `MOCK_PROTHEUS_URL` (default `http://localhost:4001`), usada tanto pelo Gateway quanto pela prova viva de `GET /api/protheus-track`. Não há variável nova para a trilha.

```bash
# .env da API (dev)
MOCK_PROTHEUS_URL=http://localhost:4001
```

---

## Endpoints

| Método | Rota | Autenticação | Resumo |
|---|---|---|---|
| `GET` | `/mock/protheus/pedidos` | — | Lista pedidos estáticos |
| `GET` | `/mock/protheus/clientes` | — | Lista clientes estáticos |
| `POST` | `/mock/protheus/pedidos` | `Idempotency-Key` (header) | Cria pedido de forma idempotente |
| `POST` | `/mock/protheus/fiscal/validar` | — | Valida dados fiscais fornecidos |

Rotas não definidas respondem `404` (404 padrão do Axum). O mock **não** exige JWT; a autenticação fica no Gateway/trilha da API.

### `GET /mock/protheus/pedidos`

Retorna `200` com dois pedidos fictícios (`C000001` e `C000002`), com `numero`, `filial`, `cliente`, `loja`, `data_emissao`, `valor_total`, `status` e `itens` (`produto`, `descricao`, `quantidade`, `preco_unitario`).

```bash
curl -fsS http://localhost:4001/mock/protheus/pedidos
```

```json
{
  "pagina": 1,
  "total_paginas": 1,
  "pedidos": [
    {
      "numero": "C000001",
      "filial": "01",
      "cliente": "000001",
      "loja": "01",
      "data_emissao": "2026-12-01",
      "valor_total": 15400.5,
      "status": "Aprovado",
      "itens": [
        {
          "produto": "PA1001",
          "descricao": "Plano de Manutencao Anual",
          "quantidade": 10,
          "preco_unitario": 1540.05
        }
      ]
    }
  ]
}
```

*(o exemplo omite o segundo pedido; a resposta real traz os dois)*

### `GET /mock/protheus/clientes`

Retorna `200` com dois clientes fictícios (`000001` e `000002`), com `codigo`, `loja`, `nome`, `cnpj`, `cidade`, `uf` e `status`.

```bash
curl -fsS http://localhost:4001/mock/protheus/clientes
```

```json
{
  "pagina": 1,
  "total_paginas": 1,
  "clientes": [
    {
      "codigo": "000001",
      "loja": "01",
      "nome": "ACME Industria e Comercio LTDA",
      "cnpj": "12.345.678/0001-90",
      "cidade": "Sao Paulo",
      "uf": "SP",
      "status": "Ativo"
    }
  ]
}
```

### `POST /mock/protheus/pedidos` — criação idempotente

Headers:

- `Content-Type: application/json`
- `Idempotency-Key`: **obrigatório** e não vazio (espaços nas pontas são removidos).

Payload mínimo:

```json
{
  "cliente": "000001",
  "loja": "01",
  "itens": [
    {
      "produto": "PA1001",
      "descricao": "Plano",
      "quantidade": 2,
      "preco_unitario": 100.0
    }
  ]
}
```

Validações (erros acumulados em `errors`):

- `cliente`: string não vazia → `cliente is required`
- `loja`: string não vazia → `loja is required`
- `itens`: array com pelo menos um item → `itens must contain at least one item`
- item `produto`: string não vazia → `itens[i].produto is required`
- item `quantidade`: inteiro positivo (`> 0`) → `itens[i].quantidade must be positive`
- item `preco_unitario`: número finito positivo (`> 0`) → `itens[i].preco_unitario must be positive`
- JSON inválido ou `Content-Type` inadequado → `invalid JSON payload: ...`
- `Idempotency-Key` ausente/em branco → `Idempotency-Key header is required`

Comportamento por chave:

| Situação | Status | Corpo / headers |
|---|---|---|
| Chave nova + payload válido | `201` | Pedido criado (`numero`: `C000003`, `C000004`, ...; `status: "Pendente"`; `valor_total` somado dos itens) |
| Mesma chave + mesmo payload | `200` | Mesmo pedido (`numero` idêntico) + header `Idempotent-Replay: true`; nenhum pedido novo é criado |
| Mesma chave + payload diferente | `409` | `{ "errors": ["Idempotency-Key reused with a different payload"] }` |
| Chave ausente/inválida ou payload inválido | `400` | `{ "errors": [ ... ] }` com a lista completa; nada é criado |

Exemplo:

```bash
curl -i -X POST http://localhost:4001/mock/protheus/pedidos \
  -H 'Content-Type: application/json' \
  -H 'Idempotency-Key: pedido-123' \
  -d '{
    "cliente": "000001",
    "loja": "01",
    "itens": [
      {"produto": "PA1001", "descricao": "Plano", "quantidade": 2, "preco_unitario": 100.0}
    ]
  }'
```

`201 Created`:

```json
{
  "numero": "C000003",
  "filial": "01",
  "cliente": "000001",
  "loja": "01",
  "data_emissao": "2026-12-29",
  "valor_total": 200.0,
  "status": "Pendente",
  "itens": [
    {"produto": "PA1001", "descricao": "Plano", "quantidade": 2, "preco_unitario": 100.0}
  ]
}
```

Reenvio idêntico (mesmo header e mesmo corpo) → `200 OK` com o mesmo JSON e `Idempotent-Replay: true`.

Detalhes:

- A comparação do replay é estrutural sobre o JSON recebido (`serde_json::Value`). Para obter replay, reenvie exatamente o mesmo payload (ordem de itens importa).
- `valor_total` é a soma de `quantidade * preco_unitario` dos itens; `data_emissao` é fixa em `2026-12-29` nesta simulação; `filial` é `"01"`.
- Os itens são ecoados no pedido criado como foram enviados (incluindo `descricao` quando presente).
- O contador de números só avança para chaves novas; replays não incrementam.

### `POST /mock/protheus/fiscal/validar` — validação fiscal simulada

Valida os dados fiscais **fornecidos pela fonte** (`NCM`, `EAN`, `CSOSN`). O mock **nunca preenche valores padrão nem inventa dados fiscais**; ausência/invalidade é rejeição.

Payload:

```json
{
  "ncm": "12345678",
  "ean": "7891234567895",
  "csosn": "102"
}
```

Regras:

| Campo | Regra | Mensagem de ausência | Mensagem de formato inválido |
|---|---|---|---|
| `ncm` | 8 dígitos numéricos | `ncm is required` | `ncm must have 8 digits` |
| `ean` | 8, 12, 13 ou 14 dígitos numéricos | `ean is required` | `ean must have 8, 12, 13 or 14 digits` |
| `csosn` | 3 dígitos numéricos | `csosn is required` | `csosn must have 3 digits` |

Os valores são `trim` antes da validação e ecoados (normalizados) na resposta de sucesso.

| Situação | Status | Corpo |
|---|---|---|
| Todos os campos válidos | `200` | `{ "status": "Aprovado", "ncm": "...", "ean": "...", "csosn": "..." }` |
| Campo ausente, vazio ou fora do formato | `422` | `{ "errors": [ ... ] }` com todos os erros |
| JSON inválido | `400` | `{ "errors": ["invalid JSON payload: ..."] }` |

Exemplos:

```bash
# válido → 200
curl -i -X POST http://localhost:4001/mock/protheus/fiscal/validar \
  -H 'Content-Type: application/json' \
  -d '{"ncm":"12345678","ean":"7891234567895","csosn":"102"}'

# ausentes → 422 com 3 erros
curl -i -X POST http://localhost:4001/mock/protheus/fiscal/validar \
  -H 'Content-Type: application/json' \
  -d '{}'
```

```json
// 422 (dados ausentes)
{"errors":["ncm is required","ean is required","csosn is required"]}

// 422 (formatos inválidos)
{"errors":["ncm must have 8 digits","ean must have 8, 12, 13 or 14 digits","csosn must have 3 digits"]}
```

---

## Quem consome e como

### Gateway (EP-101)

`crates/api/src/modules/gateway/infrastructure/http_protheus_adapter.rs` (ACL) chama apenas os `GET`:

- `GET /mock/protheus/pedidos` → contrato interno `OrdersPage` (`page`, `total_pages`, `orders` com `number`, `branch`, `customer_code`, `store`, `issue_date`, `total_value`, `status`, `items`).
- `GET /mock/protheus/clientes` → contrato interno `CustomersPage` (`page`, `total_pages`, `customers` com `code`, `store`, `name`, `tax_id`, `city`, `state`, `status`).

Autenticação (Bearer), rate limit, cache e mapeamento de erro ficam no Gateway; o mock não conhece esses conceitos. A propagação de `traceparent` (EP-105) parte do Gateway; o mock não propaga para frente.

### Trilha Modernização Protheus (EP-106)

`GET /api/protheus-track` (público) executa a **prova viva** sem cache a cada consulta, via `HttpProtheusTrackProofAdapter` (`crates/api/src/modules/showcase/infrastructure/http_protheus_track_proof_adapter.rs`), com timeout de **3 segundos**:

1. **Contrato**: `GET /mock/protheus/pedidos` + `GET /mock/protheus/clientes` → status, contagens e número do primeiro pedido (`sample_order`).
2. **Idempotência**: `POST /mock/protheus/pedidos` com chave nova `track-proof-<uuid>` e payload de demonstração fixo (`cliente: 000001`, `loja: 01`, item `PA1001`, quantidade `1`, preço `100.0`); espera `201` na primeira chamada e `200` + `Idempotent-Replay: true` no replay, com o mesmo `numero`.
3. **Erro fiscal**: `POST /mock/protheus/fiscal/validar` com corpo `{}` (sem preencher `NCM`/`EAN`/`CSOSN`) → espera `422` com a lista de erros.

Qualquer falha de conexão, timeout, status inesperado ou parse é convertida em `proof.status = "Unavailable"` com descrição em `proof.errors`; `GET /api/protheus-track` continua respondendo **`200`** com os 4 passos (nunca `500` por mock fora). O web `/protheus` exibe o aviso de indisponibilidade mantendo os passos visíveis. O adapter registra o span `protheus_track_proof` (`status`, `upstream_status`).

---

## Código e estrutura

```
crates/mock-protheus/
├── Cargo.toml
├── Dockerfile
├── README.md          # este documento
├── AGENTS.md          # guia para agentes/desenvolvedores
└── src/
    ├── lib.rs         # router(), MockState/StoredOrder, handlers e testes oneshot
    └── main.rs        # serve em MOCK_BIND_ADDR (:4001), tracing e boot
```

Principais tipos em `src/lib.rs`:

- `MockState { orders: HashMap<String, StoredOrder>, next_order_seq: u64 }` — estado idempotente em memória.
- `StoredOrder { payload: Value, order: Value }` — payload recebido e pedido criado para replay/conflito.
- `router()` — monta as rotas e compartilha o `Arc<Mutex<MockState>>` com `with_state`.
- Handlers: `pedidos` (GET), `clientes` (GET), `create_order` (POST), `validate_fiscal` (POST).
- Validações puras: `validate_order_payload`, `validate_digits_field`, `order_total`.

---

## Testes

```bash
cargo test -p mock-protheus
cargo clippy -p mock-protheus --all-targets -- -D warnings
# opcional (fechamento): memory-check
MEMORY_CHECK_PACKAGE=mock-protheus bash scripts/check-memory-rs.sh
```

Os testes são determinísticos e não dependem de serviços externos: usam `tower::ServiceExt::oneshot` com o mesmo router clonado para compartilhar o estado em memória. Cenários cobertos:

- `GET pedidos`/`clientes` (200 + shape) e rota desconhecida (404).
- `POST pedidos`: criação `201` (`C000003`, `valor_total`), replay `200` com `Idempotent-Replay: true` e mesmo `numero`, conflito `409`, chave ausente/payload inválido `400` com erros acumulados e JSON inválido.
- `POST fiscal/validar`: dados válidos `200` (eco dos valores), ausentes `422`, formatos inválidos `422`, parcial `422` com apenas os erros pendentes, JSON inválido `400` e todos os comprimentos válidos de `EAN` (8/12/13/14).

---

## Limitações e cuidados

- **Sem persistência**: estado idempotente e contador de pedidos vivem só no processo; reinício zera tudo.
- **Sem autenticação/CORS**: é um mock local; a borda de segurança é responsabilidade do Gateway/trilha e do ambiente local.
- **Dados fictícios**: pedidos/clientes são estáticos e não representam dados reais; nunca coloque credenciais ou dados reais no crate.
- **Sem escrita real no ERP**: não há protocolo AdvPL/TLPP, nem integração com Protheus real; o contrato é uma simulação para demonstração/testes.
- **Dados fiscais não são inventados**: `NCM`/`EAN`/`CSOSN` devem vir de quem chama; ausência/invalidade retorna `422`.
- **Replay compara o payload JSON recebido**: reenvie o mesmo documento para obter `200`; qualquer diferença com a mesma chave retorna `409`.
- **Fora de escopo**: atualização/exclusão de pedidos, paginação real, filtros, outras entidades do ERP, emissão fiscal real e contratos diferentes dos documentados aqui.

---

## Referências

- `crates/mock-protheus/AGENTS.md` — papel, comandos e convenções do crate.
- `openspec/specs/protheus-mock/spec.md` — contrato observável consolidado.
- `openspec/changes/archive/2026-12-29-ep-106-protheus-showcase-track/` — proposta/design/tasks da trilha Protheus e da prova viva.
- `docs/planning/plano-complemento-portfolio-hub.md` — contexto do complemento (trilha Protheus + MVP precificador).
- `crates/api/src/modules/gateway/infrastructure/http_protheus_adapter.rs` — ACL consumidora (Gateway).
- `crates/api/src/modules/showcase/infrastructure/http_protheus_track_proof_adapter.rs` — ACL consumidora (prova viva da trilha).
