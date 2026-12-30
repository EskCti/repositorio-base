# Inventário de entrega — Precificador/Auditor Mercado Livre

**Fonte**: discovery `docs/discovery/ml-pricer/*` (2026-12-30) + `openspec/changes/ml-pricer-mvp/design.md`
**Legado**: operação em planilha de margens (sem codebase); amostra anonimizada sintética

## Resumo

| Superfície | Presente no legado? | No MVP do Hub? | Observação |
|---|---|---|---|
| Painel web admin | Sim (planilha de margens) | **Sim** (Leptos SSR, autenticado) | substitui a planilha na operação do dono |
| App mobile / campo | Não | **Não** | mobile Dioxus fora do MVP (DEC-030) |
| API/integrações only | Não | Sim (API REST Axum) | consumida pela web; Bearer JWT |

## Telas web por área de negócio

| Área (≈ BC futuro) | Telas / rotas principais | CRUD? | Relatórios? |
|---|---|---|---|
| Precificador (BC-04 `ml-pricing`) | `/pricing` (painel/lista de margens), `/pricing/offers/new` (nova oferta), `/pricing/offers/{id}` (detalhe/edição + cálculo), `/pricing/import` (importação assistida + erros), `/pricing/divergences` (divergências) | Sim (ofertas: criar/ler/editar/excluir) | Sim (painel de margens e divergências) |
| Auth (BC-03 Identity — existente) | `/login`, `/logout` (reutilizadas) | — | — |
| Shell admin (existente) | item "Precificador" no menu (protegido por `RequireAuth`) | — | — |

## Mobile (se aplicável)

| Fluxo | Telas | Paridade MVP? |
|---|---|---|
| — | Nenhuma (mobile fora do MVP) | Não — fase futura (sem tasks no EP-107) |

## API-only / suporte

- `/health`, `/metrics`, `/docs` (existentes; `/docs` recebe a tag `ml-pricing`).
- `POST /api/pricing/import` (multipart CSV) — usado pela tela `/pricing/import`.
- Sem integração externa ativa no MVP (sem Mercado Livre/fornecedor/Protheus); ACL futura de leitura apenas desenhada.

## Próximo passo

→ `docs/modeling/portfolio-base/ddd-tactical-model.md` espelha as colunas **API | Web | Mobile** por BC (BC-04: API Sim, Web Sim, Mobile Não).
→ `docs/planning/portfolio-base/delivery-profile.md` registra o perfil do BC `ml-pricing`; `backlog.md` §EP-107 gera as tasks da cadeia web (`entity → usecase → repository → page → form-web`).
