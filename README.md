# Portfolio Hub EskCti (`portfolio-base`)

Monorepo **Rust full-stack** (monólito modular, um módulo por Bounded Context) que é ao mesmo tempo **produto, vitrine e base reutilizável**: catálogo de projetos/equipes/tecnologias, vitrine de 20 ideias de produto/serviço e ponte para modernização **Totvs Protheus** (`crates/mock-protheus`).

**Problema que ele resolve:** mostrar — com código rodando, não só texto — como modernizar legado e construir produto novo com DDD e arquitetura limpa/hexagonal, usando agentes de IA com padrão.
**O que já roda:** bootstrap/CI/Docker, Identity (Argon2/JWT, RBAC), Catalog (projetos, equipes, tecnologias, dashboard de saúde), Showcase (vitrine das ideias), web Leptos SSR e mobile Dioxus.
**Método:** skills e agentes em [skills-ddd-clean-arch-hex](https://github.com/EskCti/skills-ddd-clean-arch-hex), incluindo a trilha de modernização Protheus/ADVPL/TLPP; análise antes de código e backlog aprovado antes de implementar.

Stack: Rust · Axum · Leptos · Dioxus · SQLx/Postgres · Docker · OpenSpec

## Para que serve

- **Vitrine técnica:** ideias, projetos e a trilha Protheus conectados a provas executáveis.
- **Base de projeto novo:** estrutura domain/application/infra, agentes por papel e padrões de testes/CI para começar sem reinventar.
- **Laboratório de MVP:** módulo novo entra no monólito reaproveitando Identity/Catalog (próximo: precificador/auditor Mercado Livre — ver `docs/planning/plano-complemento-portfolio-hub.md`).

## Como usar

1. Clone e suba o ambiente com Docker Compose (ver `.env.example`).
2. Atualize os submódulos (skills) com `git submodule update --init --recursive`.
3. Planejamento e modelagem vivem em `docs/planning/` e `docs/modeling/`; o backlog canônico é `docs/planning/portfolio-base/backlog.md`.

## Ambiente e comandos

Pré-requisitos: Rust stable, `cargo-leptos`, Node/npm, Docker + Docker Compose. Para o mobile, Android Studio/SDK/NDK e Dioxus CLI 0.7.10.

```bash
cp .env.example .env   # ajuste segredos/URLs se necessário
npm install
```

### Docker

Infraestrutura de desenvolvimento (Postgres, Redis e mock Protheus):

```bash
docker compose up -d postgres redis
docker compose --profile dev up -d mock-protheus
docker compose ps
docker compose --profile dev down
```

Produção de referência (API Axum + web Leptos + Postgres + Redis):

```bash
POSTGRES_PASSWORD='<senha-forte>' JWT_SECRET='<segredo-forte>' \
  docker compose -f docker-compose.prod.yml up -d --build
docker compose -f docker-compose.prod.yml ps
docker compose -f docker-compose.prod.yml down
```

### Backend (API Axum — `:4000`)

Com Postgres e Redis de pé:

```bash
cargo run -p api
curl http://localhost:4000/health
# Swagger/OpenAPI: http://localhost:4000/docs
# Métricas:        http://localhost:4000/metrics
```

As migrations são embutidas e rodam no boot; `SHOWCASE_SEED_ON_BOOT=1` (default do `.env.example`) aplica o seed idempotente do Showcase.

Testes do backend:

```bash
cargo test -p api
```

### Frontend (Leptos SSR — `:3000`)

Com a API rodando:

```bash
npm run build:css
cargo leptos watch
# abra http://127.0.0.1:3000
```

Durante o desenvolvimento, para recompilar o Tailwind automaticamente em outro terminal:

```bash
npm run watch:css
```

Build completo do web:

```bash
cargo leptos build
```

### Mobile (Dioxus + Android Emulator no BigLinux)

Setup único (Android SDK/NDK/CMake + targets Rust + Dioxus CLI 0.7.10):

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
cargo install dioxus-cli --version 0.7.10 --locked

export ANDROID_HOME="$HOME/Android/Sdk"
export JAVA_HOME="/opt/android-studio/jbr" # Java 17 do Android Studio
export PATH="$HOME/.cargo/bin:$JAVA_HOME/bin:$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/emulator:$ANDROID_HOME/platform-tools:$PATH"
export NDK_HOME="$ANDROID_HOME/ndk/25.2.9519653"
export ANDROID_NDK_HOME="$NDK_HOME"

sdkmanager "ndk;25.2.9519653" "cmake;3.22.1"
```

Adicione os `export` acima ao `~/.zshrc` e recarregue com `source ~/.zshrc` (ou abra um terminal novo). Confira o ambiente:

```bash
command -v emulator
emulator -list-avds
dx doctor
```

Suba API + emulador e execute o app:

```bash
# Terminal 1 (API)
cargo run -p api

# Terminal 2 (emulador Android; use uma AVD listada acima)
emulator -avd Pixel_3a_API_34 -netdelay none -netspeed full
adb wait-for-device

# Terminal 3 (app mobile)
cd crates/mobile-dioxus
DUX_API_BASE_URL=http://10.0.2.2:4000 \
  dx serve --platform android --features mobile
```

Observações:
- `10.0.2.2` é o alias do host visto pelo emulador Android; a API precisa estar em `0.0.0.0:4000` (default).
- `DUX_API_BASE_URL` é lido em tempo de compilação; exporte antes de `dx serve`.
- O `dx serve` também pode iniciar a AVD automaticamente se nenhuma estiver rodando.
- Se `emulator: command not found`, execute `source ~/.zshrc` ou use `"$HOME/Android/Sdk/emulator/emulator" -avd Pixel_3a_API_34 -netdelay none -netspeed full`.
- O `Dioxus.toml` exige a seção `[web.resource.dev]` (mesmo vazia) para o Dioxus CLI 0.7.

Atalho desktop (sem emulador, WebView nativa do Linux):

```bash
DUX_API_BASE_URL=http://localhost:4000 cargo run -p mobile-dioxus --features desktop
```

Testes do mobile:

```bash
cargo test -p mobile-dioxus
cargo test -p mobile-dioxus --test e2e_flows
bash scripts/check-mobile-boundaries.sh
```

### Qualidade (workspace)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

> Modernização de legado é o meu trabalho: Protheus/ADVPL/TLPP e sistemas PHP/Java/C# para arquitetura limpa com DDD, usando agentes de IA com padrão.
