# 19.6. Контейнеры и деплой

**Модуль:** 19. Инженерные практики · **Урок 6 из 7**  
**Предыдущий урок:** [19.5. Кроссплатформенность](05-cross-platform.md) · **Следующий:** [19.7. Отладка и ревью](07-debugging-review.md)

## Цель урока

После этого урока вы сможете:

- собирать образ Rust-сервиса многоэтапной сборкой: builder и финальный слой;
- объяснять, зачем маленький базовый образ и чем `scratch` с musl отличается от `debian-slim`;
- объяснять, что контейнер делает PID 1 из вашего процесса и как к нему приходят сигналы;
- соединять graceful shutdown из урока 17.7 с `docker stop`;
- запускать контейнер с пробросом порта и читать основные инструкции Dockerfile.

## Теория

### Многоэтапная сборка

Образ для Rust-приложения собирается в два этапа: тяжёлый builder с тулчейном и лёгкий финальный слой только с бинарником:

```dockerfile
FROM rust:1-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/demo /usr/local/bin/demo
ENTRYPOINT ["demo"]
```

Первый `FROM` — этап `builder`: образ `rust` с компилятором, зависимостями и кешами cargo. Второй — то, что реально запускается: чистый `debian:bookworm-slim` (около 75 МБ) и один бинарник, скопированный `COPY --from=builder`. Сборочные зависимости — компилятор, `~/.cargo`, `target/` — в финальный образ не попадают: меньше образ, меньше поверхность атаки.

Вариант ещё меньше — `FROM scratch`: пустой образ нулевого размера, в который кладут только статический бинарник. Статический бинарник собирается под `x86_64-unknown-linux-musl` (урок 19.5): он не зависит ни от glibc, ни от чего-либо ещё, поэтому вместе со `scratch` образ ужимается до нескольких мегабайт.

### Сигналы: контейнер делает ваш процесс PID 1

Внутри контейнера ваш процесс — первый: PID 1. Команда `docker stop` шлёт ему `SIGTERM`, ждёт `--stop-timeout` (по умолчанию 10 секунд) и потом добивает `SIGKILL`. Отсюда правило деплоя: сервис должен обрабатывать `SIGTERM` и завершаться в срок — дренаж соединений из уроков 16.8 и 17.7 (`with_graceful_shutdown`) в контейнере превращается из приятной опции в обязательное поведение.

Если сервис игнорирует `SIGTERM`, через 10 секунд приходит `SIGKILL` — без размотки, без очистки, без сохранения состояния. Признак этого в журналах: обрывы на полуслове и потеря последних запросов при каждом деплое.

### Запуск и порт

```console
$ docker build -t demo .
$ docker run --rm -p 8080:8080 demo
```

`-p 8080:8080` — проброс порта: слева порт на машине, справа порт в контейнере (публикация портов — в справке `docker container run`). `--rm` убирает остановленный контейнер. Инструкции Dockerfile, которые встречаются в Rust-проектах:

| Инструкция | Что делает |
|---|---|
| `FROM <образ> AS <имя>` | начало этапа сборки |
| `WORKDIR /app` | рабочий каталог следующих инструкций |
| `COPY . .` | копирование файлов внутрь образа |
| `RUN <команда>` | выполнение команды при сборке (создаёт слой) |
| `COPY --from=builder .. ..` | копирование из другого этапа |
| `ENTRYPOINT ["demo"]` | команда запуска контейнера |

Слои создают `RUN`, `COPY` и `ADD`; порядок инструкций важен для кеша сборки — `COPY . .` после смены любого файла пересобирает всё, что ниже.


## Примеры

Инструменты урока — Docker и крейт `tokio`; `cargo add` показан один раз.

### Пример 1. Статический бинарник в пустом образе

```dockerfile
FROM rust:1-bookworm AS builder
WORKDIR /app
RUN rustup target add x86_64-unknown-linux-musl
COPY . .
RUN cargo build --release --target x86_64-unknown-linux-musl

FROM scratch
COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/demo /demo
ENTRYPOINT ["/demo"]
```

