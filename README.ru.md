# yandex-wiki-cli

[English](README.md)

С помощью `ywiki` можно искать, читать и редактировать страницы Яндекс Вики, работать с динамическими таблицами и вложениями, управлять доступом из терминала. Команда `ywiki catalog` покажет все 62 [метода REST API](https://yandex.ru/support/wiki/ru/api-ref/) и соответствующие команды.

## Установка CLI и [навыка для агента](skills/ywiki/SKILL.md)

Для сборки из исходников нужна стабильная версия Rust с Cargo и поддержкой редакции 2024. В корне репозитория запустите один из установщиков.

| Оболочка | Команда | Каталог программы |
| --- | --- | --- |
| PowerShell 7 в Windows | `pwsh -File ./install.ps1` | `%LOCALAPPDATA%\Programs\ywiki` |
| Оболочка POSIX в macOS или Linux | `sh ./install.sh` | `~/.local/bin` |

В Windows Git Bash вызовет PowerShell 7. Оба установщика скопируют навык в `~/.agents/skills/ywiki` и `~/.claude/skills/ywiki`. Откройте новый терминал и выполните `ywiki --help`. Для пробной установки без изменения PATH добавьте `-InstallHome DIR` или `--install-home DIR`. Программа попадёт в `DIR/.local/bin`, обе копии навыка останутся внутри `DIR`.

## Подключение к Вики

Следуйте [инструкции Яндекса](https://yandex.ru/support/wiki/ru/api-ref/access). Для чтения через OAuth достаточно права `wiki:read`. Задайте ровно одну переменную окружения для организации и одну для токена. Введите токен без префикса.

| Организация | ID организации | Токен |
| --- | --- | --- |
| Яндекс 360 | `WIKI_ORG_ID` | `WIKI_TOKEN` (OAuth) |
| Yandex Cloud | `WIKI_CLOUD_ORG_ID` | `WIKI_TOKEN` (OAuth) или `WIKI_IAM_TOKEN` (IAM) |

В примере для Яндекс 360 замените `123456` на ID организации. Терминал скроет ввод OAuth-токена.

**PowerShell 7.4+**

```powershell
$env:WIKI_ORG_ID = '123456'
$env:WIKI_TOKEN = Read-Host 'Wiki OAuth token' -MaskInput
```

**Bash**

```bash
export WIKI_ORG_ID=123456
read -rsp 'Wiki OAuth token: ' WIKI_TOKEN && export WIKI_TOKEN
echo
```

## Поиск и чтение страницы

```sh
ywiki users me
ywiki search --query "release notes"
ywiki --json pages get --slug team/releases --fields 'content,last_revision_id'
```

В `--slug` укажите путь от корня Вики. Чтобы получить текст страницы, явно запросите поле `content`. Для расширенного поиска замените `--query` с текстом запроса на `--data-file search.json`. Подготовьте файл по [схеме запроса](https://yandex.ru/support/wiki/ru/api-ref/search/search__search).

## Проверка перед записью

```sh
ywiki pages create --dry-run --data '{"slug":"team/notes","title":"Notes","content":"First draft"}'
```

С флагом `--dry-run` программа покажет запрос без обращения к сети. Проверьте адрес и тело запроса, затем замените `--dry-run` на **`--apply`** для записи. У команды `ywiki pages move` есть флаг `--server-dry-run true`. Он запускает проверку на сервере и тоже требует `--apply`.

- Передайте JSON из файла через `--data-file PATH` или из стандартного ввода через `--data-file -`. В JSON сохраните имена полей API. Во флагах параметров запроса используйте дефисы, например `--is-silent true`.
- Команда `ywiki uploads part --help` покажет, как передать часть файла через `--input PATH`. Для скачивания вложения или его миниатюры укажите путь к новому файлу в `--output`.
- С флагом `--json` результат выводится в stdout одним компактным объектом JSON. Диагностика идёт в stderr. Выберите один из режимов `--quiet` или `--verbose`. Код выхода 0 означает успех, 1 — ошибку выполнения, 2 — неверные аргументы.

## Разработка

Для запуска без установки выполните `cargo run --locked -- --help`. Изучите [архитектуру](docs/architecture.md) и [правила проекта](AGENTS.md). Перед отправкой PR запустите проверки.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## Лицензия

[MIT](LICENSE)
