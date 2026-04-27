# proxy-client

Desktop-приложение для обхода блокировок. Оборачивает [sing-box](https://github.com/SagerNet/sing-box) в минималистичный GUI: одна кнопка — TUN-туннель поднят, весь нужный трафик уходит через прокси.

**Платформы:** Linux · macOS · Windows

---

## Стек

| Слой | Технология |
|---|---|
| Ядро | Rust + tokio — отдельный crate, не зависит от GUI |
| GUI shell | Tauri v2 |
| Frontend | React 18 + TypeScript + Vite |
| UI | shadcn/ui + Tailwind CSS (тёмная тема) |
| State | Zustand |
| IPC | Tauri commands + events |

---

## Архитектура

```
proxy-client/
├── crates/core/          Rust-ядро (lib)
│   ├── singbox/          запуск sing-box, watchdog, генерация config.json
│   ├── config/           AppConfig, ProxyConfig, RoutingMode
│   ├── server/           DomainPoolClient, auth, updater
│   ├── rules/            CRUD custom-правил, скачивание .srs
│   └── platform/         trait PlatformOps → linux / macos / windows
│
├── src-tauri/            Tauri shell
│   ├── commands/         proxy, config, rules, server
│   ├── events.rs         push-события в frontend
│   └── tray.rs           иконка в трее
│
├── src/                  React frontend
│   ├── pages/            Home, Settings, Rules
│   ├── components/       ProxyToggle, StatusBadge, RuleListEditor…
│   ├── hooks/            useProxy, useConfig, useRules
│   └── store/            proxyStore, configStore (Zustand)
│
└── server-spec/          только документация
    ├── openapi.yaml      OpenAPI 3.0 контракт API
    └── stub/             Go mock-сервер для разработки
```

### Как это работает

```
Пользователь → Connect
  → config_gen::generate(RoutingMode, ProxyProtocol, rules_dir)
      → записывает config.json
  → sing-box run -c config.json   (дочерний процесс с watchdog)
      → TUN-интерфейс tun0 (auto_route: true)
      → весь нужный трафик туннелируется
```

При запуске клиент перебирает домены из пула → `POST /v1/auth/init` → получает `proxy_config` + манифест обновлений. При недоступности всех доменов использует кешированный конфиг.

---

## Режимы маршрутизации

| Режим | Поведение |
|---|---|
| **Global** | Весь трафик через прокси |
| **SelectiveProxy** | Direct по умолчанию; прокси для заблокированных + custom-proxy |
| **SelectiveDirect** | Прокси по умолчанию; direct для госсайтов + custom-direct |

Каждый режим использует бинарные geo-наборы `.srs` (geoip, geosite), обновляемые с сервера с проверкой SHA-256.

---

## Протоколы

| Протокол | Применение |
|---|---|
| VLESS + XTLS-Reality | **Основной** — лучшая устойчивость к DPI (РФ, Китай) |
| VLESS/VMess + WS + TLS | CDN-совместимый fallback (Cloudflare и др.) |
| Trojan + TLS | Простой, эффективный |
| Hysteria2 | QUIC/UDP, низкая задержка |
| TUIC v5 | Современный QUIC с мультиплексингом |
| Shadowsocks | Широкая совместимость |

Протокол задаётся сервером в `ProxyConfig.protocol` — клиент поддерживает любой из перечисленных.

---

## Разработка

```bash
# Ядро: тесты и линтер
cargo test -p proxy-client-core
cargo clippy --all -- -D warnings

# Frontend
npm install
npm run typecheck

# Tauri dev (hot-reload)
npm run tauri dev

# Mock-сервер
cd server-spec/stub && go run .
```

**Требования:** Rust 1.78+, Node 20+, Go 1.22+ (только для stub), [системные зависимости Tauri](https://tauri.app/start/prerequisites/).

---

## Документация

| Файл | Содержание |
|---|---|
| [`docs/architecture.md`](docs/architecture.md) | Диаграммы, потоки данных, ответственности модулей |
| [`docs/protocols.md`](docs/protocols.md) | Описание каждого протокола и руководство по выбору |
| [`docs/server-api.md`](docs/server-api.md) | Контракт API main-сервера |
| [`docs/platform-notes.md`](docs/platform-notes.md) | Привилегии, DNS, TUN по каждой ОС |
| [`server-spec/openapi.yaml`](server-spec/openapi.yaml) | OpenAPI 3.0 спецификация |
