# proxy-client — CLAUDE.md

## Что это за проект

Production-grade desktop приложение для обхода блокировок. Оборачивает **sing-box** в удобный GUI: пользователь нажимает одну кнопку — TUN-туннель поднят, трафик идёт через VLESS/XTLS-Reality (или другие протоколы). Ориентация: понятно домохозяйкам, полезно профессионалам.

Платформы (приоритет): Linux → macOS → Windows.

---

## Технологический стек

| Слой | Технология |
|---|---|
| Ядро (core) | Rust (tokio, serde, reqwest) — отдельный crate, без GUI |
| GUI shell | Tauri v2 |
| Frontend | React 18 + TypeScript + Vite |
| UI компоненты | shadcn/ui + Tailwind CSS |
| State (frontend) | Zustand |
| IPC | Tauri commands (invoke) + events |

---

## Архитектура — быстрая шпаргалка

```
crates/core/          ← Ядро (независимое от GUI Rust-lib)
  singbox/            ← запуск/остановка процесса, watchdog, генерация config.json
  config/             ← AppConfig, ProxyConfig, RoutingMode
  server/             ← DomainPoolClient (перебирает домены), auth stub, updater
  rules/              ← CRUD custom-direct/proxy, скачивание .srs с сервера
  platform/           ← trait PlatformOps (DNS) — impl для linux/macos/windows

src-tauri/            ← Tauri shell (тонкая обёртка над ядром)
  commands/           ← proxy, config, rules, server
  tray.rs             ← system tray
  events.rs           ← push-события в frontend

src/                  ← React frontend
  pages/              ← Home (toggle), Settings (routing mode, server, advanced), Rules
  components/         ← ProxyToggle, StatusBadge, RoutingModeCard, RuleListEditor
  hooks/              ← useProxy, useConfig, useRules
  store/              ← proxyStore, configStore (Zustand)

server-spec/          ← ТОЛЬКО документация: openapi.yaml + Go stub-сервер
sing-box-ref/         ← Референс конфиг (не трогать)
```

---

## Режимы маршрутизации

```rust
pub enum RoutingMode {
    Global,                         // всё через прокси
    SelectiveProxy { .. },          // direct по умолчанию, proxy для заблокированных
    SelectiveDirect { .. },         // proxy по умолчанию, direct для избранных
}
```

Генерация `config.json` для sing-box — `crates/core/src/singbox/config_gen.rs`. Это центральный файл всей логики маршрутизации.

---

## Протоколы (поддерживаются через outbound sing-box)

- `vless+xtls-reality` — основной, лучшая устойчивость к цензуре
- `vless+ws+tls`, `vmess+ws+tls` — CDN-совместимые fallback'и
- `trojan+tls`, `hysteria2`, `tuic-v5`, `shadowsocks`

Протокол задаётся сервером в `ProxyConfig.protocol`.

---

## Инициализация (первый запуск)

```
Клиент → перебирает домены из пула → POST /v1/auth/init
       ← { token, proxy_config, update_manifest }
       → скачивает/обновляет rule-файлы (.srs)
       → сохраняет всё локально
       → готов к работе
```

Домен-пул: список в `app.json`. При недоступности всех доменов — кешированный `proxy-config.json`.

---

## Файловая система пользователя

```
~/.config/proxy-client/          (Linux)
~/Library/Application Support/proxy-client/  (macOS)
%APPDATA%\proxy-client\           (Windows)

├── app.json            ← настройки приложения
├── proxy-config.json   ← кеш конфига от сервера
├── auth.json           ← токен (зашифровано через keyring)
├── sing-box/
│   ├── config.json     ← генерируется при каждом connect
│   └── rules/
│       ├── custom-direct.json
│       ├── custom-proxy.json
│       ├── geoip-ru-blocked.srs
│       ├── geosite-category-gov-ru.srs
│       └── geosite-ru-blocked.srs
└── logs/app.log
```

---

## Команды разработки

```bash
# Собрать ядро и запустить тесты
cargo test -p core
cargo clippy --all -- -D warnings

# Frontend dev
npm run dev          # Vite dev server
npm run typecheck    # tsc --noEmit

# Tauri dev (с hot-reload)
npm run tauri dev

# Сборка релиза
npm run tauri build

# Запустить mock-сервер (для тестирования)
cd server-spec/stub && go run .
```

---

## Соглашения по коду

- **Rust**: ошибки через `thiserror` + единый `AppError` в `crates/core/src/error.rs`. Никаких `.unwrap()` в production-путях.
- **Async**: весь I/O через `tokio`. Блокирующий код в `tokio::task::spawn_blocking`.
- **IPC**: команды Tauri возвращают `Result<T, String>` (строка — сериализованный AppError).
- **Frontend**: компоненты только в `src/components/`. Логика в хуках (`src/hooks/`). Zustand store только для глобального состояния.
- **Комментарии**: только когда WHY неочевиден. Без пояснений WHAT. **Все комментарии в коде — на русском языке.**
- **Документация**: вся ручная документация в `docs/` — на русском языке.

---

## Документация

- **Авто-документация**: публичные API в `crates/core` документируются через `rustdoc` (`///` комментарии). Для frontend: JSDoc на публичных хуках. Генерация: `cargo doc --open`.
- **Ручная документация**: `docs/` директория:
  - `docs/architecture.md` — детальная архитектурная схема
  - `docs/protocols.md` — описание каждого поддерживаемого протокола
  - `docs/server-api.md` — контракт с main-сервером (дублирует openapi.yaml в читаемом виде)
  - `docs/platform-notes.md` — особенности каждой ОС (привилегии, DNS, TUN)

---

## Статус проекта

**Фаза 1** (текущая): Scaffolding — инициализация Cargo workspace, базовые типы данных, структура директорий.

Этапы реализации:
1. ~~Планирование~~ ✓
2. **Scaffolding** ← сейчас
3. Core: sing-box management + config generation
4. Core: server client + rules
5. Platform ops (Linux priority)
6. Tauri commands & events
7. Frontend
8. Server spec & stubs
9. Packaging