<p align="center">
  <img src="assets/icon.svg" width="88" height="88" alt="">
</p>

<h1 align="center">Magic Mapper (RU Fork)</h1>

<p align="center">
  <strong>Переназначение кнопок пульта LG Magic Remote на webOS.</strong><br>
  Полностью русский интерфейс, запуск любых root-скриптов (<code>shell_command</code>), жесты, правила для приложений и интеграция с Home Assistant.
</p>

<p align="center">
  <a href="https://github.com/vlad-sumkin/magic-mapper-webos/releases/latest"><img alt="Последний релиз" src="https://img.shields.io/github/v/release/vlad-sumkin/magic-mapper-webos?label=release&amp;color=e4ff43&amp;labelColor=252b29"></a>
  <a href="https://github.com/vlad-sumkin/magic-mapper-webos/actions/workflows/webos-app.yml"><img alt="Сборка и тесты" src="https://img.shields.io/github/actions/workflow/status/vlad-sumkin/magic-mapper-webos/webos-app.yml?branch=main&amp;label=build&amp;labelColor=252b29"></a>
</p>

<p align="center">
  <a href="#отличия-форка-от-оригинала"><strong>Отличия форка</strong></a> ·
  <a href="#установка-из-homebrew-channel"><strong>Установка</strong></a> ·
  <a href="https://github.com/vlad-sumkin/magic-mapper-webos/releases/latest">IPK</a> ·
  <a href="#запуск-root-скриптов-shell_command">Root-скрипты</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <a href="assets/screenshots/gestures.png"><img src="assets/screenshots/gestures.png" width="32%" alt="Кнопка с отдельными действиями для одиночного, долгого и двойного нажатия"></a>
  <a href="assets/screenshots/action-picker.png"><img src="assets/screenshots/action-picker.png" width="32%" alt="Выбор действия для кнопки пульта"></a>
  <a href="assets/screenshots/app-rules.png"><img src="assets/screenshots/app-rules.png" width="32%" alt="Правила для приложений"></a>
</p>

Magic Mapper работает на **ТВ LG webOS с root-доступом** и **Homebrew Channel** (от имени root).
Приложение написано на Rust и SDL-webOS, не требует Python, а назначенные кнопки продолжают работать после закрытия редактора.

## Отличия форка от оригинала

