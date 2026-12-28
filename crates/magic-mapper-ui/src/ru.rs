use std::borrow::Cow;

pub fn buttons_changed(count: usize) -> String {
    let (m10, m100) = (count % 10, count % 100);
    let noun = if m10 == 1 && m100 != 11 {
        "кнопка изменена"
    } else if (2..=4).contains(&m10) && !(12..=14).contains(&m100) {
        "кнопки изменены"
    } else {
        "кнопок изменено"
    };
    format!("{count} {noun}")
}

fn custom_actions(count: usize) -> String {
    let (m10, m100) = (count % 10, count % 100);
    let noun = if m10 == 1 && m100 != 11 {
        "действие"
    } else if (2..=4).contains(&m10) && !(12..=14).contains(&m100) {
        "действия"
    } else {
        "действий"
    };
    format!("{count} {noun}")
}

pub fn keyboard_key(key: &str) -> &str {
    match key {
        "Space" => "Пробел",
        "New line" => "Перенос",
        "Delete" => "Удалить",
        "Done" => "Готово",
        other => other,
    }
}

pub fn tr(s: &str) -> &str {
    match s {
        // Common UI, home, settings, buttons
        "Magic Mapper" => "Magic Mapper",
        "Remote buttons" => "Кнопки пульта",
        "Settings" => "Настройки",
        "SETTINGS" => "НАСТРОЙКИ",
        "MAGIC MAPPER" => "МАППЕР ПУЛЬТА",
        "MAGIC REMOTE" => "ПУЛЬТ MAGIC REMOTE",
        "STARTUP" => "АВТОЗАПУСК",
        "REMOTE" => "ПУЛЬТ",
        "MAPPER" => "МАППЕР",
        "MAINTENANCE" => "ОБСЛУЖИВАНИЕ",
        "Retry" => "Повторить",
        "Review startup" => "Проверить автозапуск",
        "Set up mapper" => "Настроить маппер",
        "Check again" => "Проверить снова",
        "Start mapper" => "Запустить маппер",
        "Stop mapper" => "Остановить маппер",
        "Add button" => "Добавить кнопку",
        "Map Button" => "Назначить кнопку",
        "Done" => "Готово",
        "Cancel" => "Отмена",
        "Confirm" => "Подтвердить",
        "Save action" => "Сохранить действие",
        "Test action" => "Проверить действие",
        "Try it once without saving." => "Выполнить один раз без сохранения.",
        "Run test?" => "Запустить проверку?",
        "Run test" => "Запустить",
        "This runs the action now. It can change TV settings or control other devices. Your mapping stays unchanged." => {
            "Действие выполнится прямо сейчас. Оно может изменить настройки ТВ или управлять другими устройствами. Привязка останется прежней."
        }
        "View recent log" => "Показать журнал",
        "Uninstall Magic Mapper" => "Удалить Magic Mapper",
        "Uninstall Magic Mapper?" => "Удалить Magic Mapper?",
        "Mappings are deleted when the last compatible app is removed." => {
            "Привязки удаляются при удалении последнего совместимого приложения."
        }
        "Run as root and check for removal at startup." => {
            "Запуск от root и проверка удаления при старте ТВ."
        }
        "Import existing mappings and start at boot." => {
            "Импортировать текущие привязки и запускать при старте."
        }
        "Magic Remote pointer" => "Указатель Magic Remote",
        "On" => "Вкл.",
        "Off" => "Выкл.",
        "Blocked across the TV" => "Отключён по всему ТВ",
        "Allowed across the TV" => "Включён по всему ТВ",
        "Disable the pointer?" => "Отключить указатель?",
        "Enable the pointer?" => "Включить указатель?",
        "This applies across the TV. You can still navigate with the arrow buttons." => {
            "Настройка действует по всему ТВ. Стрелки пульта продолжат работать."
        }
        "Disable pointer" => "Отключить указатель",
        "Enable pointer" => "Включить указатель",
        "Choose a button by name" => "Выбрать кнопку по названию",
        "Includes Back and alternate buttons" => "Включая «Назад» и альтернативные кнопки",
        "Backup and restore" => "Резервная копия",
        "Save or restore your remote settings." => "Сохранить или восстановить настройки пульта.",
        "The mapper runs locally on this TV." => "Маппер работает локально на этом ТВ.",
        _ => tr_part2(s),
    }
}

