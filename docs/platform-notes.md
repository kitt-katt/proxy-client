# Особенности платформ

## Linux (приоритет)

**Привилегии:** sing-box требует CAP_NET_ADMIN для создания TUN-интерфейсов.
Варианты:
1. Запуск от root (проще всего, не идеально)
2. `setcap cap_net_admin+ep /usr/bin/sing-box` (рекомендуется для разработки)
3. Правило polkit для эскалации прав через `pkexec`

**DNS:** `LinuxPlatform::set_dns` использует `resolvectl dns tun0 <сервер>`.
sing-box с `auto_route: true` автоматически настраивает маршрутизацию через netlink.

**Проверено на:** Arch Linux, Ubuntu 22.04+, Fedora 38+

## macOS

**Привилегии:** Создание TUN требует root или разрешения NetworkExtension.
Для разработки: запуск через `sudo` или привилегированный хелпер.

**DNS:** `MacosPlatform::set_dns` перебирает активные сетевые службы через
`networksetup -listallnetworkservices` и устанавливает DNS на каждой.

**System Extension:** Для распространения через App Store требуется NetworkExtension
вместо TUN — это запланировано на будущее.

## Windows

**Привилегии:** Необходим запуск от Администратора. Должен быть установлен драйвер Wintun
(sing-box бундлит его, или установить отдельно).

**DNS:** `WindowsPlatform::set_dns` использует `netsh interface ip set dns`.

**Wintun:** sing-box на Windows использует драйвер Wintun для TUN.
DLL `wintun.dll` должна находиться в той же директории, что и sing-box.

## Встроенные бинарники sing-box

Бинарники хранятся в `src-tauri/binaries/` и бундлируются Tauri:

| Платформа | Файл |
|----------|------|
| Linux x64 | `sing-box-linux-x64` |
| Linux arm64 | `sing-box-linux-arm64` |
| macOS x64 | `sing-box-macos-x64` |
| macOS arm64 (M1+) | `sing-box-macos-arm64` |
| Windows x64 | `sing-box-windows-x64.exe` |

Скачать с: https://github.com/SagerNet/sing-box/releases
