[English](README.md) | Русский

# Документация

Эти заметки описывают реверс-инжиниринг веб-клиента Discord, оболочки Electron
и нативного клиента Phoenix, а также их сравнение с `discord_core`.
Английская документация находится в [en/](en/), соответствующая русская
документация — в [ru/](ru/). Имена файлов в обоих деревьях совпадают.

Исходные бинарники Discord, JS-бандлы, дампы строк и базы Ghidra намеренно не входят в этот репозиторий; здесь находятся только документация и вспомогательные скрипты.

## Как читать

Начните с архитектуры и сравнений для общего контекста. В заметках по протоколу
описаны отдельные транспорты и контракты, а в матрице покрытия REST — связь
исследования с библиотекой. [TODO](ru/TODO.md) отслеживает открытые вопросы
и разделяет исследовательскую работу и интеграцию.

Маркеры доказательств сохраняют степень уверенности исходных заметок: `[факт]`,
`[вывод]`, `[предположение]`, `[неразобрано]` и `[не установлено]` (два последних
маркера обозначают открытый вопрос). Буквы источников, например P, W, E,
D, S и B, сохраняют определения из отдельных документов. Одна строка или карта
функций не подтверждает поведение при исполнении. Пути к отсутствующим исходным
артефактам указаны в обратных кавычках, без ссылок на репозиторий.

## Оглавление

| Область | Документы |
|---|---|
| Открытые вопросы | [TODO](ru/TODO.md) |
| Протокол | [HTTP](ru/protocol/http.md), [Gateway](ru/protocol/gateway.md), [HTTP routes](ru/protocol/http-routes.md), [Захват трафика](ru/protocol/capture.md), [Живой захват Phoenix до входа](ru/protocol/live-capture.md), [Голос](ru/protocol/voice.md), [Последовательность запуска](ru/protocol/startup-sequence.md) |
| Сравнения | [Electron и Phoenix](ru/compare/electron-vs-phoenix.md), [Веб, Electron и Phoenix](ru/compare/electron-vs-phoenix-web.md), [Покрытие REST](ru/compare/rest-coverage.md) |
| Phoenix | [Обзор](ru/phoenix/overview.md), [Архитектура](ru/phoenix/architecture.md), [Зависимости](ru/phoenix/dependencies.md), [Расширяемость и Wasm](ru/phoenix/extensibility-and-wasm.md) |
| Electron | [Основной процесс](ru/electron/main-process.md), [Preload](ru/electron/preload.md), [IPC](ru/electron/ipc.md), [Нативные модули](ru/electron/native-modules.md) |
| Веб | [Архитектура](ru/web/architecture.md), [Модели данных](ru/web/data-models.md), [Функции](ru/web/features.md), [Gateway](ru/web/gateway.md), [REST routes](ru/web/rest-routes.md) |
| Общие инструменты | [Вспомогательные скрипты](tools/README.ru.md) |

Поведение библиотеки, использование и ограничения описаны в [README проекта](../README.ru.md).