fn tr_part2(s: &str) -> &str {
    match s {
        // Backup & Home Assistant
        "Mapping backup" => "Резервная копия",
        "Use mappings.json in the mapper's data folder. This file may contain private webhook URLs. Restore only a file you trust." => {
            "Используется mappings.json из папки данных маппера. В файле могут быть приватные URL вебхуков."
        }
        "Export mappings" => "Экспортировать привязки",
        "Overwrite the backup with the current mappings." => {
            "Перезаписать копию текущими привязками."
        }
        "Import mappings" => "Импортировать привязки",
        "Replace all mappings from the backup. Keep TV settings." => {
            "Заменить все привязки из файла. Настройки ТВ сохранятся."
        }
        "Saved mappings.json" => "Сохранено в mappings.json",
        "Mappings changed. Review them before importing." => {
            "Привязки изменились. Проверьте их перед импортом."
        }
        "Mappings imported" => "Привязки импортированы",
        "Home Assistant" => "Home Assistant",
        "Send a POST request to a webhook." => "Отправить POST-запрос на вебхук.",
        "Add your webhook ID to the URL. Adjust the server address if needed. The TV stores the URL in plain text." => {
            "Добавьте ID вебхука в URL и при необходимости измените адрес сервера. URL хранится в открытом виде."
        }
        "Add your webhook ID after /api/webhook/ in the URL." => {
            "Добавьте ID вебхука после /api/webhook/ в URL."
        }

        // Startup & conflicts
        "Startup" => "Автозапуск",
        "Startup and conflicts" => "Автозапуск и конфликты",
        "Other mapper detected · Open Settings to review startup" => {
            "Найден другой маппер · Откройте «Настройки» для проверки"
        }
        "Mapper check unavailable · Try again in Settings" => {
            "Проверка мапперов недоступна · Повторите в «Настройках»"
        }
        "Check unavailable. Try again." => "Проверка недоступна. Повторите позже.",
        "Review startup and session details" => "Проверить автозапуск и активные службы",
        "Restore a disabled startup script" => "Восстановить отключённый скрипт автозапуска",
        "Manage startup · No other mappers detected" => {
            "Управление автозапуском · Конфликтов не найдено"
        }
        "No other mappers detected" => "Другие мапперы не найдены",
        "No other mappers detected." => "Другие мапперы не найдены.",
        "Could not check other mappers. Try again." => {
            "Не удалось проверить другие мапперы. Повторите."
        }
        "A script is backed up. Restore it to switch back." => {
            "Скрипт сохранён в копии. Восстановите его для возврата."
        }
        "Review each script before changing it. Restart the TV after switching mappers." => {
            "Проверьте каждый скрипт перед изменением. Перезагрузите ТВ после смены маппера."
        }
        "Disable Magic Mapper?" => "Отключить Magic Mapper?",
        "Stop the mapper and keep your mappings. Only the uninstall check will run at startup." => {
            "Остановить маппер с сохранением привязок. При старте останется только проверка удаления."
        }
        "Disable at startup?" => "Убрать из автозапуска?",
        "Move this script to a private backup. Fully restart the TV to stop the other mapper." => {
            "Переместить скрипт в копию. Полностью перезагрузите ТВ, чтобы остановить другой маппер."
        }
        "Restore at startup?" => "Вернуть в автозапуск?",
        "Return this script to startup. Fully restart the TV to run it." => {
            "Вернуть скрипт в автозапуск. Полностью перезагрузите ТВ для запуска."
        }
        "Disable at startup" => "Убрать из автозапуска",
        "Restore at startup" => "Вернуть в автозапуск",
        "Disable Magic Mapper at startup" => "Убрать Magic Mapper из автозапуска",
        "Startup disabled. Your mappings are saved." => "Автозапуск отключён. Привязки сохранены.",
        "Startup restored. Fully restart the TV." => "Автозапуск восстановлен. Перезагрузите ТВ.",
        "Startup disabled. Fully restart the TV." => "Автозапуск отключён. Перезагрузите ТВ.",
        "Python Magic Mapper · Running and at startup" => {
            "Python Magic Mapper · Запущен и в автозапуске"
        }
        "Back up your mappings. Stop the Python mapper and disable its startup script before switching." => {
            "Сохраните привязки. Остановите Python-маппер и уберите его из автозапуска перед переключением."
        }
        "Python Magic Mapper · Startup script" => "Python Magic Mapper · Скрипт автозапуска",
        "Back up your mappings and disable the Python startup script before switching." => {
            "Сохраните привязки и уберите Python-скрипт из автозапуска перед переключением."
        }
        "Python Magic Mapper · Running" => "Python Magic Mapper · Запущен",
        "Stop the Python mapper or fully restart the TV." => {
            "Остановите Python-маппер или перезагрузите ТВ."
        }
        "LG Input Hook · Startup script" => "LG Input Hook · Скрипт автозапуска",
        "Disable LG Input Hook or uninstall it, then fully restart the TV." => {
            "Отключите или удалите LG Input Hook, затем перезагрузите ТВ."
        }
        "LG Input Hook · Session marker" => "LG Input Hook · Маркер сеанса",
        "The marker can outlast the app. Fully restart the TV, then check again." => {
            "Маркер мог остаться после удаления. Перезагрузите ТВ и проверьте снова."
        }
        "Luma · Startup script" => "Luma · Скрипт автозапуска",
        "Stop the mapper in Luma’s Remote settings. On older builds, turn off Open Luma with." => {
            "Остановите маппер в настройках пульта Luma. В старых сборках выключите «Open Luma with»."
        }
        "Unrecognized startup script" => "Неизвестный скрипт автозапуска",
        "Review the mapper scripts in init.d. Leave unfamiliar files in place." => {
            "Проверьте скрипты маппера в init.d. Незнакомые файлы лучше не трогать."
        }
        _ => tr_part3(s),
    }
}

