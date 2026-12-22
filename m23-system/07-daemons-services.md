# 23.7. Демоны и службы

**Модуль:** 23. Системное программирование · **Урок 7 из 8**  
**Предыдущий урок:** [23.6. Время и сведения о системе](06-time-sysinfo.md) · **Следующий:** [23.8. Диагностика](08-diagnostics.md)

## Цель урока

После этого урока вы сможете:

- объяснять, что делает процесс демоном: отвязка от терминала, журналы вместо консоли;
- описывать unit-файл systemd: запуск, перезапуск, остановка;
- описывать службы Windows крейтом `windows-service`;
- применять принцип минимальных привилегий к сервису.

## Теория

### Демон на POSIX

Демон — процесс без терминала: работает в фоне, не умирает при закрытии консоли, пишет журналы в файлы или syslog (уроки 15.3 и 22.8). Стартовые шаги: отсоединиться от управляющего терминала, закрыть/перенаправить stdio, записать pid-файл (урок 23.2). Современный способ — **не** делиться в fork сами: systemd умеет запускать сервис «на переднем плане» и делает демонизацию сама — сервис просто не форкает и пишет журналы на stdout (journal). Ручная демонизация нужна на системах без systemd (sysvinit, embedded-окружения).

### unit-файл systemd

Один файл описывает службу: как запускать, когда перезапускать, от кого:

```ini
# /etc/systemd/system/watcher.service
[Unit]
Description=Наблюдатель каталога

[Service]
ExecStart=/usr/local/bin/watcher /data/inbox
Restart=on-failure
RestartSec=5
User=watcher
Environment=HOST=0.0.0.0

[Install]
WantedBy=multi-user.target
```

`Restart=on-failure` — перезапуск при падении (с сторожевой семантикой урока 22.8 на уровне ОС); `User=watcher` — минимальные привилегии: сервис не от root. Управление: `systemctl start/stop/status`, журналы — `journalctl -u watcher` (уроки 15.3 и 22.3).

### Службы Windows

Windows-службы живут под диспетчером служб (SCM): `windows-service` крейт даёт каркас — старт, остановка, пинг здоровья; логи — в Event Log через `tracing`-мост (уроки 15.3 и 23.1). Остановка приходит как событие остановки — тот же дренаж из урока 23.5 (аналог `SIGTERM`).

### Минимальные привилегии

Сервис не должен уметь больше необходимого:

- отдельный пользователь (не root), доступ только к своим каталогам (уроки 23.2 и 19.6);
- журнал и pid-файл — в своих каталогах;
- сеть — только нужные порты (уроки 23.4);
- capability-ограничения и контейнеры — выше уровень изоляции (уроки 19.6 и 22.1).

> **Запомните.** Демон — процесс без терминала с журналами; systemd делает демонизацию сам — сервис держится переднего плана и пишет на stdout. unit-файл — запуск/перезапуск/пользователь; Windows — SCM и `windows-service`; привилегии — минимум.


## Примеры

Инструменты урока — unit-файл, каркас службы и проверки журналов; код службы — фрагменты уроков 23.2 и 23.5.

### Пример 1. unit-файл наблюдателя

```ini
# /etc/systemd/system/watcher.service
[Unit]
Description=Наблюдатель каталога
After=network.target

[Service]
ExecStart=/usr/local/bin/watcher /data/inbox
Restart=on-failure
RestartSec=5
User=watcher
Environment=HOST=0.0.0.0
# минимальные привилегии
NoNewPrivileges=true
ProtectSystem=strict
ReadWritePaths=/data/inbox /var/log/watcher

[Install]
WantedBy=multi-user.target
```

```console
$ sudo systemctl daemon-reload
$ sudo systemctl enable --now watcher
$ systemctl status watcher
$ journalctl -u watcher -f
```

Разберите по строкам:

- `After=network.target` — старт после сети: сервис слушает порт из урока 23.4;
- `Restart=on-failure` + `RestartSec=5` — сторож на уровне ОС: падение — перезапуск через пять секунд (уроки 22.8 и 22.1);
- `User=watcher` — не root: отдельный пользователь из урока 23.2;
- `NoNewPrivileges` + `ProtectSystem=strict` + `ReadWritePaths` — минимум прав: писать можно только в два каталога (уроки 23.2 и 19.6);
- `enable --now` — включить и запустить сейчас; журналы — в journal, не в файлы (уроки 15.3 и 22.8).

### Пример 2. Служба Windows: каркас

```rust,ignore
//! Скелет windows-service: старт, остановка, пинг.

use windows_service::{
    service::{ServiceControl, ServiceControlAccept, ServiceState, ServiceType},
    service_control_handler::{self, ServiceControlHandlerResult},
};

fn run_service() -> Result<(), windows_service::Error> {
    let handler = service_control_handler::define(|control| match control {
        ServiceControl::Interrogate => Ok(ServiceControlHandlerResult::NoError),
        ServiceControl::Stop => {
            // сигнал остановки: дренаж из урока 23.5
            Ok(ServiceControlHandlerResult::NoError)
        }
        _ => Ok(ServiceControlHandlerResult::NotImplemented),
    })?;

    // основная работа: наблюдение каталога (уроки 23.2 и 23.5)
    let _stop_pending = handler;
    Ok(())
}
```

