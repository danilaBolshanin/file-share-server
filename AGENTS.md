# AGENTS.md — file-share-server

Инструкции для разработки и рефакторинга репозитория `file-share-server`.

## Стек и ключевые особенности

- Rust `edition = "2024"`, `axum = "0.8.9"`, `axum-extra = "0.12.7"` (`cookie`), `tokio = "1.55.1"`.
- `sqlx = "0.9.1"` (`postgres`, `chrono`, `uuid`, `tls-native-tls`, `runtime-tokio`) с compile-time макросами `query!` / `query_as!` и закоммиченным офлайн-кэшем `.sqlx/`.
- Криптография: `aes-gcm = "0.11.1"`, `rsa = "0.10.0"`, `argon2 = "0.6.0"`, `jsonwebtoken = "12.0.0"` (`aws_lc_rs`).
- PostgreSQL 18 в Docker Compose; миграции накатывает отдельный контейнер `migrator` (`Dockerfile.migrator`) до старта `server`. В бинарнике сервера фича `sqlx/migrate` не используется.

## Архитектурные границы

Соблюдать направление зависимостей `handlers -> service -> domain -> repo`:

- `src/handlers/` (`auth.rs`, `users.rs`, `file.rs`, `file_list.rs`): только разбор HTTP/multipart/query, вызов `body.validate()`, вызов `service::*` и сборка HTTP-ответа. Без SQL-запросов и криптографии.
- `src/service/` (`auth.rs`, `users.rs`, `files.rs`, `keys.rs`): бизнес-логика, транзакционные сценарии и файловый I/O (`tokio::fs`). Любые CPU-тяжёлые операции (`argon2`, `rsa`, `aes-gcm`) выполнять через `tokio::task::spawn_blocking`.
- `src/domain/` (`user.rs`, `file.rs`): чистые структуры предметной области без импортов `axum` и `sqlx`. Не добавлять `Option<...>` для колонок, помеченных `NOT NULL` в миграциях.
- `src/repo/` (`users.rs`, `files.rs`): функции запросов без обёрток вроде `DBClient`. Одиночные запросы принимают `executor: impl PgExecutor<'e>`, многошаговые операции с транзакцией — `pool: &PgPool`.
- `src/extractors.rs`: авторизация выполняется через экстрактор `AuthUser(pub User)` (`FromRequestParts`), не возвращать middleware с `Extension`.
- `src/config.rs`: стартовые переменные (`database_url`, `port`, `cors_origin`) остаются в `main.rs`; в `AppState` хранятся только `config: Arc<RuntimeConfig>` и `pool: PgPool`. Секреты в `fmt::Debug` маскировать.
- `src/error.rs`: внутренние детали `5xx` логировать на сервере, клиенту отдавать только нейтральное `"Internal server error"`.

## Безопасность и инварианты

- Не использовать `.unwrap()` / `.expect()` на пользовательском вводе, заголовках, multipart-полях и результатах парсинга.
- Поля с хешами паролей (`User.password`, `SharedLink.password`) не сериализовать в ответы API.
- Не коммитить `.env`, `assets/private_keys/`, `target/` и временные файлы от ручных проверок.
- В `.env` и `.env.sample` значения с пробелами оборачивать в двойные кавычки (требование парсера `dotenvy` внутри `sqlx`). Для локального `DATABASE_URL` писать явную строку без `${...}`.
- При будущей интеграции P2P-доставки разделять серверное хранение и прямую передачу явным режимом (`delivery_mode`), не смешивая их в одной ветке шифрования.

## Команды проверки

После любых правок в коде или SQL:

```powershell
cargo check --message-format=short
cargo clippy --all-targets
```

После любых изменений в `sqlx::query!` / `sqlx::query_as!` или `migrations/`:

```powershell
cargo sqlx prepare
```

Сборка `Dockerfile` идёт с `ENV SQLX_OFFLINE=true`, поэтому обновлённые файлы в `.sqlx/` всегда коммитятся вместе с правкой запроса.
