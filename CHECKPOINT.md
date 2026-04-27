# Checkpoint — proxy-client

Дата: 2026-04-24  
Проект: `~/Projects/MyProjects/proxy-client`

---

## Что это за проект

Desktop-приложение на Tauri v2 + Rust + React для обхода блокировок. Под капотом — sing-box с TUN-туннелем. Пользователь нажимает одну кнопку — весь трафик идёт через VLESS/XTLS-Reality (или другой протокол). Конфигурация приходит с main-сервера при запуске.

---

## Технологический стек

| Слой | Технология |
|---|---|
| Ядро | Rust (tokio, reqwest, serde) — crate `proxy-client-core` |
| GUI оболочка | Tauri v2 |
| Frontend | React 18 + TypeScript + Vite |
| UI компоненты | shadcn/ui + Tailwind CSS |
| Состояние (frontend) | Zustand |
| IPC | Tauri commands (invoke) + events |
| Туннель | sing-box v1.13.10 (бандлируется в ресурсы Tauri) |

---

## Структура проекта (что создано)

```
proxy-client/
├── Cargo.toml                      ← workspace (core + src-tauri)
├── package.json
├── vite.config.ts
├── tsconfig.json
├── CLAUDE.md                       ← инструкции для Claude
├── README.md                       ← описание для GitHub
│
├── crates/core/                    ← Rust ядро (независимо от GUI)
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── error.rs                ← AppError (thiserror)
│       ├── state.rs                ← AppState (Arc<Mutex<>>)
│       ├── config/
│       │   ├── app_config.rs       ← AppConfig + RoutingMode + GeoSetConfig
│       │   ├── proxy_config.rs     ← ProxyConfig + ProxyProtocol (7 протоколов)
│       │   └── mod.rs              ← load_app_config / save_app_config
│       ├── singbox/
│       │   ├── manager.rs          ← SingBoxManager: start/stop/watchdog
│       │   ├── config_gen.rs       ← генерация config.json (4 unit-теста ✓)
│       │   ├── health.rs
│       │   └── mod.rs
│       ├── server/
│       │   ├── client.rs           ← DomainPoolClient (перебор доменов, http:// + https://)
│       │   ├── auth.rs             ← POST /v1/auth/init + HMAC-SHA256
│       │   ├── updater.rs          ← apply_updates (скачать + проверить SHA256)
│       │   ├── types.rs            ← AuthRequest/Response, UpdateManifest
│       │   └── mod.rs
│       ├── rules/
│       │   ├── manager.rs          ← load/save/ensure_exists/add/remove domain_suffix
│       │   ├── updater.rs          ← download_and_verify (SHA256)
│       │   ├── types.rs            ← CustomRuleSet, GeoRuleSet
│       │   └── mod.rs
│       └── platform/
│           ├── mod.rs              ← trait PlatformOps
│           ├── linux.rs            ← resolvectl / is_elevated (libc::getuid)
│           ├── macos.rs            ← networksetup
│           └── windows.rs          ← netsh
│
├── src-tauri/                      ← Tauri shell
│   ├── Cargo.toml                  ← deps: tauri, proxy-client-core, dirs, serde, tokio
│   ├── tauri.conf.json             ← bundling: sing-box-linux-x64 → "sing-box"
│   ├── capabilities/default.json   ← core:default, shell:allow-execute, shell:allow-kill
│   ├── binaries/
│   │   └── sing-box-linux-x64      ← бинарник sing-box v1.13.10 linux-amd64 (chmod +x)
│   ├── icons/                      ← RGBA PNG иконки (32x32, 128x128, 128x128@2x, .icns, .ico)
│   └── src/
│       ├── main.rs
│       ├── lib.rs                  ← AppContext::data_dir(), setup, manage state
│       ├── events.rs               ← emit_status, emit_update_available, emit_update_progress
│       ├── tray.rs                 ← system tray (Connected/Disconnected/Quit)
│       └── commands/
│           ├── mod.rs
│           ├── proxy.rs            ← connect, disconnect, get_status
│           ├── config.rs           ← get_config, save_config
│           ├── rules.rs            ← get_custom_direct/proxy, add/remove_domain
│           └── server.rs           ← initialize (auth + apply_updates + ensure_exists)
│
├── src/                            ← React frontend
│   ├── main.tsx
│   ├── App.tsx                     ← роутер (Home / Settings / Rules)
│   ├── types.ts
│   ├── lib/
│   │   ├── tauri.ts                ← типизированные invoke-обёртки
│   │   └── utils.ts                ← cn()
│   ├── store/
│   │   ├── proxyStore.ts           ← Zustand: status
│   │   └── configStore.ts          ← Zustand: appConfig
│   ├── hooks/
│   │   ├── useProxy.ts             ← connect/disconnect + listen proxy:status
│   │   ├── useConfig.ts            ← get/save config
│   │   └── useRules.ts             ← get/add/remove custom rules
│   └── pages/
│       ├── Home.tsx                ← главная: кнопка toggle + статус; auto-вызывает initialize()
│       ├── Settings/
│       │   ├── index.tsx           ← табы (Routing / Advanced)
│       │   ├── RoutingMode.tsx     ← 3 карточки режима
│       │   └── Advanced.tsx        ← DNS, стек, логирование
│       └── Rules/
│           ├── index.tsx           ← табы (Direct / Proxy)
│           ├── CustomDirect.tsx    ← редактор direct-листа
│           └── CustomProxy.tsx     ← редактор proxy-листа
│
├── server-spec/stub/               ← Go mock-сервер для разработки
│   ├── main.go                     ← ListenAndServe :8080
│   ├── handlers.go                 ← POST /v1/auth/init → hardcoded response
│   └── go.mod                      ← module stub, go 1.22
│
└── docs/                           ← ручная документация (на русском)
    ├── architecture.md
    ├── protocols.md
    ├── server-api.md
    └── platform-notes.md
```