Разберите по строкам:

- `define(|control| ..)` — обработчик команд SCM: SCM управляет жизненным циклом (уроки 23.7 и 19.6);
- `ServiceControl::Stop` — та же точка дренажа, что `SIGTERM` в уроке 23.5;
- `Interrogate` — SCM спрашивает здоровье: отвечать `NoError` — пинг живости;
- журналы — Event Log через мост `tracing` (уроки 15.3 и 23.1);
- каркас один, работа службы — та же логика наблюдателя (уроки 23.2 и 17.8).

## Практика

Задачи — в файле `practice/src/lesson_07.rs`. Проверка — из папки `m23-system/practice`: `cargo test lesson_07`. Крейты — стандартная библиотека. Задача 5 — со звёздочкой.

### Задача 1. Кто демонизирует

Напишите `daemonizer(platform: &str, has_systemd: bool) -> &'static str`: systemd есть — `"systemd: сервис на переднем плане"`, systemd нет и POSIX — `"fork вручную + pid-файл"`, `"windows"` — `"SCM управляет жизненным циклом"`, прочие — `"платформа не описана"`.

**Ожидаемый результат:** `daemonizer("linux", true)` — `"systemd: сервис на переднем плане"`; `daemonizer("linux", false)` — `"fork вручную + pid-файл"`.

**Подсказка:** `match (platform, has_systemd)` — Windows-ветка игнорирует systemd.

### Задача 2. Политика перезапуска

Напишите `restart_policy(exit_code: i32) -> &'static str`: код `0` — `"чистый выход: не перезапускать"`, ненулевой — `"Restart=on-failure: перезапуск"`.

**Ожидаемый результат:** `restart_policy(0)` — `"чистый выход: не перезапускать"`; `restart_policy(2)` — `"Restart=on-failure: перезапуск"`.

**Подсказка:** сравнение с нулём — коды из урока 23.5.

### Задача 3. Проверка привилегий

Напишите `privilege_ok(user: &str, writes_root: bool) -> bool`: минимальные привилегии — пользователь не root и сервис не пишет в системные каталоги.

**Ожидаемый результат:** `privilege_ok("watcher", false)` — `true`; `privilege_ok("root", false)` — `false`; `privilege_ok("watcher", true)` — `false`.

**Подсказка:** `user != "root" && !writes_root`.

### Задача 4. Команда управления

Напишите `systemctl_command(action: &str, unit: &str) -> String`: `"start"`, `"stop"`, `"status"` — `"systemctl {action} {unit}"`; `"follow logs"` — `"journalctl -u {unit} -f"`; прочие — `"действие не описано"`.

**Ожидаемый результат:** `systemctl_command("status", "watcher")` — `"systemctl status watcher"`; `systemctl_command("follow logs", "watcher")` — `"journalctl -u watcher -f"`.

**Подсказка:** `match action` — одна ветка со сдвигом формата.

### Задача 5 со звёздочкой. Проблемы unit-файла

Напишите `unit_problems(has_user: bool, has_restart: bool, writes_root_dirs: bool) -> Vec<String>`: список проблем минимальных привилегий — `"нет User=..."` при отсутствующем пользователе, `"нет Restart=..."`, `"пишет в системные каталоги"`; всё хорошо — пустой список.

**Ожидаемый результат:** `unit_problems(false, true, false)` — `["нет User=..."]`; `unit_problems(false, false, true)` — `["нет User=...", "нет Restart=...", "пишет в системные каталоги"]`; всё на месте — пустой список.

**Подсказка:** три независимых условия в один список — как в задаче 5 урока 18.4.


## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что делает процесс демоном?

а) высокий приоритет  
б) работа без терминала с журналами вместо консоли  
в) запуск от root  
г) графический интерфейс

**2.** Кто демонизирует при systemd?

а) сервис сам форкается  
б) systemd: сервис держится переднего плана и пишет на stdout  
в) shell-скрипт  
г) никто

**3.** Что значит `Restart=on-failure`?

а) никогда не перезапускать  
б) перезапуск при ненулевом коде выхода  
в) перезапуск всегда  
г) перезапуск по таймеру

**4.** От кого работает сервис при минимальных привилегиях?

а) от root  
б) от отдельного пользователя  
в) от каждого пользователя по очереди  
г) от администратора

**5.** Что означает `ProtectSystem=strict`?

а) брандмауэр  
б) файловая система read-only, кроме разрешённых путей  
в) шифрование  
г) скрытие процессов

**6.** Кто управляет службами Windows?

