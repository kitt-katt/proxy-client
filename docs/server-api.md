# API Main-сервера

Main-сервер **не реализован** в этом репозитории.
Машиночитаемая спецификация — `server-spec/openapi.yaml`.
Go mock-сервер для разработки — `server-spec/stub/`.

## Пул доменов

Клиент хранит список доменов в `app.json → domain_pool`. При каждом запросе перебирает их по порядку, переходя к следующему при ошибках подключения. Сервер может вернуть новый пул доменов через `UpdateManifest.domain_pool`.

Начальный пул доменов вшивается в клиент на этапе сборки.

## Аутентификация

### POST /v1/auth/init

Вызывается при первом запуске и при истечении auth-токена.

**Запрос:**
```json
{
  "app_id": "uuid-стабильный-per-install",
  "app_version": "0.1.0",
  "app_hmac": "hex(sha256(app_id:version:timestamp:SECRET))",
  "timestamp": 1700000000,
  "license_key": "XXXX-XXXX-XXXX-XXXX"
}
```

**Ответ:**
```json
{
  "token": "eyJ...",
  "proxy_config": {
    "server": "1.2.3.4",
    "port": 443,
    "protocol": {
      "type": "vless-xtls-reality",
      "uuid": "...",
      "flow": "xtls-rprx-vision",
      "server_name": "www.microsoft.com",
      "public_key": "...",
      "short_id": "...",
      "fingerprint": "chrome"
    }
  },
  "update_manifest": {
    "config_version": "2024-01-01",
    "rules": [
      {
        "name": "geoip-ru-blocked.srs",
        "version": "2024-01-01",
        "url": "https://domain/rules/geoip-ru-blocked.srs",
        "sha256": "abc123..."
      }
    ],
    "domain_pool": ["new-domain1.com", "new-domain2.net"]
  }
}
```

**Требования к безопасности (серверная сторона):**
- Проверить `app_hmac` — защищает от доступа неофициальных клиентов к API
- Проверить, что `timestamp` в пределах ±5 мин (защита от replay-атак)
- Проверить валидность лицензии (`license_key`)
- Rate-limiting по `app_id`

## Обновления

### GET /v1/updates/rules/{name}

Скачивает файл правил. Клиент проверяет SHA-256 перед записью на диск.
Ответ: бинарный или JSON-файл.

## Ответы об ошибках

Все ошибки возвращают:
```json
{ "error": "читаемое сообщение", "code": "КОД_ОШИБКИ" }
```

Коды ошибок: `AUTH_INVALID`, `LICENSE_EXPIRED`, `LICENSE_INVALID`, `RATE_LIMITED`, `NOT_FOUND`