fn tr_part3(s: &str) -> &str {
    match s {
        // Gestures, rules, pickers, discovery, toasts, errors
        "Single press" => "Одно нажатие",
        "Press once" => "Нажать один раз",
        "Long press" => "Долгое нажатие",
        "Hold for more than 1 second" => "Удерживать дольше 1 секунды",
        "Double press" => "Двойное нажатие",
        "Press twice within 300 ms" => "Дважды в течение 300 мс",
        "App rules" => "Правила для приложений",
        "Choose what happens in each app." => "Задать действие для каждого приложения.",
        "Remote button" => "Кнопка пульта",
        "Not set" => "Не задано",
        "Default action" => "Действие по умолчанию",
        "Every app" => "Все приложения",
        "Adding an app keeps the current action for other apps." => {
            "Добавление приложения сохранит текущее действие для остальных."
        }
        "Actions marked “Every app” also run when an app rule matches." => {
            "Действия «Все приложения» срабатывают и при совпадении правила."
        }
        "The default action runs when the current app is known and no earlier rule matches." => {
            "Действие по умолчанию выполняется, если не подошли правила выше."
        }
        "Without a matching app rule, the button keeps its usual behavior." => {
            "Если правило не подошло, кнопка работает как обычно."
        }
        "Single press uses the original button." => "Одно нажатие использует исходную кнопку.",
        "Change one action without replacing the others." => {
            "Изменить одно действие, не затирая остальные."
        }
        "Replace all actions" => "Заменить все действия",
        "Change action" => "Изменить действие",
        "Remove rule" => "Удалить правило",
        "Keep the other actions." => "Сохранить остальные действия.",
        "Only this rule changes." => "Изменится только это правило.",
        "Restore default action" => "Вернуть обычное действие",
        "Restore default action?" => "Вернуть обычное действие?",
        "This removes all actions and app conditions for this press only." => {
            "Удалятся все действия и правила для этого типа нажатия."
        }
        "Replace custom rule?" => "Заменить правило?",
        "Saving a new action replaces all actions and app conditions for this press only." => {
            "Новое действие заменит все действия и правила для этого нажатия."
        }
        "What should it do?" => "Что делать при нажатии?",
        "Choose a group. Back returns one level." => {
            "Выберите группу. «Назад» вернёт на уровень выше."
        }
        "Choose an action. Back returns one level." => {
            "Выберите действие. «Назад» вернёт на уровень выше."
        }
        "Basic" => "Основные",
        "Disable or copy a button, play media, or pass app parameters." => {
            "Отключить или скопировать кнопку, открыть медиа или передать параметры."
        }
        "Open an app" => "Открыть приложение",
        "Open an app with parameters" => "Открыть приложение с параметрами",
        "Choose an app" => "Выберите приложение",
        "Use the action while this app is open." => {
            "Действие работает, пока открыто это приложение."
        }
        "Select an app to save this action." => "Выберите приложение, чтобы сохранить действие.",
        "Choose an app installed on this TV." => "Выберите приложение, установленное на ТВ.",
        "No apps found" => "Приложения не найдены",
        "Go back and try again." => "Вернитесь назад и повторите.",
        "Copy a button by name" => "Скопировать кнопку по названию",
        "Choose from every supported button." => "Выбрать из всех поддерживаемых кнопок.",
        "Copy a button" => "Копировать кнопку",
        "The first button will act like the one you choose." => {
            "Первая кнопка будет работать как выбранная."
        }
        "Choose a button" => "Выберите кнопку",
        "Changing navigation buttons can prevent you from controlling the TV. Keep another way to navigate available." => {
            "Переназначение кнопок навигации может лишить управления ТВ. Оставьте запасной способ."
        }
        "What the mapper sees" => "Журнал маппера",
        "Most recent entries first." => "Сначала последние записи.",
        "No log entries yet" => "Записей в журнале пока нет",
        "No button detected" => "Кнопка не распознана",
        "Reconnect your remote" => "Переподключите пульт",
        "Another app is using the remote" => "Пульт занят другим приложением",
        "Turn off the other mapper before trying again." => {
            "Отключите другой маппер и попробуйте снова."
        }
        "Try a different button" => "Попробуйте другую кнопку",
        "No button detected. Try again." => "Кнопка не распознана. Попробуйте снова.",
        "Disabled, default action blocked" => "Отключена (обычное действие заблокировано)",
        "PicCap is unavailable" => "PicCap недоступен",
        "Headers saved" => "Заголовки сохранены",
        "Select to enter text" => "Нажмите для ввода",
        "The keyboard is closed." => "Клавиатура закрыта.",
        "Enter a whole number." => "Введите целое число.",
        "Enter a number." => "Введите число.",
        "Enter a JSON object." => "Введите JSON-объект.",
        "Action validated in preview" => "Действие проверено в предпросмотре",
        "Test action sent" => "Тестовое действие отправлено",
        "This button changed. Review it and try again." => {
            "Кнопка изменилась. Проверьте и повторите."
        }
        "Remote buttons updated" => "Настройки кнопок обновлены",
        "Existing mappings imported" => "Существующие привязки импортированы",
        "Mapper running" => "Маппер запущен",
        "Mapper stopped" => "Маппер остановлен",
        "Invalid controller request" => "Неверный запрос к контроллеру",
        "Check that Homebrew Channel is installed and running as root." => {
            "Проверьте, что Homebrew Channel установлен и работает от root."
        }
        "The mapper did not answer" => "Маппер не ответил",
        "Editor closed" => "Редактор закрыт",
        _ => tr_catalog(s),
    }
}