```console
$ docker build -t demo .
$ docker image ls demo
REPOSITORY   TAG       IMAGE ID       CREATED         SIZE
demo         latest    9c7a5b3f...    10 seconds ago  4.2MB
$ docker run --rm -p 8080:8080 demo
```

Разберите по строкам:

- `RUN rustup target add x86_64-unknown-linux-musl` — до `COPY . .`: кеш Docker не пересобирает установку цели при смене кода;
- `FROM scratch` — образ без базовых библиотек: только один файл `/demo`;
- бинарник musl статический: `ldd` на нём отвечает «not a dynamic executable», и именно поэтому он работает в пустом образе;
- итог — несколько мегабайт: сеть, деплой и перезапуск получают образ вместо debian-полутонны;
- `ENTRYPOINT ["/demo"]` — массив без shell: сигналы приходят прямо вашему процессу.

### Пример 2. Graceful shutdown внутри контейнера

```console
$ cargo add tokio --features macros,rt-multi-thread,signal
```

```rust,ignore
//! Сервис с дренажем: завершается по SIGTERM за срок docker stop.

use std::time::Duration;

async fn serve_forever(shutdown: tokio::sync::watch::Receiver<bool>) {
    loop {
        if *shutdown.borrow() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    // дренаж: доработать текущие задачи, сохранить состояние
    println!("завершение: дренаж выполнен");
}

#[tokio::main]
async fn main() {
    let (tx, rx) = tokio::sync::watch::channel(false);
    let worker = tokio::spawn(serve_forever(rx));

    tokio::signal::ctrl_c().await.expect("обработчик сигнала");
    let _ = tx.send(true);
    let _ = tokio::time::timeout(Duration::from_secs(5), worker).await;
}
```

```console
$ docker run --rm -p 8080:8080 demo
^C$ docker stop demo
demo
```

Разберите по строкам:

- `tokio::signal::ctrl_c()` — обработчик сигналов завершения; в контейнере под Unix он же ловит `SIGTERM`, который шлёт `docker stop`;
- после сигнала — флаг в `watch`-канал: рабочие задачи дорабатывают текущие запросы (дренаж из урока 17.7);
- `timeout(5 сек)` — укладываемся в срок `docker stop` (по умолчанию 10 секунд): завершение до `SIGKILL`;
- если не уложиться — `SIGKILL`: размотки нет, `Drop` не выполняется, несохранённое состояние теряется.

## Практика

Задачи — в файле `practice/src/lesson_06.rs`. Проверка — из папки `m19-engineering/practice`: `cargo test lesson_06`. Крейты — стандартная библиотека. Задача 5 — со звёздочкой.

### Задача 1. Число этапов сборки

Напишите `dockerfile_stages(lines: &[&str]) -> usize`: сколько этапов `FROM` в Dockerfile, заданном списком строк.

**Ожидаемый результат:** строки с `FROM rust:1-bookworm AS builder` и `FROM scratch` — `2`; без `FROM` — `0`.

**Подсказка:** `filter` по `starts_with("FROM ")` и `count()`.

### Задача 2. Флаг проброса порта

Напишите `port_flag(inner: u16, outer: u16) -> String`: флаг `docker run` — `"-p {outer}:{inner}"` (слева порт машины, справа порт контейнера).

**Ожидаемый результат:** `port_flag(8080, 80)` — `"-p 80:8080"`.

**Подсказка:** `format!` с двумя числами через двоеточие.

### Задача 3. Последовательность остановки

Напишите `stop_sequence(timeout_secs: u32) -> String`: что делает `docker stop` — `"SIGTERM, ожидание {n} с, SIGKILL"`.