---

## Пользовательские данные (рантайм)

Данные приложения хранятся в `~/.local/share/proxy-client/` (Linux).

```
~/.local/share/proxy-client/
├── app.json             ← настройки (создать вручную для dev, см. ниже)
└── sing-box/
    ├── config.json      ← генерируется при connect
    └── rules/
        ├── custom-direct.json   ← создаётся при initialize (пустой)
        ├── custom-proxy.json    ← создаётся при initialize (пустой)
        └── *.srs                ← geo-файлы (скачиваются с сервера, пока отсутствуют)
```

**Тестовый `app.json` для разработки** (`~/.local/share/proxy-client/app.json`):
```json
{
  "routing_mode": {
    "type": "selective_proxy",
    "use_geo_blocked": false,
    "use_custom_proxy": true
  },
  "domain_pool": ["http://localhost:8080"],
  "dns_server": "8.8.8.8",
  "tun_stack": "system",
  "log_level": "info",
  "geo_sets": {
    "use_geoip_ru_blocked": false,
    "use_geosite_ru_blocked": false,
    "use_geosite_gov_ru": false
  }
}
```
> Geo-наборы выключены, потому что `.srs` файлы ещё не скачиваются.

---

## Выполненные этапы

### ✅ Этап 1 — Scaffolding

- Инициализирован Cargo workspace (`proxy-client-core` + `src-tauri`)
- Настроен Vite + React 18 + TypeScript + Tauri v2
- Определены все типы данных: `AppConfig`, `ProxyConfig`, `RoutingMode`, `AppError`, `CustomRuleSet`, `GeoRuleSet`, `AuthRequest/Response`, `UpdateManifest`
- Настроены shadcn/ui компоненты + Tailwind CSS (тёмная тема)

### ✅ Этап 2 — Core: sing-box management

- `singbox/manager.rs` — запуск/остановка процесса sing-box, watchdog (перезапуск при падении)
- `singbox/config_gen.rs` — генерация `config.json` для sing-box из `AppConfig` + `ProxyConfig`:
  - Все 7 протоколов: `vless+xtls-reality`, `vless+ws+tls`, `vmess+ws+tls`, `trojan+tls`, `hysteria2`, `tuic-v5`, `shadowsocks`
  - Все режимы маршрутизации: `Global`, `SelectiveProxy`, `SelectiveDirect`
  - TUN inbound с `auto_route`
  - Условное включение geo rule-sets
- **4 unit-теста** в `config_gen.rs` — проходят

### ✅ Этап 3 — Core: server client + rules

- `server/client.rs` — `DomainPoolClient`: round-robin перебор доменов, fallback при ошибке, поддержка явного `http://` (для dev) и `https://`
- `server/auth.rs` — `POST /v1/auth/init` с HMAC-SHA256 (`{app_id}:{version}:{timestamp}`)
- `server/updater.rs` — `apply_updates`: скачивание rule-файлов, проверка SHA256, версионирование
- `rules/manager.rs` — CRUD custom правил, `ensure_exists` (создаёт пустой файл)
- `rules/updater.rs` — `download_and_verify`