Этот репозиторий — форк [afonsojramos/magic-mapper-webos](https://github.com/afonsojramos/magic-mapper-webos) со следующими доработками:

1. **Нативный запуск любых root-скриптов (`shell_command`)** — в разделе **«Устройства и автоматизация → Выполнить root-скрипт (shell)»** можно повесить на любую кнопку и жест произвольную команду или скрипт через `/bin/sh -c` от имени `root` с настройкой фонового запуска и таймаута. В оригинале разрешены только заранее ограниченные Luna-методы.
2. **Полная русификация интерфейса ТВ-приложения** — переведены все экраны, статусы, кнопки пульта, каталог действий, предупреждения, подсказки, уведомления и экранная клавиатура через отдельный слой `crates/magic-mapper-ui/src/ru.rs` без поломки тестов и логики ядра.
3. **Собственный репозиторий Homebrew Channel и автосинхронизация** — настроен фид `feed/repo.json`, workflow автоматического слияния релизов с оригиналом (`auto-sync-release.yml`, с автоматическим сохранением русского `README.md` при конфликте) и автосборка IPK-релизов.

## Установка из Homebrew Channel

1. Откройте **Homebrew Channel** (с root-правами) и выберите **Добавить репозиторий**.
2. Укажите адрес:

   ```text
   https://raw.githubusercontent.com/vlad-sumkin/magic-mapper-webos/feed/repo.json
   ```

3. Найдите **Magic Mapper** в списке и установите. Обновления будут приходить из этого же репозитория.
4. Запустите **Magic Mapper** и нажмите **«Настроить маппер»** — он сразу запустится, добавит себя в автозапуск и предложит выбрать первую кнопку.

## Ручная установка IPK

Скачайте последний `*_arm.ipk` со страницы [релизов](https://github.com/vlad-sumkin/magic-mapper-webos/releases/latest) и установите его через **webOS Dev Manager** (пункт **Install app**) или CLI:

```sh
ares-install --device <имя_тв> <package.ipk>
```

При обновлении поверх установленной версии все привязки в `/var/lib/webosbrew/magic-mapper` сохраняются.

## Быстрый старт

1. Нажмите **«Назначить кнопку»** и нажмите нужную кнопку на пульте — приложение покажет её код.
2. Выберите действие: **«Открыть приложение»**, **«Основные»** (отключить кнопку, скопировать другую кнопку, воспроизвести медиа по URL), **«Изображение и экран»**, **«Устройства и автоматизация»** или **«Экспериментальные»**.
3. Сохраните действие и закройте редактор. Чтобы вернуть стандартное поведение, откройте кнопку и выберите **«Вернуть обычное действие»**.

Управление: **Вправо** открывает подменю, **Назад** возвращает на уровень выше, **Влево/Вправо** меняют числовые и списочные значения.

## Запуск root-скриптов (`shell_command`)

Действие выполняется напрямую через `/bin/sh -c` с правами `root`:

| Поле | Описание |
| --- | --- |
| `command` | Команда или путь к исполняемому скрипту на ТВ |
| `background` | Запускать в фоне (`true` по умолчанию), чтобы не блокировать цикл обработки кнопок |
| `timeout` | Таймаут выполнения в секундах (по умолчанию `15`, от `0.5` до `120`) |

Пример привязки в `/var/lib/webosbrew/magic-mapper/mappings.json`:

```json
{
  "...": {
    "function": "shell_command",
    "inputs": {
      "command": "/var/lib/webosbrew/scripts/my-script.sh",
      "background": true,
      "timeout": 30
    }
  }
}
```

## Жесты и правила для приложений

Для каждой кнопки можно настроить **Одно нажатие**, **Долгое нажатие** (удержание > 1 сек) и **Двойное нажатие** (два нажатия за 300 мс), а в разделе **«Правила для приложений»** — разное поведение для конкретных приложений и действие по умолчанию (`"appId": "!"`).

```json
{
  "red": {
    "short": { "function": "show_display_info" },
    "long": "disabled",
    "double": { "function": "screen_off", "appId": "com.ecklf.luma" }
  }
}
```

## Home Assistant и Luna-сервисы

- **Home Assistant**: выберите **«Устройства и автоматизация → Home Assistant»**, укажите ID вебхука после `/api/webhook/` и нажмите **«Проверить действие»** для теста без сохранения.
- **Luna-сервис**: доступны безопасные вызовы `turnOnScreen`, `turnOffScreen`, `createToast`, `setVolume`, `setMute`, `volumeUp`, `volumeDown`, `setSystemSettings` (подсветка OLED), а также `disable` / `enable` уведомлений (`com.webos.notification`).

## Резервная копия, конфликты и диагностика

- **Резервная копия**: **«Настройки → Резервная копия»** экспортирует и импортирует `/var/lib/webosbrew/magic-mapper/mappings.json`. Файл может содержать приватные URL вебхуков и команды скриптов — храните его в безопасном месте.
- **Конфликты автозапуска**: **«Настройки → Автозапуск и конфликты»** находит скрипты `LG Input Hook`, Python Magic Mapper и Luma, позволяет аккуратно переместить их в резервную папку или вернуть обратно. После смены маппера полностью перезагрузите ТВ.
- **Журнал и отладка**: **«Настройки → Показать журнал»** отображает последние события. На ТВ также доступны команды `./mapperctl debug apps`, `./mapperctl debug actions` (60 сек) и `./mapperctl debug off` в каталоге `/media/developer/apps/usr/palm/applications/com.github.afonsojramos.magicmapper/runtime`.
- **Удаление**: **«Настройки → Удалить Magic Mapper»** останавливает службу, удаляет приложение и хук автозапуска.

## Разработка и сборка

Установите Rust (в репозитории зафиксирован `1.93.0`), `libsdl2-dev`, `pkg-config`, `curl`, `tar` и [mbx](https://mr-boxington.jdx.dev/) 2.x (можно через `mise install`):

```sh
rustup target add armv7-unknown-linux-gnueabi
mbx xtask sdk
mbx xtask check
xvfb-run -a mbx xtask test-native
mbx xtask package
```

Собранный IPK, манифест и `repo.json` появятся в каталоге `dist/`.

## Благодарности и лицензия

- Оригинальное приложение: [afonsojramos/magic-mapper-webos](https://github.com/afonsojramos/magic-mapper-webos) (основано на правилах [Andy Fraley’s Magic Mapper](https://github.com/andrewfraley/magic_mapper) 1.3.0).
- Лицензия: [MIT License](LICENSE). Подробности о сторонних компонентах — в [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