**Ожидаемый результат:** `stop_sequence(10)` — `"SIGTERM, ожидание 10 с, SIGKILL"`; `stop_sequence(3)` — `"SIGTERM, ожидание 3 с, SIGKILL"`.

**Подсказка:** `format!` с вставкой числа между двумя сигналами.

### Задача 4. Статический бинарник

Напишите `is_static(ldd_line: &str) -> bool`: статический ли бинарник по строке `ldd` — статический отвечает «not a dynamic executable».

**Ожидаемый результат:** `is_static("not a dynamic executable")` — `true`; `is_static("linux-vdso.so.1")` — `false`.

**Подсказка:** `contains("not a dynamic executable")`.

### Задача 5 со звёздочкой. Слои образа

Напишите `layer_count(instructions: &[&str]) -> usize`: сколько слоёв создадут инструкции Dockerfile. Слой создают `RUN`, `COPY` и `ADD` (начало строки, с пробелом после ключевого слова); остальные инструкции слоя не создают.

**Ожидаемый результат:** инструкции `FROM rust:1`, `WORKDIR /app`, `COPY . .`, `RUN cargo build`, `ENTRYPOINT ["demo"]` — `2`; пустой список — `0`.

**Подсказка:** для каждой строки — `starts_with` по трём ключевым словам; `matches!` на кортеже результатов.


## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Зачем многоэтапная сборка Docker?

а) чтобы собирать быстрее  
б) builder с тулчейном отдельно, финальный образ — только бинарник  
в) чтобы тесты шли в контейнере  
г) чтобы обойтись без rustup

**2.** Почему статический бинарник работает в `FROM scratch`?

а) он умеет всё сам  
б) не зависит ни от glibc, ни от других системных библиотек  
в) Docker подкладывает libc  
г) scratch содержит Debian

**3.** Каким кодом завершается контейнер после `SIGKILL`?

а) корректно сохраняет состояние  
б) без размотки: `Drop` не выполняется, состояние теряется  
в) перезапускается сам  
г) кодом 0

**4.** Какой сигнал шлёт `docker stop` первым?

а) `SIGKILL`  
б) `SIGTERM`  
в) `SIGINT`  
г) ничего

**5.** Сколько `docker stop` ждёт до `SIGKILL` по умолчанию?

а) 1 секунда  
б) 10 секунд  
в) 60 секунд  
г) бесконечно

**6.** Что означает `-p 8080:8080`?

а) два контейнера  
б) порт машины слева, порт контейнера справа  
в) порт контейнера слева  
г) это ошибка синтаксиса

**7.** Что означает PID 1 в контейнере?

а) процесс Docker  
б) ваш сервис — первый процесс, к нему приходят сигналы  
в) shell  
г) init-демон Debian

**8.** Какие инструкции создают слои образа?

а) только `FROM`  
б) `RUN`, `COPY`, `ADD`  
в) `ENTRYPOINT`  
г) все подряд

**9.** Почему `RUN rustup target add ..` ставят до `COPY . .`?

а) так красивее  
б) кеш Docker не пересобирает её при смене кода  
в) иначе Rust не запустится  
г) COPY это запрещает

**10.** Открытый вопрос. Опишите полный путь Rust-сервиса из урока 17.7 в контейнер: Dockerfile с многоэтапной сборкой (или musl + scratch), обработка `SIGTERM` через graceful shutdown, запуск с пробросом порта и что происходит при `docker stop`.

## Итоги

### Шпаргалка

| Инструкция / команда | Что делает |
|---|---|
| `FROM rust:1-bookworm AS builder` | этап сборки с тулчейном |
| `FROM debian:bookworm-slim` | лёгкий финальный образ, ~75 МБ |
| `FROM scratch` + musl | пустой образ и статический бинарник |
| `COPY --from=builder .. ..` | перенос артефакта между этапами |
| `RUN`, `COPY`, `ADD` | инструкции, создающие слои |
| `ENTRYPOINT ["demo"]` | запуск без shell: сигналы идут процессу |
| `docker build -t demo .` | сборка образа |
| `docker run --rm -p 8080:8080 demo` | запуск с пробросом порта |
| `docker stop` | `SIGTERM` → 10 секунд → `SIGKILL` |
| `tokio::signal::ctrl_c()` + дренаж | graceful shutdown под срок `docker stop` |