fn tr_catalog(s: &str) -> &str {
    match s {
        // Categories
        "Everyday actions" => "Основные действия",
        "Block a shortcut, open an app, or copy another remote button." => {
            "Отключить кнопку, открыть приложение или скопировать другую кнопку."
        }
        "Picture & screen" => "Изображение и экран",
        "Adjust OLED light, energy saving, eye comfort, and HDR behavior." => {
            "Яркость OLED, энергосбережение, защита глаз и HDR."
        }
        "Devices & automation" => "Устройства и автоматизация",
        "Control connected gear or call another service on your network." => {
            "Управление техникой, вебхуки, Luna и root-скрипты."
        }
        "Experimental" => "Экспериментальные",
        "Low-level controls that may depend on your TV or connected device." => {
            "Низкоуровневые функции, зависящие от модели ТВ и устройств."
        }

        // Actions
        "Disable it" => "Отключить кнопку",
        "Block the button's built-in action completely." => {
            "Полностью заблокировать встроенное действие кнопки."
        }
        "Launch parameters (JSON)" => "Параметры запуска (JSON)",
        "Act like another button" => "Работа как другая кнопка",
        "Press a second remote button to copy it." => {
            "Нажмите вторую кнопку пульта, чтобы скопировать её."
        }
        "Decrease OLED light" => "Уменьшить яркость OLED",
        "Lower OLED pixel brightness by a chosen amount." => {
            "Снизить яркость пикселей OLED на заданную величину."
        }
        "Increase OLED light" => "Увеличить яркость OLED",
        "Raise OLED pixel brightness by a chosen amount." => {
            "Повысить яркость пикселей OLED на заданную величину."
        }
        "Set OLED light" => "Задать яркость OLED",
        "Set OLED pixel brightness to an exact value." => {
            "Установить точное значение яркости пикселей OLED."
        }
        "OLED light" => "Яркость OLED",
        "Amount" => "Шаг изменения",
        "Turn off energy saving first" => "Сначала выключить энергосбережение",
        "Show confirmation" => "Показывать уведомление",
        "Cycle energy saving" => "Переключать энергосбережение",
        "Move through maximum, medium, minimum, and off." => {
            "По кругу: макс., среднее, мин. и выкл."
        }
        "Reverse the order" => "Обратный порядок",
        "Set energy saving" => "Задать энергосбережение",
        "Switch directly to one energy-saving mode." => {
            "Сразу включить выбранный режим энергосбережения."
        }
        "Mode" => "Режим",
        "Minimum" => "Минимум",
        "Medium" => "Средний",
        "Maximum" => "Максимум",
        "Auto" => "Авто",
        "Screen off" => "Экран выкл.",
        "Turn the screen off" => "Выключить экран",
        "Keep the TV awake with its panel off until another button is pressed." => {
            "Выключить матрицу, оставив ТВ включённым до нажатия любой кнопки."
        }
        "Toggle eye comfort" => "Защита глаз (вкл./выкл.)",
        "Turn Reduce Blue Light on or off." => "Переключить режим снижения синего света.",
        "Set Dynamic Tone Mapping" => "Динамический тон-маппинг (HDR)",
        "Choose off, on, or HGiG for HDR content." => {
            "Выбрать «Выкл.», «Вкл.» или HGiG для HDR-контента."
        }
        "Send an IR command" => "Отправить ИК-команду",
        "Control a device configured through Device Connector." => {
            "Управление устройством, настроенным в Device Connector."
        }
        "Connected input" => "Подключённый вход",
        "Device type" => "Тип устройства",
        "IR key code" => "Код ИК-кнопки",
        "Call a URL" => "Вызвать URL (вебхук)",
        "Trigger a webhook, such as a Home Assistant automation." => {
            "Запустить вебхук, например автоматизацию Home Assistant."
        }
        "Headers and payloads are stored as plain text on the TV. Do not put long-lived secrets here." => {
            "Заголовки и тело запроса хранятся на ТВ в открытом виде. Не храните здесь важные секреты."
        }
        "Method" => "Метод",
        "Headers" => "Заголовки",
        "Payload" => "Тело запроса",
        "Send a TCP command" => "Отправить TCP-команду",
        "Send one line of text to a device on your network." => {
            "Отправить строку текста устройству в локальной сети."
        }
        "TCP commands are sent without encryption. Use this only on a network you trust." => {
            "TCP-команды передаются без шифрования. Используйте только в доверенной сети."
        }
        "Host or IP address" => "Хост или IP-адрес",
        "Port" => "Порт",
        "Command" => "Команда",
        "Timeout (seconds)" => "Таймаут (секунды)",
        "Toggle PicCap" => "Переключить PicCap",
        "Start or stop the PicCap capture service." => {
            "Запустить или остановить службу захвата PicCap."
        }
        "Send an HDMI-CEC key" => "Отправить команду HDMI-CEC",
        "Send a low-level key code to the active HDMI device." => {
            "Отправить код кнопки активному устройству по HDMI-CEC."
        }
        "CEC support varies by TV and connected device. Start with the known Home code." => {
            "Поддержка CEC зависит от ТВ и устройства. Начните с известного кода «Домой»."
        }
        "CEC key code" => "Код кнопки CEC",
        "Toggle Bluetooth" => "Переключить Bluetooth",
        "Turn the TV's Bluetooth service on or off." => "Включить или выключить Bluetooth на ТВ.",
        "Turning Bluetooth off switches the Magic Remote to IR-only mode. Pointer, voice, and Bluetooth-only buttons stop working until Bluetooth is turned back on." => {
            "Выключение Bluetooth переводит пульт в ИК-режим. Указатель, голос и Bluetooth-кнопки перестанут работать до включения."
        }
        _ => tr_catalog2(s),
    }
}