а) systemd  
б) диспетчер служб (SCM) через `windows-service`  
в) cron  
г) init

**7.** Какому сигналу соответствует `ServiceControl::Stop`?

а) `SIGKILL`  
б) `SIGTERM` — точка дренажа  
в) `SIGHUP`  
г) ни одному

**8.** Где читают журналы systemd?

а) в Event Log  
б) `journalctl -u имя`  
в) в файле /var/log/messages всегда  
г) в stdout сервиса

**9.** Куда пишут журналы сервиса под systemd?

а) в pid-файл  
б) на stdout — в journal  
в) в /dev/null  
г) в базу

**10.** Открытый вопрос. Ваш наблюдатель каталога переезжает с «запуска руками на сервере» на системную службу. Опишите: unit-файл (перезапуск, пользователь, защитные директивы), журналы (stdout/journal против файлов), сигнал остановки и дренаж, минимальные привилегии и как проверить набор до включения `enable --now`.

## Итоги

### Шпаргалка

| Инструмент / принцип | Что делает |
|---|---|
| демон | процесс без терминала: журналы вместо консоли |
| systemd | демонизация сама: сервис на переднем плане |
| `Restart=on-failure` | сторож на уровне ОС |
| `User=` | не root: отдельный пользователь |
| `ProtectSystem=strict` | файловая система read-only + разрешённые пути |
| `journalctl -u имя` | журналы unit-а |
| `windows-service` | каркас службы под SCM |
| `ServiceControl::Stop` | точка дренажа — аналог `SIGTERM` |
| минимальные привилегии | свой пользователь, свои каталоги, нужные порты |

### Что вы теперь умеете

- [ ] объяснять демонизацию и роль systemd;
- [ ] описывать unit-файл: запуск, перезапуск, пользователь, защита;
- [ ] описывать каркас службы Windows и точку дренажа;
- [ ] применять минимальные привилегии и проверять unit-файл;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Демоны | [Embedded-Book-аналогия, уроки 22.x](../m22-embedded/01-basics.md) |
| Службы Windows | [`windows-service`](https://docs.rs/windows-service/latest/windows_service/) |
| Журналирование | [урок 15.3 «Логирование»](../m15-ecosystem/03-logging.md) |
| Контейнерный аналог | [урок 19.6 «Контейнеры и деплой»](../m19-engineering/06-containers-deploy.md) |
| Сигналы и остановка | [урок 23.5 «Процессы и сигналы»](05-processes-signals.md) |

---

<details><summary>Ответы на тест</summary>

**1.** б) — демон — процесс без терминала: консоль закрыли — сервис жив, журналы в файл/syslog/journal (уроки 23.7, 15.3 и 22.8).

**2.** б) — systemd запускает сервис «на переднем плане» и сам оформляет его демоном: ручной fork — только без systemd (уроки 23.7, 23.5 и 23.1).

**3.** б) — `Restart=on-failure`: перезапуск при ненулевом коде выхода — сторож уровня ОС (уроки 23.7, 22.8 и 23.5).

**4.** б) — отдельный пользователь (`User=watcher`): не root, права — только на свои каталоги (уроки 23.7, 23.2 и 19.6).

**5.** б) — `ProtectSystem=strict` делает файловую систему read-only, кроме `ReadWritePaths` — минимальные привилегии на уровне ОС (уроки 23.7, 23.2 и 19.6).

**6.** б) — Windows-службами управляет SCM; крейт `windows-service` даёт каркас старт/остановка/пинг (уроки 23.7 и 23.1).

**7.** б) — `ServiceControl::Stop` — та же точка дренажа, что `SIGTERM` в POSIX-сервисе (уроки 23.7, 23.5 и 19.6).

**8.** б) — `journalctl -u watcher -f` читает журналы unit-а с подпиской на новые строки (уроки 23.7, 15.3 и 22.3).

**9.** б) — сервис под systemd пишет на stdout: journald собирает в journal — файлы руками вести не надо (уроки 23.7, 15.3 и 22.8).

**10.** Развёрнутый ответ. Unit-файл: `ExecStart` на переднем плане (без форка), `Restart=on-failure` + `RestartSec=5` — сторож ОС (уроки 23.7 и 22.8), `User=watcher` — не root, `NoNewPrivileges=true` + `ProtectSystem=strict` + `ReadWritePaths` на два каталога (уроки 23.7, 23.2 и 19.6). Журналы: stdout → journal, чтение — `journalctl -u watcher -f`; не писать свои файлы в /var/log без нужды (уроки 23.7, 15.3 и 22.3). Остановка: SIGTERM → сигнал в канал → дренаж → выход с кодом 0 (уроки 23.5, 17.7 и 19.6). Привилегии: чек-лист до включения — пользователь не root, нет записи в системные каталоги, Restart на месте — `unit_problems`-логика урока пуста, только потом `enable --now` (уроки 23.7, 20.7 и 19.7).

</details>
