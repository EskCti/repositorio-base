# AGENTS.md — `crates/shared-kernel`

## Papel
Kernel compartilhado (lib pura) usado por todos os Bounded Contexts. Não depende de
Axum/sqlx/Leptos.

## Estado atual
Tipos base prontos: `DomainResult<T>`, `DomainErrors` (acumula a lista completa, RN-008),
`DomainError`, `AppError`, traits `Entity`, `ValueObject`, `UseCase` e helpers
`combine2`/`combine_errors`.

## Stack e versões
Rust 2021 · `async-trait` · `thiserror` · `uuid` · dev: `tokio`, `pretty_assertions`.

## Layout
```
src/
├── lib.rs          # re-exports públicos
├── entity.rs       # trait Entity + EntityId
├── value_object.rs # trait ValueObject
├── result.rs       # DomainResult alias + combine helpers
├── error.rs        # DomainError / DomainErrors / AppError
└── use_case.rs     # trait UseCase<I, O>
```

## Comandos
```bash
cargo test -p shared-kernel
cargo llvm-cov -p shared-kernel --summary-only --fail-under-lines 95
```

## Definição de pronto
- `cargo test -p shared-kernel` verde.
- Cobertura de linhas ≥95% (atual ~98%).
- Nenhuma dependência de infraestrutura (Axum/sqlx/Leptos).

## Convenções
- **Nunca** redefinir `Result`: `DomainResult<T>` é alias de `std::result::Result<T, DomainErrors>`.
- Erros acumulam; não descartar o primeiro (RN-008).
- Identificadores em inglês.

## Limites
Não colocar regra de negócio de BC, adapters de I/O, nem tipos de framework neste crate.

## Skills aplicáveis
`config-shared-core-rs`, `core-value-object-rs`, `core-entity-rs`, `test-unit-rs`.