fn tr_catalog2(s: &str) -> &str {
    match s {
        "Play media from a URL" => "Воспроизвести медиа по URL",
        "Open a video, audio file, or image in the TV's player." => {
            "Открыть видео, аудио или фото во встроенном плеере ТВ."
        }
        "Media URL" => "URL медиафайла",
        "Media type" => "Тип медиа",
        "Video" => "Видео",
        "Audio" => "Аудио",
        "Image" => "Изображение",
        "Show display info" => "Показать данные о сигнале",
        "Show the current app, video signal, and picture settings." => {
            "Показать приложение, видеосигнал и настройки изображения."
        }
        "Call a Luna service" => "Вызвать Luna-сервис",
        "Control the screen, sound, or notifications on this TV." => {
            "Управление экраном, звуком и уведомлениями ТВ."
        }
        "The mapper runs as root. Only listed methods and their supported fields are allowed." => {
            "Маппер работает от root. Разрешены только перечисленные методы и поля."
        }
        "Service method" => "Метод сервиса",
        "Turn screen on" => "Включить экран",
        "Turn screen off" => "Выключить экран",
        "Show a message" => "Показать уведомление",
        "Set volume" => "Установить громкость",
        "Set mute" => "Без звука (вкл./выкл.)",
        "Volume up" => "Громкость +",
        "Volume down" => "Громкость -",
        "Set picture backlight" => "Задать подсветку OLED",
        "Disable notifications" => "Отключить уведомления",
        "Enable notifications" => "Включить уведомления",
        "Payload (JSON)" => "Параметры (JSON)",
        "Run a root shell script" => "Выполнить root-скрипт (shell)",
        "Execute any shell command or script as root via /bin/sh -c." => {
            "Выполнить любую команду или скрипт от root через /bin/sh -c."
        }
        "Runs directly as root on the TV. Use only trusted scripts and commands." => {
            "Запускается напрямую от root на ТВ. Используйте только доверенные скрипты."
        }
        "Shell command" => "Команда shell",
        "Run in background" => "Запускать в фоне",
        "Toggle Bluetooth audio device" => "Переключить Bluetooth-аудио",
        "Connect or disconnect a paired Bluetooth audio device by address and restore TV speakers on disconnect." => {
            "Подключить или отключить сопряжённое Bluetooth-аудио по адресу и вернуть звук на выбранный выход."
        }
        "Device address" => "Адрес устройства",
        "Output after disconnect" => "Выход звука после отключения",
        "TV speakers" => "Динамики ТВ",
        "Optical" => "Оптический выход",
        "External speaker" => "Внешняя акустика",
        "Wired headphones" => "Проводные наушники",
        "Set sound output" => "Выбрать аудиовыход",
        "Switch TV audio output to speakers, optical, HDMI ARC, or headphones." => {
            "Переключить звук ТВ на динамики, оптику, HDMI ARC или наушники."
        }
        "Sound output" => "Аудиовыход",
        // Compact labels used in describe()
        "Energy saving" => "Энергосбережение",
        "Dynamic Tone Mapping" => "Тон-маппинг HDR",
        "Webhook" => "Вебхук",
        "IR" => "ИК",
        "Luna" => "Luna",
        _ => tr_button(s),
    }
}

