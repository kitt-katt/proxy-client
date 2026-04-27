# Архитектура

## Обзор

```
┌─────────────────────────────────────────────────────────┐
│                  Приложение Tauri                        │
│                                                         │
│  ┌──────────────┐    IPC (команды/события)    ┌───────┐ │
│  │ React + TS   │ ◄──────────────────────────► │ Rust  │ │
│  │   Фронтенд   │                             │ Shell │ │
│  └──────────────┘                             └───┬───┘ │
│                                                   │     │
└───────────────────────────────────────────────────┼─────┘
                                                    │
                                         ┌──────────▼──────────┐
                                         │  proxy-client-core  │
                                         │   (Rust-библиотека) │
                                         │                     │
                                         │  ┌───────────────┐  │
                                         │  │ singbox/      │  │
                                         │  │  manager.rs   │  │
                                         │  │  config_gen   │  │
                                         │  │  health.rs    │  │
                                         │  └───────┬───────┘  │
                                         │          │          │
                                         │  ┌───────▼───────┐  │
                                         │  │   sing-box    │  │
                                         │  │   (процесс)   │  │
                                         │  └───────────────┘  │
                                         │                     │
                                         │  ┌───────────────┐  │
                                         │  │  server/      │  │
                                         │  │  DomainPool   │  │
                                         │  │  client.rs    │  │
                                         │  └───────┬───────┘  │
                                         │          │          │
                                         └──────────┼──────────┘
                                                    │ HTTPS
                                         ┌──────────▼──────────┐
                                         │     Main Server     │
                                         │  (пул доменов,      │
                                         │   авторизация,      │
                                         │   конфиг, правила)  │
                                         └─────────────────────┘
```

## Поток данных: подключение

```
Пользователь нажимает Connect
  → [Фронтенд] connect()
  → [Tauri IPC] commands::proxy::connect
  → [Core] state.status = Connecting
  → [Core] config_gen::generate(routing_mode, proxy_config, rules_dir)
  → [Core] singbox::manager::start(config_json)
    → записывает config.json на диск
    → запускает процесс sing-box
    → стартует watchdog
  → [Core] state.status = Connected
  → [Tauri event] proxy:status → Connected
  → [Фронтенд] обновляет UI
```

## Поток данных: инициализация

```
Запуск приложения
  → [Фронтенд] initialize()
  → [Tauri IPC] commands::server::initialize
  → [Core] DomainPoolClient::new(domain_pool)
  → Попытка domain[0] → POST /v1/auth/init
    → Успех: сохранить token + proxy_config
    → Ошибка: попробовать domain[1], domain[2], ...
    → Все недоступны: использовать кешированный proxy-config.json
  → [Core] updater::apply_updates(manifest, rules_dir)
    → для каждого правила: сравнить версию, скачать+проверить при устаревании
  → [Core] state.proxy_config = response.proxy_config
```

## Ответственности модулей

| Модуль | Ответственность | Ключевое ограничение |
|--------|----------------|----------------------|
| `singbox/config_gen` | Преобразование AppConfig → JSON sing-box | Обязан покрывать все комбинации RoutingMode × Protocol |
| `singbox/manager` | Жизненный цикл процесса + watchdog | `kill_on_drop` гарантирует очистку при выходе из приложения |
| `server/client` | HTTP с переключением доменов | Переходит к следующему домену только при ошибке подключения, не при HTTP 4xx |
| `server/auth` | Аттестация приложения + проверка лицензии | Заглушка работает без сервера — разработка без живого бэкенда |
| `rules/updater` | Скачивание с проверкой SHA-256 | Никогда не перезаписывает файл при несовпадении хэша |
| `platform/*` | Настройка системного DNS | sing-box `auto_route` управляет TUN/маршрутизацией; мы устанавливаем только DNS |
| `state` | Общее мутируемое состояние (Arc<Mutex>) | Блокировка удерживается минимально возможное время |

## Файловая система на диске

```
<data_dir>/          (~/.config/proxy-client на Linux)
├── app.json          AppConfig (режим маршрутизации, пул доменов, DNS и т.д.)
├── proxy-config.json Кеш ProxyConfig (в будущем — зашифровано)
├── auth.json         Кеш токена авторизации
├── sing-box/
│   ├── config.json   Генерируется config_gen при каждом Connect
│   └── rules/
│       ├── custom-direct.json
│       ├── custom-proxy.json
│       ├── geosite-category-gov-ru.srs
│       ├── geosite-ru-blocked.srs
│       ├── geoip-ru-blocked.srs
│       └── *.version  (метки версий для отслеживания обновлений)
└── logs/
    └── app.log
```