### Что вы теперь умеете

- [ ] писать многоэтапный Dockerfile для Rust и объяснять каждый слой;
- [ ] выбирать базовый образ: `debian-slim` против `scratch` с musl;
- [ ] объяснять PID 1 и цену необработанного `SIGTERM`;
- [ ] соединять graceful shutdown урока 17.7 со сроком `docker stop`;
- [ ] запускать контейнер с пробросом порта и читать Dockerfile;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Инструкции Dockerfile | [Docker: Dockerfile reference](https://docs.docker.com/reference/dockerfile/) |
| Образ rust | [Docker Hub: rust](https://hub.docker.com/_/rust) |
| Образ debian-slim | [Docker Hub: debian](https://hub.docker.com/_/debian) |
| Остановка контейнера | [Docker: `docker container stop`](https://docs.docker.com/reference/cli/docker/container/stop/) |
| Запуск и порты | [Docker: `docker container run`](https://docs.docker.com/reference/cli/docker/container/run/) |
| Graceful shutdown | [урок 17.7 «Наблюдаемость»](../m17-backend/07-observability.md) |
| musl-цель | [урок 19.5 «Кроссплатформенность»](05-cross-platform.md) |

---

<details><summary>Ответы на тест</summary>

**1.** б) — этап `builder` держит тулчейн и кеши cargo, финальный образ получает только бинарник через `COPY --from=builder`: меньше размер и поверхность атаки (урок 19.6).

**2.** б) — musl-бинарник статический: не зависит ни от glibc, ни от других библиотек, поэтому работает в пустом образе `scratch` (уроки 19.6 и 19.5).

**3.** б) — `SIGKILL` не разматывает стек: `Drop` не выполняется, несохранённое состояние теряется — поэтому сервис обязан успеть до него (урок 19.6).

**4.** б) — `docker stop` сначала шлёт `SIGTERM` — вежливую просьбу завершиться (урок 19.6).

**5.** б) — по умолчанию 10 секунд (`--stop-timeout`), затем `SIGKILL` (урок 19.6).

**6.** б) — `-p <порт машины>:<порт контейнера>` — публикация порта наружу (урок 19.6).

**7.** б) — ваш процесс в контейнере — PID 1: именно ему приходят `SIGTERM`/`SIGKILL`, и его поведение определяет завершение (урок 19.6).

**8.** б) — слои создают `RUN`, `COPY` и `ADD`; `FROM` задаёт базу, `ENTRYPOINT` — метаданные (урок 19.6).

**9.** б) — кеш Docker строится по порядку инструкций: установка цели не зависит от кода, поэтому её не пересобирают при каждой смене файлов (урок 19.6).

**10.** Развёрнутый ответ. Dockerfile: этап `builder` на `rust:1-bookworm` с `rustup target add musl` до `COPY . .`, `cargo build --release --target x86_64-unknown-linux-musl`; финальный слой — `FROM scratch` с одним статическим бинарником (либо `debian:bookworm-slim`, если бинарник динамический). Сигналы: в сервисе — `tokio::signal::ctrl_c()` (в контейнере ловит `SIGTERM`) и дренаж через `with_graceful_shutdown` (урок 17.7) с укладыванием в 10 секунд `docker stop`; `ENTRYPOINT` массивом без shell, чтобы сигналы шли процессу. Запуск: `docker build -t demo .`, затем `docker run --rm -p 8080:8080 demo`; при `docker stop` сервис дожимает текущие запросы и выходит с кодом 0 — без `SIGKILL` и потери состояния (уроки 19.6, 17.7 и 16.8).

</details>