fn tr_button(s: &str) -> &str {
    match s {
        "Red" => "Красная",
        "Green" => "Зелёная",
        "Yellow" => "Жёлтая",
        "Blue" => "Синяя",
        "Back" => "Назад",
        "Home" => "Домой",
        "Exit" => "Выход",
        "Settings" => "Настройки",
        "Up" => "Вверх",
        "Down" => "Вниз",
        "Left" => "Влево",
        "Right" => "Вправо",
        "Mute" => "Без звука",
        "Channel down" => "Канал -",
        "Channel up" => "Канал +",
        "Channels" => "Каналы",
        "Channels (alternate)" => "Каналы (альт.)",
        "Channels (IR)" => "Каналы (ИК)",
        "Play" => "Воспроизвести",
        "Pause" => "Пауза",
        "Play/Pause" => "Пауза/Пуск",
        "Stop" => "Стоп",
        "Record" => "Запись",
        "Rewind" => "Перемотка назад",
        "Fast-forward" => "Перемотка вперёд",
        "Previous" => "Назад (трек)",
        "Next" => "Далее (трек)",
        "Inputs" => "Входы",
        "Info" => "Инфо",
        "Guide" => "Телегид",
        "Voice" => "Голос",
        "Search" => "Поиск",
        "Search (alternate)" => "Поиск (альт.)",
        "Search (IR)" => "Поиск (ИК)",
        "More actions" => "Ещё действия (…)",
        "More actions (alternate)" => "Ещё действия (альт.)",
        "More actions (IR)" => "Ещё действия (ИК)",
        "Home Hub" => "Дом (Home Hub)",
        "Accessibility" => "Спецвозможности",
        "TV" => "ТВ",
        // Case variants of mode names from label()
        "off" => "Выкл.",
        "min" | "Min" => "Минимум",
        "med" | "Med" => "Средний",
        "max" | "Max" => "Максимум",
        "auto" => "Авто",
        "screen_off" | "Screen off" => "Экран выкл.",
        "Screen Off" => "Экран выкл.",
        other => other,
    }
}

