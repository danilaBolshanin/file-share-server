# file-share-server

Сервер защищённого обмена файлами на **Rust**, **Axum 0.8**, **SQLx 0.9** и **PostgreSQL 18**.

При загрузке каждый файл шифруется одноразовым ключом **AES-256-GCM**, а сам ключ оборачивается публичным ключом получателя по схеме **RSA-OAEP (SHA-256)**. Доступ к скачиванию защищён авторизацией пользователя, отдельным паролем на ссылку (**Argon2**) и сроком действия (`expiration_date`) с автоматической фоновой очисткой.

## Архитектура

Проект разделён на слои с однонаправленными зависимостями:

```text
src/
├── main.rs            # точка входа, пул БД, CORS, cron-очистка, graceful shutdown
├── config.rs          # стартовый Config и RuntimeConfig (секреты скрыты в Debug)
├── router.rs          # сборка маршрутов под /api
├── extractors.rs      # AuthUser (FromRequestParts: cookie `token` или Bearer JWT)
├── dtos.rs            # DTO запросов/ответов и валидация (validator)
├── error.rs           # ErrorMessage и HttpError (детали 5xx не утекают клиенту)
├── handlers/          # тонкие HTTP-хендлеры (auth, users, file, file_list)
├── service/           # бизнес-логика и вынос CPU-задач в tokio::task::spawn_blocking
├── domain/            # чистые доменные структуры без зависимостей от axum/sqlx
├── repo/              # SQL-запросы (sqlx::query! / query_as!) и транзакции
└── utils/             # криптография (AES-256-GCM, RSA-OAEP), Argon2, JWT
```

## Безопасность и модель угроз

* **Гибридное шифрование:** случайный 256-битный ключ и 12-байтовый `nonce` на каждый файл (`AES-256-GCM`), обёртка ключа через `RSA-OAEP` (`SHA-256`).
* **Хранение ключей:** в текущей версии используется модель server-side escrow — приватные RSA-ключи пользователей сохраняются на сервере (`assets/private_keys/{user_id}.pem` с правами `0600` на Unix), а сервер расшифровывает файл при выдаче. Прямая P2P-доставка без хранения полезной нагрузки на сервере запланирована отдельным режимом доставки.
* **Пароли и токены:** пароли пользователей и пароли ссылок хешируются через Argon2; JWT подписывается `HS256` (`jsonwebtoken` с провайдером `aws_lc_rs`) и передаётся в `HttpOnly` cookie `token` или заголовке `Authorization: Bearer <token>`.
* **Имена файлов:** при сохранении и в заголовке `Content-Disposition` отбрасываются пути, управляющие символы и кавычки.

## Быстрый старт (Docker Compose)

1. Скопируйте `.env.sample` в `.env` и при необходимости поменяйте пароли, порты и `JWT_SECRET_KEY`. Значения с пробелами (например, `POSTGRES_INITDB_ARGS`) держите в двойных кавычках.
2. Поднимите PostgreSQL 18, одноразовый контейнер миграций и сервер:

```bash
docker compose up -d --build
```

Порядок запуска задан через условия готовности: `postgres` (`service_healthy`) → `migrator` (`service_completed_successfully`) → `server`.

## Переменные окружения

| Переменная | Назначение | Пример |
|---|---|---|
| `POSTGRES_DB` | Имя базы данных PostgreSQL | `file-share` |
| `POSTGRES_USER` | Пользователь PostgreSQL | `postgres` |
| `POSTGRES_PASSWORD` | Пароль пользователя PostgreSQL | `secret` |
| `POSTGRES_PORT` | Внешний порт PostgreSQL на хосте | `5434` |
| `DATABASE_URL` | Строка подключения для `sqlx-cli` и локального запуска | `postgres://user:pass@localhost:5434/file-share` |
| `APP_PORT` | Порт HTTP-сервера | `3000` |
| `CORS_ORIGIN` | Разрешённый origin для CORS с `credentials` | `http://localhost:3000` |
| `JWT_SECRET_KEY` | Секрет подписи HS256 JWT | `change-me` |
| `JWT_MAXAGE` | Срок жизни JWT и cookie в секундах | `3600` |

## API

Все маршруты смонтированы под префиксом `/api`:

* `POST /api/auth/register` — регистрация пользователя и генерация пары RSA-ключей
* `POST /api/auth/login` — вход, установка `HttpOnly` cookie `token` и возврат токена в JSON
* `GET /api/users/me` — профиль текущего пользователя (`AuthUser`)
* `PUT /api/users/name` — обновление имени (`AuthUser`)
* `PUT /api/users/password` — смена пароля (`AuthUser`)
* `GET /api/users/search-emails?query=...` — поиск получателей с публичным ключом (`AuthUser`)
* `POST /api/file/upload` — `multipart/form-data` (`fileUpload`, `recipient_email`, `password`, `expiration_date` в RFC 3339)
* `POST /api/file/retrieve` — расшифрование и скачивание файла по `shared_id` и `password`
* `GET /api/list/send?page=1&limit=10` — список отправленных файлов
* `GET /api/list/receive?page=1&limit=10` — список входящих ссылок (`file_id` в JSON содержит ID ссылки `shared_links.id`)

## Локальная разработка

```bash
# Проверка типов и линтер
cargo check --message-format=short
cargo clippy --all-targets

# Обновление офлайн-кэша SQLx после изменения запросов или схемы
cargo sqlx prepare

# Работа с миграциями через контейнер migrator
docker compose run --rm -v "\${PWD}/migrations:/tmp/migrations" migrator migrate add -r <name> --source /tmp/migrations
docker compose run --rm migrator
docker compose run --rm migrator migrate info
```