### ✅ Этап 4 — Platform ops (скелет)

- `platform/mod.rs` — trait `PlatformOps` (is_elevated, request_elevation, set_dns, restore_dns)
- `platform/linux.rs` — `resolvectl` для DNS, `libc::getuid()` для проверки прав
- `platform/macos.rs` — `networksetup -setdnsservers`
- `platform/windows.rs` — `netsh interface ip set dns`
- **Статус**: скелет готов, но не интегрирован в `connect` команду (TUN управляется sing-box)

### ✅ Этап 5 — Tauri commands & events

Все команды реализованы:
- `proxy::connect` — генерирует config.json, запускает sing-box, эмитит `proxy:status`
- `proxy::disconnect` — останавливает sing-box
- `proxy::get_status`
- `config::get_config` / `save_config`
- `rules::get_custom_direct` / `get_custom_proxy` / `add_direct_domain` / `add_proxy_domain` / `remove_direct_domain` / `remove_proxy_domain`
- `server::initialize` — auth + apply_updates + ensure_exists для custom-*.json

Events: `proxy:status`, `update:available`, `update:progress` (в events.rs)  
System tray: Connected/Disconnected иконки, меню Connect/Disconnect/Quit

### ✅ Этап 6 — Frontend (базовый)

Все страницы реализованы:
- `Home.tsx` — кнопка toggle + статус (Connected/Connecting.../Disconnected/Error); auto-вызов `initialize()` при монтировании
- `Settings/RoutingMode.tsx` — 3 карточки режима с радио-выбором
- `Settings/Advanced.tsx` — DNS, TUN stack, log level
- `Rules/CustomDirect.tsx` + `CustomProxy.tsx` — редакторы списков доменов

Hooks: `useProxy`, `useConfig`, `useRules`  
Stores: `proxyStore` (Zustand), `configStore` (Zustand)

### ✅ Переводы и документация

- Все комментарии в коде — на русском языке
- `docs/architecture.md`, `docs/protocols.md`, `docs/server-api.md`, `docs/platform-notes.md` — на русском
- `README.md` — описание для GitHub

### ✅ Инфраструктура сборки

- `src-tauri/binaries/sing-box-linux-x64` — sing-box v1.13.10 linux-amd64 (скачан с GitHub releases, `chmod +x`)
- `src-tauri/icons/` — RGBA PNG иконки (требование Tauri — color type 6)
- `tauri.conf.json` — бандлинг: `binaries/sing-box-linux-x64` → `"sing-box"` в resource dir
- `capabilities/default.json` — разрешения: `core:default`, `shell:allow-execute`, `shell:allow-kill`
- `server-spec/stub/go.mod` — инициализирован (`go mod init stub`)

---

## Текущий статус запуска

Приложение **запускается и рендерится** на Linux (Wayland + XWayland).

**Команда запуска в dev-режиме:**
```bash
# В одном терминале — mock-сервер:
cd server-spec/stub && go run . &

# В другом терминале — само приложение:
WEBKIT_DISABLE_COMPOSITING_MODE=1 GDK_BACKEND=x11 DISPLAY=:1 npm run tauri:dev
```

> `WEBKIT_DISABLE_COMPOSITING_MODE=1` — отключает GPU-композитинг WebKit (необходимо если GBM/DRM недоступен)  
> `GDK_BACKEND=x11 DISPLAY=:1` — принудительный X11 вместо нативного Wayland

**Проверено:**
- Приложение открывается, рендерится (тёмная тема, боковая навигация)
- `initialize()` вызывается автоматически при открытии главной страницы
- Stub-сервер возвращает `proxy_config` и пустой `update_manifest`
- `custom-direct.json` и `custom-proxy.json` создаются автоматически после initialize
- sing-box binary доступен в resource_dir

**Не проверено:**
- Полный цикл Connect → sing-box запущен (требует TUN/CAP_NET_ADMIN, т.е. `sudo`)
- Страницы Settings и Rules в браузере (навигация работает, но взаимодействие не тестировалось)

---

## Следующие шаги

### 🔲 A. Тест connect flow с правами

sing-box требует `CAP_NET_ADMIN` для создания TUN-интерфейса. Варианты:

```bash
# Вариант 1: через sudo (грубо, но быстро для теста)
sudo WEBKIT_DISABLE_COMPOSITING_MODE=1 GDK_BACKEND=x11 DISPLAY=:1 npm run tauri:dev

# Вариант 2: выдать capabilities бинарнику
sudo setcap 'cap_net_admin+ep' ./target/debug/proxy-client
```

Ожидаемый результат: кнопка Connect → статус "Connecting..." → "Connected", в логах "sing-box started".

### 🔲 B. Загрузка geo .srs файлов

Сейчас geo-наборы отключены в тестовом `app.json`. Нужно:
1. Добавить в stub-сервер (`handlers.go`) возврат манифеста с реальными URL для `.srs` файлов
2. Или: скачать файлы вручную в `~/.local/share/proxy-client/sing-box/rules/`:
   - `geosite-category-gov-ru.srs` — из [SagerNet/sing-geosite releases](https://github.com/SagerNet/sing-geosite/releases)
   - `geosite-ru-blocked.srs`
   - `geoip-ru-blocked.srs` — из [SagerNet/sing-geoip releases](https://github.com/SagerNet/sing-geoip/releases)
3. Включить geo в `app.json`: `"use_geoip_ru_blocked": true` и т.д.

### 🔲 C. Настройки: сохранение и перезагрузка

- Проверить страницу Settings: переключение режима маршрутизации, изменение DNS
- Убедиться, что `save_config` сохраняет в `app.json` и при следующем запуске всё читается

### 🔲 D. Правила: редактирование custom-direct/proxy

- Проверить страницу Rules: добавить домен → убедиться что записывается в `custom-direct.json`
- Убедиться что при reconnect новые правила применяются (sing-box перезапускается с новым config.json)

### 🔲 E. Onboarding-экран (первый запуск)

Сейчас: если `app.json` отсутствует или `domain_pool` пуст — `initialize()` упадёт с "domain pool is empty".  
Нужно: экран приветствия, где пользователь вводит URL сервера (или license key).  
Файлы для создания: `src/pages/Onboarding.tsx`, логика в `App.tsx` (проверка `domain_pool.length === 0`).

### 🔲 F. Server spec — stub улучшения

- Добавить логирование запросов в stub (`log.Printf("POST /v1/auth/init from %s", r.RemoteAddr)`)
- Добавить эндпоинт для скачивания `.srs` файлов (возвращать реальные файлы из `stub/data/`)
- Добавить mock для `GET /v1/updates/manifest`

### 🔲 G. Packaging (Этап 8)

- Добавить бинарники под другие платформы: `sing-box-macos-arm64`, `sing-box-macos-x64`, `sing-box-windows-x64.exe`
- Настроить Tauri bundler targets: AppImage + deb (Linux), dmg (macOS), msi (Windows)
- Auto-updater через Tauri updater plugin

---

## Известные баги / ограничения

| Проблема | Статус | Заметки |
|---|---|---|
| TUN требует root | Не решено | В продакшне: pkg ставит capabilities или просит sudo при первом запуске |
| Geo .srs файлы не скачиваются | Не решено | Stub возвращает пустой `rules: []` в манифесте |
| Onboarding отсутствует | Не решено | При пустом domain_pool initialize падает с ошибкой |
| xdotool не кликает в WebKit | Dev-ограничение | Только в автоматизированном тестировании; вручную кнопки работают |
| Platform ops не интегрированы | Не критично | DNS меняет sing-box через auto_route; ручной вызов PlatformOps не нужен для базового TUN |

---

## Команды разработки

```bash
# Проверка компиляции
cargo check --workspace

# Тесты ядра (4 теста, все проходят)
cargo test -p proxy-client-core

# Линтер
cargo clippy --all -- -D warnings

# TypeScript проверка типов
npm run typecheck

# Frontend dev server (без Tauri)
npm run dev

# Запуск stub-сервера
cd server-spec/stub && go run .

# Запуск Tauri dev (требует запущенного X11 на :1)
WEBKIT_DISABLE_COMPOSITING_MODE=1 GDK_BACKEND=x11 DISPLAY=:1 npm run tauri:dev

# Сборка релиза
npm run tauri build
```

---

## Окружение разработки

- ОС: Linux (Manjaro, kernel 6.12)
- Rust: 1.77+
- Node: (через npm)
- Go: 1.22+ (для stub)
- Tauri CLI: v2 (через npm)
- sing-box: v1.13.10 linux-amd64 (бандлируется)
- Дисплей: Wayland + XWayland (DISPLAY=:1)