pub fn tr_dynamic(s: &str) -> Cow<'_, str> {
    if s.is_empty() {
        return Cow::Borrowed("");
    }
    let exact = tr(s);
    if exact != s {
        return Cow::Borrowed(exact);
    }
    if s.contains(" / ") {
        let joined = s
            .split(" / ")
            .map(|part| tr_dynamic(part).into_owned())
            .collect::<Vec<_>>()
            .join(" / ");
        return Cow::Owned(joined);
    }
    if s.contains(" · ") {
        let joined = s
            .split(" · ")
            .map(|part| tr_dynamic(part).into_owned())
            .collect::<Vec<_>>()
            .join(" · ");
        return Cow::Owned(joined);
    }
    if let Some(rest) = s.strip_suffix(" (fallback)") {
        return Cow::Owned(format!("{} (по умолчанию)", tr_dynamic(rest)));
    }
    if let Some(num) = s.strip_prefix("KEY ") {
        return Cow::Owned(format!("КНОПКА {num}"));
    }
    if let Some(num) = s.strip_prefix("Key ") {
        if let Some(code) = num.strip_suffix(" is not supported.") {
            return Cow::Owned(format!("Кнопка {code} не поддерживается."));
        }
        return Cow::Owned(format!("Кнопка {num}"));
    }
    if let Some(rest) = s.strip_prefix("Labels vary by region. ") {
        return Cow::Owned(format!("Подписи зависят от региона. {}", tr_dynamic(rest)));
    }
    if let Some(btn) = s
        .strip_prefix("Often labeled ")
        .and_then(|r| r.strip_suffix(". Labels vary by remote and region."))
    {
        return Cow::Owned(format!(
            "Часто подписана как «{}». Подписи зависят от пульта и региона.",
            tr_button(btn)
        ));
    }
    if let Some(btn) = s.strip_prefix("Often labeled ") {
        return Cow::Owned(format!("Часто подписана как «{}»", tr_button(btn)));
    }
    if let Some(rest) = s.strip_prefix("Copies Key ") {
        return Cow::Owned(format!("Копирует кнопку {rest}"));
    }
    if let Some(rest) = s.strip_prefix("Copies ") {
        return Cow::Owned(format!("Копирует {}", tr_dynamic(rest)));
    }
    if let Some(rest) = s.strip_prefix("Cannot read mapper state. ") {
        return Cow::Owned(format!("Не удалось прочитать состояние маппера. {rest}"));
    }
    if let Some(field) = s.strip_prefix("Enter ").and_then(|r| r.strip_suffix('.')) {
        return Cow::Owned(format!("Введите «{}».", tr(field)));
    }
    if s.starts_with("Remove this ") && s.ends_with(" mapping") {
        return Cow::Borrowed("Удалить привязку для этого нажатия");
    }
    if let Some(app) = s.strip_prefix("Opens ") {
        return Cow::Owned(format!("Открывает {app}"));
    }
    if let Some(app) = s.strip_prefix("Open ") {
        return Cow::Owned(format!("Открыть {app}"));
    }
    if let Some(btn) = s.strip_prefix("Acts like ") {
        return Cow::Owned(format!("Работает как «{}»", tr_dynamic(btn)));
    }
    if let Some(v) = s.strip_prefix("Set OLED light to ") {
        return Cow::Owned(format!("Яркость OLED: {v}"));
    }
    if let Some(v) = s.strip_prefix("Increase OLED light by ") {
        return Cow::Owned(format!("Увеличить яркость OLED на {v}"));
    }
    if let Some(v) = s.strip_prefix("Decrease OLED light by ") {
        return Cow::Owned(format!("Уменьшить яркость OLED на {v}"));
    }
    if let Some(v) = s.strip_prefix("HDMI-CEC key ") {
        return Cow::Owned(format!("Кнопка HDMI-CEC {v}"));
    }
    if let Some(n) = s
        .strip_suffix(" custom actions")
        .and_then(|raw| raw.parse::<usize>().ok())
    {
        return Cow::Owned(custom_actions(n));
    }
    if let Some((head, app)) = s.rsplit_once(" in ")
        && app.contains('.')
    {
        return Cow::Owned(format!("{} в {app}", tr_dynamic(head)));
    }
    Cow::Borrowed(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn catalog_strings_are_translated() {
        let allow = [
            "URL",
            "GET",
            "POST",
            "PUT",
            "PATCH",
            "DELETE",
            "HGiG",
            "HDMI ARC",
            "Home Assistant",
        ];
        let catalog: Value =
            serde_json::from_str(include_str!("../../magic-mapper-core/action_catalog.json"))
                .expect("valid catalog json");
        let check = |s: &str, ctx: &str| {
            if !allow.contains(&s) {
                assert_ne!(tr(s), s, "missing Russian translation for {ctx}: {s:?}");
            }
        };
        for cat in catalog["categories"].as_array().unwrap() {
            check(cat["title"].as_str().unwrap(), "category.title");
            check(cat["summary"].as_str().unwrap(), "category.summary");
        }
        for act in catalog["actions"].as_array().unwrap() {
            check(act["title"].as_str().unwrap(), "action.title");
            check(act["summary"].as_str().unwrap(), "action.summary");
            if let Some(w) = act["warning"].as_str() {
                check(w, "action.warning");
            }
            for inp in act["inputs"].as_array().unwrap() {
                if let Some(l) = inp["label"].as_str() {
                    check(l, "input.label");
                }
                if let Some(opts) = inp["options"].as_array() {
                    for opt in opts {
                        check(opt["label"].as_str().unwrap(), "option.label");
                    }
                }
            }
        }
    }

    #[test]
    fn dynamic_patterns_and_plurals() {
        assert_eq!(buttons_changed(0), "0 кнопок изменено");
        assert_eq!(buttons_changed(1), "1 кнопка изменена");
        assert_eq!(buttons_changed(2), "2 кнопки изменены");
        assert_eq!(buttons_changed(5), "5 кнопок изменено");
        assert_eq!(buttons_changed(21), "21 кнопка изменена");
        assert_eq!(tr_dynamic("KEY 1037"), "КНОПКА 1037");
        assert_eq!(tr_dynamic("Key 1040"), "Кнопка 1040");
        assert_eq!(tr_dynamic("Opens YouTube"), "Открывает YouTube");
        assert_eq!(tr_dynamic("Open YouTube"), "Открыть YouTube");
        assert_eq!(tr_dynamic("Acts like Play"), "Работает как «Воспроизвести»");
        assert_eq!(
            tr_dynamic(
                "Single press · Disabled, default action blocked / Long press · Turn the screen off"
            ),
            "Одно нажатие · Отключена (обычное действие заблокировано) / Долгое нажатие · Выключить экран"
        );
        assert_eq!(tr_dynamic("Set OLED light to 50"), "Яркость OLED: 50");
        assert_eq!(
            tr_dynamic("Luna · Set volume"),
            "Luna · Установить громкость"
        );
        assert_eq!(
            tr_dynamic("Often labeled Netflix. Labels vary by remote and region."),
            "Часто подписана как «Netflix». Подписи зависят от пульта и региона."
        );
        assert_eq!(
            tr_dynamic("Copies Key 1041 · Often labeled Play"),
            "Копирует кнопку 1041 · Часто подписана как «Воспроизвести»"
        );
        assert_eq!(tr_dynamic("3 custom actions"), "3 действия");
        assert_eq!(tr_dynamic("5 custom actions"), "5 действий");
        assert_eq!(
            tr_dynamic("Disable it in com.example.app"),
            "Отключить кнопку в com.example.app"
        );
        assert_eq!(
            tr_dynamic("Disable it (fallback)"),
            "Отключить кнопку (по умолчанию)"
        );
        assert_eq!(
            tr_dynamic("Energy saving · Med"),
            "Энергосбережение · Средний"
        );
    }
}
