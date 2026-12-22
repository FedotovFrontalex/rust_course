# 15.7. Кодогенерация и gRPC

**Модуль:** 15. Экосистема · **Урок 7 из 7**  
**Предыдущий урок:** [15.6. Криптография](06-cryptography.md) · **Следующий:** [Проект модуля](project.md)

## Цель урока

После этого урока вы сможете:

- объяснять, откуда в проекте берётся сгенерированный код и чем он отличается от макросов;
- читать файл схемы Protocol Buffers и предсказывать, какой Rust-код из него получится;
- кодировать и декодировать сообщения крейтом `prost` — с генерацией и без неё;
- собирать сервер и клиент gRPC на `tonic`: схема, `build.rs`, один сервис;
- выбирать коды состояния gRPC и понимать, чего gRPC стоит и чего не даёт.

## Теория

### Три способа получить код

Кодогенерация — это когда часть программы пишет не человек, а инструмент. В курсе вы уже встречали два её вида, а третий изучите сейчас.

| Способ | Когда работает | Что получает программист | Где в курсе |
|---|---|---|---|
| derive-макрос | во время компиляции каждого крейта | реализацию типажа для своего типа | Модуль 14, урок 15.1 (`serde`) |
| сценарий сборки `build.rs` | при сборке крейта, до компиляции его кода | файлы в каталоге `OUT_DIR`: код, константы, привязки к C | урок 8.4, урок 13.6 (`bindgen`) |
| генератор по схеме | при сборке или заранее, отдельно от Cargo | типы и заглушки клиента и сервера по описанию интерфейса | этот урок |

Все три решают одну задачу — не писать однообразный код руками, — но по-разному. Макрос видит только ваш тип и расширяется в тот же момент, что и остальной код. Сценарий сборки запускается до компиляции и может делать что угодно: вызвать чужой инструмент, прочитать файл, выполнить программу. Генератор по схеме получает на вход описание интерфейса в файле, который понимают и другие языки.

> **Почему так устроено.** Схема — единственный источник правды. Один файл `tasks.proto` описывает сервис для Go, Java, Python и Rust: каждая команда генерирует свой код из одной и той же схемы, и интерфейсы не разъезжаются. Проверить совместимость двух версий сервиса можно, не запуская ни одну из них, — сравнив схемы.

### Protocol Buffers за десять минут

Protocol Buffers (protobuf) — способ описать данные и записать их в байты, придуманный в Google. Описание живёт в файле `.proto`; его читает компилятор `protoc`, который выдаёт код для нужного языка.

Сообщение — набор пронумерованных полей:

```protobuf
syntax = "proto3";

package todo.v1;

message Task {
  uint64 id = 1;
  string title = 2;
  uint32 priority = 3;
  bool done = 4;
}
```

Строка `string title = 2` читается так: поле `title` имеет тип `string` и **номер 2**. В байты попадает не имя, а номер: `title` можно переименовать в `name`, и старые клиенты ничего не заметят; изменить номер — значит сломать всех, кто собран по прежней схеме.

Скалярные типы и их соответствие в Rust:

| В схеме | В Rust | В схеме | В Rust |
|---|---|---|---|
| `int32`, `sint32`, `sfixed32` | `i32` | `int64`, `sint64`, `sfixed64` | `i64` |
| `uint32`, `fixed32` | `u32` | `uint64`, `fixed64` | `u64` |
| `float` | `f32` | `double` | `f64` |
| `bool` | `bool` | `string` | `String` |
| `bytes` | `Vec<u8>` | перечисление | `i32` и одноимённый `enum` |

Целых типов больше, чем в Rust, потому что они по-разному записываются в байты: `int32` — переменной длины со сдвигом (отрицательные занимают 10 байт), `sint32` — зигзагом (отрицательные короткие), `fixed32` — всегда четыре байта. Для счётчиков и номеров берут `uint32` и `uint64`, для величин, которые бывают отрицательными, — `sint32` и `sint64`.

Поля дополняются модификаторами:

| Запись в схеме | Тип в Rust (proto3) | Смысл |
|---|---|---|
| `string title = 2;` | `String` | скаляр: значения по умолчанию (`""`, `0`, `false`) в байты не попадают |
| `optional uint32 age = 3;` | `Option<u32>` | наличие поля различимо: `Some(0)` и `None` — разные вещи |
| `repeated string tags = 4;` | `Vec<String>` | любое число значений, порядок сохраняется |
| `map<string, uint32> counts = 5;` | `HashMap<String, u32>` | словарь |
| `Task parent = 6;` | `Option<Task>` | вложенное сообщение |
| `oneof contact { string email = 6; string phone = 7; }` | `Option<task::Contact>` | ровно одна из альтернатив |

Сообщения вкладываются друг в друга и содержат перечисления, а `package` задаёт пространство имён: в Rust пакет `todo.v1` превращается в модуль `todo::v1`.

Сервис — набор методов, которые можно вызвать по сети:

```protobuf
service Tasks {
  rpc Add (AddRequest) returns (Task);
  rpc Watch (WatchRequest) returns (stream Task);
  rpc Upload (stream Chunk) returns (UploadResult);
  rpc Chat (stream Note) returns (stream Note);
}
```

По слову `stream` в параметре или в результате различают четыре вида вызова:

| Вид | Что течёт | Пример |
|---|---|---|
| унарный | один запрос → один ответ | `Add`: обычный вызов функции |
| поток с сервера | запрос → поток ответов | `Watch`: уведомления об изменениях |
| поток на сервер | поток запросов → ответ | `Upload`: файл по частям |
| двунаправленный | два потока одновременно | `Chat`: переписка |

> **Запомните.** Номера полей — навсегда. Новые поля добавляют со следующими свободными номерами, старые не переносят и не переиспользуют; вместо удаления поле помечают `reserved`, чтобы номер случайно не заняли снова.

### Как сообщение выглядит в байтах

Каждое записанное поле — это ключ и значение. Ключ — одно число: номер поля, сдвинутый на три бита влево, плюс тип значения (wire type):

| Wire type | Как записано значение | Какие поля |
|---|---|---|
| 0 | переменной длины (varint) | целые, `bool`, перечисления |
| 1 | ровно 8 байт | `fixed64`, `sfixed64`, `double` |
| 2 | длина, потом байты | `string`, `bytes`, вложенные сообщения, упакованные списки |
| 5 | ровно 4 байта | `fixed32`, `sfixed32`, `float` |

Varint записывает число семибитными группами: в каждом байте младшие семь бит — часть числа, старший бит говорит, есть ли ещё байт. Числа до 127 занимают один байт, 128 — уже два.

```text
08 96 01
```

Так записывается поле 1 типа `int64` со значением 150: `08` — ключ (`1 << 3 | 0`), `96 01` — 150 двумя байтами. Отсюда два практических следствия. Поля с номерами 1–15 дают однобайтовый ключ, поэтому их оставляют самым частым полям. А декодер, встретив незнакомый номер, просто пропускает поле — так старый клиент читает данные от нового сервера.

> **Частая ошибка.** Изменить тип существующего поля. Некоторые перемены совместимы (`int32` → `int64`), другие молча портят данные: `int64` → `int32` отсекает старшие биты, а замена числа на `string` делает сообщение нечитаемым. Нужно поле другого типа — добавьте новое.

> **Совет.** Кодирование предсказуемо: `encode_to_vec()` выдаёт одни и те же байты для одних и тех же значений. Тест с точными байтами (задача 1 практикума) сразу замечает, когда схема изменилась не так, как вы думали.

### `prost`: что получается на выходе

`prost` — реализация Protocol Buffers на Rust. Она генерирует обычные структуры с открытыми полями, без геттеров и сеттеров, а кодирование и декодирование задаётся атрибутами:

```rust,ignore
/// Задача из пакета `todo.v1`.
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct Task {
    #[prost(uint64, tag = "1")]
    pub id: u64,
    #[prost(string, tag = "2")]
    pub title: ::prost::alloc::string::String,
    #[prost(uint32, tag = "3")]
    pub priority: u32,
    #[prost(bool, tag = "4")]
    pub done: bool,
}
```

Блок помечен `ignore`: это фрагмент сгенерированного кода — показано, что именно пишет генератор.

Разберите по строкам:

- `#[derive(Clone, PartialEq, ::prost::Message)]` — типаж `Message` даёт кодирование и декодирование; заодно структура получает `Default` и `Debug`;
- `#[prost(uint64, tag = "1")]` — тип поля в схеме и его номер; всё остальное — обычная структура;
- `::prost::alloc::string::String` — генератор пишет полные пути, потому что не знает, что подключено в вашем файле; это обычный `String`.

Остальные правила перевода:

| В схеме | В Rust |
|---|---|
| `package todo.v1;` | модуль `todo::v1` в файле `todo.v1.rs` |
| `enum Status { NEW = 0; }` | поле `i32`, рядом `enum Status`, методы `status()` и `set_status()`, `Status::try_from(число)` |
| вложенное сообщение или перечисление | подмодуль с именем родителя |
| `oneof` | `Option<перечисление>` в поле, варианты — в одноимённом подмодуле |
| `google.protobuf.Timestamp` и другие известные типы | крейт `prost-types` |
| комментарий `//` над полем | doc-комментарий над полем |

Поле перечисления хранится как `i32` не случайно: стандарт требует, чтобы сообщение с неизвестным значением перечисления читалось без ошибки. Число сохраняется как есть, а метод `status()` вернёт значение по умолчанию, если число не распознано.

> **Почему так устроено.** В отличие от JSON (урок 15.1), protobuf не описать через типажи общего назначения: полю нужен номер, а соответствие типов не однозначное — `Vec<i32>` получается из шести разных записей в схеме. Поэтому `prost` просит атрибут на каждом поле и не использует `serde`.

### Сообщение без генератора

Атрибуты `#[prost(…)]` работают на любом типе — генератор не обязателен:

```rust,ignore
#[derive(Clone, PartialEq, prost::Message)]
struct Point {
    #[prost(int64, tag = "1")]
    x: i64,
    #[prost(int64, tag = "2")]
    y: i64,
}

let bytes = point.encode_to_vec();
let copy = Point::decode(bytes.as_slice())?;
```

Блок помечен `ignore`: это фрагмент функции, возвращающей `Result`; `point` — значение `Point`, созданное выше.

Разберите по строкам:

- `tag = "1"` — номер можно не писать: тогда поля нумеруются по порядку с единицы, а `tag` нужен там, где в схеме есть пропуски;
- `encode_to_vec()` — сообщение в `Vec<u8>` без ограничителя длины;
- `Point::decode(буфер)` — читает сообщение целиком; принимает всё, что реализует `Buf` из крейта `bytes`, например `&[u8]`.

Методы типажа `Message`, которые нужны чаще всего:

| Метод | Что делает |
|---|---|
| `encode_to_vec()`, `encode(&mut буфер)` | кодирует сообщение |
| `encoded_len()` | даёт длину в байтах — чтобы выделить буфер нужного размера |
| `decode(буфер)` | читает сообщение из байт |
| `encode_length_delimited_to_vec()`, `decode_length_delimited(буфер)` | то же с префиксом длины — так сообщения записывают одно за другим в файл или поток |
| `clear()` | сбрасывает все поля к значениям по умолчанию |

> **Запомните.** Сообщение `prost` — это данные, а не поведение. Крейт не строит по схеме методов и проверок не делает: `uint32 priority = 3` означает лишь «это число», а не «приоритет от 1 до 5». Проверки пишут в коде сервиса и сообщают о нарушении кодом состояния gRPC.

### Сборка: `build.rs`, `protoc` и `OUT_DIR`

Генерация запускается сценарием сборки. Три шага:

1. Зависимости: `prost` и `tonic-prost` — обычные, `tonic-prost-build` — в `[build-dependencies]` (урок 8.4).
2. Сценарий `build.rs` в корне крейта вызывает генератор.
3. Код подключает результат макросом `tonic::include_proto!`.

```console
$ cargo add prost tonic tonic-prost
$ cargo add --build tonic-prost-build
```

```rust,ignore
// build.rs
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::compile_protos("proto/todo/v1.proto")?;
    Ok(())
}
```

```rust,ignore
mod pb {
    tonic::include_proto!("todo.v1");
}
```

Блоки помечены `ignore`: это два файла одного крейта — сценарий сборки и модуль с результатом; полный проект собран в примерах 2 и 3.

Разберите по строкам:

- `build.rs` — Cargo выполняет сценарий до компиляции крейта; каталог для результатов называется `OUT_DIR` и доступен коду крейта через `env!("OUT_DIR")`;
- `compile_protos("proto/todo/v1.proto")` — читает схему, вызывает `protoc` и пишет в `OUT_DIR` файл `todo.v1.rs` с сообщениями, клиентом и сервером;
- `tonic::include_proto!("todo.v1")` — раскрывается в `include!(concat!(env!("OUT_DIR"), "/todo.v1.rs"))`: текст файла вставляется в модуль `pb`, как будто он написан здесь;
- `?` и `Result` в `main` — ошибка генерации останавливает сборку с сообщением генератора.

> **Частая ошибка.** Забыть, что генератору нужен `protoc`. С версии prost-build 0.11 компилятор не входит в крейт: его ставят отдельно (`apt install protobuf-compiler`, `brew install protobuf`, сборка с protobuf.dev), а нестандартный путь задают переменной окружения `PROTOC`. На сервере сборки и у каждого коллеги `protoc` должен быть, иначе проект не соберётся. Есть и путь без установки в систему: крейт `protobuf-src` собирает `protoc` из исходников, а результат генерации можно один раз сохранить в репозитории.

`tonic_prost_build::configure()` возвращает строитель с настройками:

| Метод | Что меняет |
|---|---|
| `build_server(false)`, `build_client(false)` | генерировать только ту сторону, которая нужна |
| `out_dir(путь)` | писать результат в репозиторий, а не в `OUT_DIR` |
| `file_descriptor_set_path(путь)` | сохранить описание схемы — его читает сервис отражения |
| `compile_well_known_types(true)` | генерировать известные типы Google вместо зависимости от `prost-types` |
| `compile_protos(&[файлы], &[каталоги])` | запускает генерацию; второй список — где искать импортируемые схемы |

> **Совет.** Загляните в сгенерированный файл: после сборки он лежит в `target/debug/build/<крейт>-<хеш>/out/`. Это обычный Rust без магии — его можно читать и отлаживать.

### `tonic`: gRPC поверх HTTP/2

gRPC — платформа удалённого вызова процедур: клиент вызывает метод сервера так, будто это локальная функция. Под капотом — HTTP/2 (в уроке 15.5 он был в списке возможностей `reqwest`): по одному соединению идут десятки параллельных вызовов, тело запроса — сообщение protobuf с пятибайтовым префиксом (признак сжатия и длина), а ошибка возвращается не кодом HTTP, а завершающими заголовками `grpc-status` и `grpc-message`.

`tonic` — реализация gRPC на Rust поверх `hyper` и `tokio`. В версии 0.14 крейты разделены по ролям: три обязательных и спутники по необходимости.

| Крейт | Роль | Раздел |
|---|---|---|
| `tonic` | ядро gRPC: сервер и клиент HTTP/2, TLS, коды состояния | `[dependencies]` |
| `tonic-prost` | кодек: превращает сообщения `prost` в байты и обратно | `[dependencies]` |
| `tonic-prost-build` | генератор клиента и сервера по `.proto` | `[build-dependencies]` |
| `tonic-health`, `tonic-reflection`, `tonic-web` | проверка здоровья, отражение, gRPC-Web для браузеров | по необходимости |

Версии сверены с crates.io: `tonic` и его спутники — 0.14.11, `prost` — 0.14.6. В версии 0.14 кодек отделён от ядра: сгенерированный код обращается к кодеку по пути, который задаёт `codec_path`, а в том же репозитории уже лежит кодек для другой реализации protobuf (`tonic-protobuf`), пока не опубликованный на crates.io.

Из одной схемы генератор выдаёт три вещи: структуры сообщений, модуль `tasks_client` с типом `TasksClient` и модуль `tasks_server` с типажом `Tasks` и обёрткой `TasksServer`. Сервис из схемы выше даёт такой типаж (имена методов переводятся в `snake_case`):

```rust,ignore
#[async_trait]
pub trait Tasks: Send + Sync + 'static {
    async fn add(&self, request: Request<AddRequest>) -> Result<Response<Task>, Status>;
    type WatchStream: Stream<Item = Result<Task, Status>> + Send + 'static;
    async fn watch(
        &self,
        request: Request<WatchRequest>,
    ) -> Result<Response<Self::WatchStream>, Status>;
    // …
}
```

Блок помечен `ignore`: это сокращённый фрагмент сгенерированного кода — убраны пути `tonic::` и документация, методы `upload` и `chat` опущены.

Для потока с сервера в типаже появляется связанный тип: у сервера выбирается реализация `Stream`, а клиенту всё равно, что за поток — он читает элементы через `Streaming<Task>`. Для потока на сервер параметр имеет тип `Request<Streaming<Chunk>>`.

> **Почему так устроено.** Генератор выдаёт типаж, а не готовый класс, потому что в Rust поведение добавляется реализацией типажа. Ваш сервис — обычная структура с полями (база данных, кэш, настройки), а методы — обычные асинхронные функции: их можно тестировать без сети, передавая `Request` напрямую. Атрибут `#[tonic::async_trait]` — переэкспорт крейта `async-trait` (урок 12.8).

> **Совет.** Экосистема protobuf в Rust меняется, и это видно по самим крейтам. `prost` помечен как пассивно поддерживаемый: его сопровождающий ждёт официальной реализации protobuf для Rust из проекта protobuf. `tonic` живёт в репозитории организации gRPC (`grpc/grpc-rust`), а его ядро отделено от кодека — рядом с `prost` может появиться другая реализация protobuf. Выбирая инструменты на годы, посмотрите, что написано в их README сегодня.

### Сервер и клиент

Обе стороны собираются из одних и тех же типов, а работа с ними — через несколько типов `tonic`:

| Часть | Что делает |
|---|---|
| `Request<T>` | сообщение и метаданные вызова (заголовки, адрес клиента, крайний срок); `into_inner()` достаёт `T` |
| `Response<T>` | сообщение и метаданные ответа; создаётся `Response::new(сообщение)` |
| `Status` | ошибка вызова: код и текст, например `Status::not_found("…")` |
| `TasksServer::new(сервис)` | превращает реализацию типажа в HTTP-службу |
| `Server::builder().add_service(..).serve(адрес)` | слушает адрес и обслуживает одну или несколько служб |
| `TasksClient::connect("http://[::1]:50051")` | соединяется с сервером и возвращает клиента |
| `client.add(запрос).await?` | вызывает метод: `?` превращает `Status` в ошибку, `into_inner()` достаёт ответ |

Потоки читаются как любой `Stream` (урок 12.6): `client.watch(..).await?.into_inner()` возвращает `Streaming<Task>`, из которого элементы достаются по одному.

### Коды состояния

Ошибки gRPC стандартизованы — их понимают клиенты на любом языке. Полезно знать самые ходовые:

| Код | Когда | Что делает клиент |
|---|---|---|
| `InvalidArgument` | запрос не прошёл проверку | исправляет запрос |
| `Unauthenticated` | нет или плохие учётные данные | проходит вход |
| `PermissionDenied` | учётные данные есть, прав нет | не повторяет |
| `NotFound` | объекта нет | не повторяет |
| `FailedPrecondition` | система не в том состоянии — например, задача уже завершена | не повторяет, пока состояние не изменится |
| `Aborted` | конфликт параллельных операций | повторяет всю операцию |
| `Unavailable` | сервис перегружен или недоступен | повторяет с паузой — как в уроке 15.5 |
| `DeadlineExceeded` | истёк крайний срок | повторяет, если операция идемпотентна |
| `Unimplemented` | метод не реализован | не вызывает |
| `Internal` | непредвиденная ошибка на сервере | сообщает разработчикам |

Конструкторы названы по кодам: `Status::invalid_argument("название пусто")`. У ошибки на стороне клиента есть методы `code()` и `message()`.

> **Запомните.** Не превращайте любую ошибку в `Internal`. Код — это контракт с клиентом: по `Unavailable` он повторит запрос, по `InvalidArgument` покажет сообщение пользователю. Ошибку базы данных возвращают как `Status::unavailable` или `internal`, а подробности пишут в журнал, а не в сообщение клиенту.

### Что ещё умеет `tonic`

| Задача | Инструмент |
|---|---|
| ограничить время вызова | `Server::builder().timeout(..)`, `Endpoint::timeout(..)`, `Request::set_timeout` |
| защититься от гигантских сообщений | лимит декодирования по умолчанию — 4 МиБ; настраивается методом `max_decoding_message_size` у клиента и сервера |
| пропустить вызовы через общую логику — журнал, аутентификацию | слои `tower`: `Server::builder().layer(..)`; перехватчики — `Interceptor` |
| добавить метаданные | `request.metadata()` и `metadata_mut()`: текстовые и бинарные значения, как заголовки HTTP |
| включить TLS | возможности `tls-ring` или `tls-aws-lc`, затем `ServerTlsConfig` и `ClientTlsConfig` |
| проверка здоровья для оркестратора | крейт `tonic-health`: стандартный сервис `grpc.health.v1` |
| показать схему инструментам вроде grpcurl | крейт `tonic-reflection`: сервер отдаёт описание своих методов |
| браузерные клиенты | крейт `tonic-web`: поддержка gRPC-Web |
| сжатие | возможности `gzip`, `deflate`, `zstd` |
| собрать несколько служб в одном сервере | `add_service` возвращает роутер на основе `axum` |

> **Частая ошибка.** Блокировать поток рантайма внутри метода: синхронное обращение к базе, `std::thread::sleep`, тяжёлая математика. У `tokio` рабочих потоков немного, и один такой вызов останавливает остальные (урок 12.3 — `spawn_blocking`).

> **Совет.** gRPC — не замена REST по умолчанию. Он даёт строгие контракты, потоки и производительность, но требует HTTP/2 от всей инфраструктуры, не работает в браузере без gRPC-Web и не отлаживается `curl`. Для публичного API его обычно оставляют внутренним — между своими сервисами.

## Примеры

Версии сверены с crates.io: `prost` 0.14.6, `tonic`, `tonic-prost` и `tonic-prost-build` 0.14.11. `tonic` нужен Rust 1.88 или новее. Пример 1 работает сразу; примерам 2 и 3 нужен установленный `protoc` — компилятор Protocol Buffers. Команда `cargo add` показана один раз перед программой.

### Пример 1. Сообщение без генератора

Структура с атрибутами кодируется в байты, читается обратно и записывается с префиксом длины.

```console
$ cargo add prost
```

```rust,ignore
use prost::Message;

#[derive(Clone, PartialEq, prost::Message)]
struct Task {
    #[prost(string, tag = "1")]
    title: String,
    #[prost(uint32, tag = "2")]
    priority: u32,
    #[prost(bool, tag = "3")]
    done: bool,
    #[prost(string, repeated, tag = "4")]
    tags: Vec<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let task = Task {
        title: String::from("выпустить релиз"),
        priority: 2,
        done: false,
        tags: vec![String::from("срочно"), String::from("инфра")],
    };
    let bytes = task.encode_to_vec();
    println!("байт: {}", bytes.len());
    println!("оценка до кодирования: {}", task.encoded_len());
    println!("первые байты: {:02x?}", &bytes[..3]);

    let restored = Task::decode(bytes.as_slice())?;
    println!("прочитано: {restored:?}");
    println!("совпали: {}", restored == task);

    let framed = task.encode_length_delimited_to_vec();
    let again = Task::decode_length_delimited(framed.as_slice())?;
    println!("с префиксом длины: {} байт", framed.len());
    println!("совпали: {}", again == task);
    Ok(())
}
```

```console
$ cargo run
байт: 59
оценка до кодирования: 59
первые байты: [0a, 1d, d0]
прочитано: Task { title: "выпустить релиз", priority: 2, done: false, tags: ["срочно", "инфра"] }
совпали: true
с префиксом длины: 60 байт
совпали: true
```

Разберите по строкам:

- `#[derive(Clone, PartialEq, prost::Message)]` — генератор не нужен: атрибуты на полях заменяют схему; `Default` и `Debug` приносит тот же атрибут;
- `tags: Vec<String>` с `repeated` — список строк, каждая записывается отдельно, со своей длиной;
- `encode_to_vec()` — 59 байт: 31 на название (ключ, длина и 29 байтов UTF-8), 2 на приоритет и 26 на два тега; `done: false` в байты не попал — значение по умолчанию;
- `encoded_len()` — та же цифра, вычисленная до кодирования;
- `0a 1d d0` — ключ поля 1 (`1 << 3 | 2` равно 10), длина 29 и первый байт буквы «в»;
- `Task::decode(bytes.as_slice())?` — читает сообщение целиком; `DecodeError` реализует `Error`, поэтому работает `?`;
- `encode_length_delimited_to_vec()` — перед сообщением записана его длина: 59 умещается в один байт, получается 60; так сообщения пишут в файл одно за другим.

### Пример 2. Схема и сервер

Проект с генерацией: схема, сценарий сборки и сервер, который хранит задачи в памяти. Понадобится `protoc` — компилятор Protocol Buffers; инструкции установки — на protobuf.dev.

```console
$ cargo new tasks && cd tasks
$ mkdir -p proto/todo
$ cargo add tonic tonic-prost prost tokio-stream
$ cargo add tokio --features macros,rt-multi-thread
$ cargo add --build tonic-prost-build
```

Файлы проекта:

```text
tasks/
  Cargo.toml
  build.rs
  proto/todo/v1.proto
  src/bin/server.rs
  src/bin/client.rs
```

Файлы в `src/bin/` Cargo собирает как отдельные программы: `cargo run --bin server` и `cargo run --bin client`.

Схема `proto/todo/v1.proto`:

```protobuf
syntax = "proto3";

package todo.v1;

// Список задач.
service Tasks {
  // Добавляет задачу и возвращает её с присвоенным номером.
  rpc Add (AddRequest) returns (Task);
  // Отмечает задачу выполненной.
  rpc Complete (CompleteRequest) returns (Task);
  // Отдаёт все задачи одну за другой.
  rpc List (ListRequest) returns (stream Task);
}

message AddRequest {
  string title = 1;
  uint32 priority = 2;
}

message CompleteRequest {
  uint64 id = 1;
}

message ListRequest {}

message Task {
  uint64 id = 1;
  string title = 2;
  uint32 priority = 3;
  bool done = 4;
}
```

Сценарий сборки `build.rs`:

```rust,ignore
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::compile_protos("proto/todo/v1.proto")?;
    Ok(())
}
```

Сервер `src/bin/server.rs`:

```rust,ignore
use std::collections::BTreeMap;
use std::sync::Mutex;

use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status, transport::Server};

use pb::tasks_server::{Tasks, TasksServer};
use pb::{AddRequest, CompleteRequest, ListRequest, Task};

mod pb {
    tonic::include_proto!("todo.v1");
}

#[derive(Default)]
struct TaskService {
    tasks: Mutex<BTreeMap<u64, Task>>,
}

#[tonic::async_trait]
impl Tasks for TaskService {
    async fn add(&self, request: Request<AddRequest>) -> Result<Response<Task>, Status> {
        let request = request.into_inner();
        if request.title.trim().is_empty() {
            return Err(Status::invalid_argument("название пусто"));
        }
        let mut tasks = self.tasks.lock().expect("мьютекс не отравлен");
        let id = tasks.last_key_value().map_or(0, |(id, _)| *id) + 1;
        let task = Task {
            id,
            title: request.title,
            priority: request.priority,
            done: false,
        };
        tasks.insert(id, task.clone());
        Ok(Response::new(task))
    }

    async fn complete(&self, request: Request<CompleteRequest>) -> Result<Response<Task>, Status> {
        let mut tasks = self.tasks.lock().expect("мьютекс не отравлен");
        let Some(task) = tasks.get_mut(&request.into_inner().id) else {
            return Err(Status::not_found("задача не найдена"));
        };
        task.done = true;
        Ok(Response::new(task.clone()))
    }

    type ListStream = ReceiverStream<Result<Task, Status>>;

    async fn list(
        &self,
        _request: Request<ListRequest>,
    ) -> Result<Response<Self::ListStream>, Status> {
        let (sender, receiver) = mpsc::channel(4);
        let tasks: Vec<Task> = {
            let tasks = self.tasks.lock().expect("мьютекс не отравлен");
            tasks.values().cloned().collect()
        };
        tokio::spawn(async move {
            for task in tasks {
                if sender.send(Ok(task)).await.is_err() {
                    break;
                }
            }
        });
        Ok(Response::new(ReceiverStream::new(receiver)))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = "[::1]:50051".parse()?;
    println!("сервер слушает {address}");
    Server::builder()
        .add_service(TasksServer::new(TaskService::default()))
        .serve(address)
        .await?;
    Ok(())
}
```

```console
$ cargo run --bin server
сервер слушает [::1]:50051
```

Разберите по строкам:

- `cargo add --build tonic-prost-build` — генератор нужен только при сборке, поэтому попадает в `[build-dependencies]`; `tokio-stream` оборачивает канал в поток;
- `package todo.v1` — имя пакета становится именем модуля и именем файла `todo.v1.rs`;
- `rpc List (…) returns (stream Task)` — слово `stream` в результате: в типаже появляется связанный тип `ListStream`;
- `mod pb { tonic::include_proto!("todo.v1"); }` — сгенерированный код оказывается в модуле `pb`: сообщения `pb::Task`, клиент `pb::tasks_client`, сервер `pb::tasks_server`;
- `TaskService` — обычная структура с состоянием: `BTreeMap` под мьютексом; атрибут `#[tonic::async_trait]` стоит и на типаже, и на реализации;
- `request.into_inner()` — достаёт сообщение из конверта; метаданные остались в `request` и больше не нужны;
- `Status::invalid_argument(..)` и `Status::not_found(..)` — ошибка возвращается как `Err`, а `tonic` сам превращает её в заголовки ответа;
- `tasks.last_key_value()` — последняя запись `BTreeMap`; для пустой карты `map_or(0, ..)` даёт ноль, номер новой задачи — на единицу больше;
- `let Some(task) = … else { return Err(..) }` — `let-else` (урок 3.5) достаёт изменяемую ссылку на задачу или выходит из метода с ошибкой;
- `ReceiverStream<Result<Task, Status>>` — канал `tokio`, обёрнутый в поток; элемент потока — задача или ошибка;
- `tokio::spawn` — задачи отправляет отдельное асинхронное задание, а метод сразу возвращает поток; `is_err()` означает, что клиент отключился;
- `_request` — подчёркивание в имени: параметр нужен для сигнатуры, но не используется;
- мьютекс `std` здесь уместен: ни в одном методе блокировка не удерживается через `await` — в `list` снимается фигурными скобками ещё до запуска задания.

### Пример 3. Клиент к тому же сервису

Новые зависимости не нужны: это вторая программа крейта `tasks`, и она подключает тот же сгенерированный код. Запустите сервер из примера 2 в одном терминале — клиент в другом.

Клиент `src/bin/client.rs`:

```rust,ignore
use pb::tasks_client::TasksClient;
use pb::{AddRequest, CompleteRequest, ListRequest};
use tokio_stream::StreamExt;
use tonic::transport::Channel;

mod pb {
    tonic::include_proto!("todo.v1");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let channel = Channel::from_static("http://[::1]:50051").connect().await?;
    let mut client = TasksClient::new(channel);

    let added = client
        .add(AddRequest {
            title: String::from("выпустить релиз"),
            priority: 2,
        })
        .await?
        .into_inner();
    println!("добавлена задача {}: «{}»", added.id, added.title);

    let done = client.complete(CompleteRequest { id: added.id }).await?.into_inner();
    println!("отмечена выполненной: {}", done.done);

    let missing = client.complete(CompleteRequest { id: 99 }).await;
    match missing {
        Ok(_) => println!("неожиданный успех"),
        Err(status) => println!("нет такой: {:?} — {}", status.code(), status.message()),
    }

    let mut stream = client.list(ListRequest {}).await?.into_inner();
    let mut total = 0;
    while let Some(task) = stream.next().await {
        let task = task?;
        total += 1;
        println!("в списке задача {}: «{}»", task.id, task.title);
    }
    println!("всего: {total}");
    Ok(())
}
```

```console
$ cargo run --bin client
добавлена задача 1: «выпустить релиз»
отмечена выполненной: true
нет такой: NotFound — задача не найдена
в списке задача 1: «выпустить релиз»
всего: 1
```

Разберите по строкам:

- `Channel::from_static("http://[::1]:50051")` — адрес соединения; `connect().await?` устанавливает соединение и возвращает `Channel`;
- `TasksClient::new(channel)` — клиент над готовым каналом; `TasksClient::connect("http://[::1]:50051")` делает то же одним вызовом;
- `client.add(AddRequest { .. })` — запрос передаётся сообщением: типы запросов реализуют `IntoRequest`, оборачивать в `Request::new` не обязательно;
- `.await?.into_inner()` — вызов возвращает `Response<Task>`: `?` достаёт ошибку `Status`, `into_inner()` — сообщение;
- `match missing { .. }` — ошибку проверяют без `unwrap_err`: у `Response` нет `Debug`, и `unwrap_err` не соберётся; `status.code()` даёт код, `status.message()` — текст;
- `client.list(ListRequest {}).await?.into_inner()` — поток `Streaming<Task>`; метод называется `list`, хотя в схеме `List`: генератор переводит имена в `snake_case`;
- `while let Some(task) = stream.next().await` — элементы достаются по одному; каждый — `Result<Task, Status>`, поэтому `task?`;
- `mod pb { .. }` — тот же модуль, что в сервере: обе программы одного крейта делят один сгенерированный файл.

Проверьте себя: запустите клиент дважды подряд — сервер помнит задачи, и второй запуск напечатает `добавлена задача 2`, а в списке окажутся две задачи.

## Практика

Задачи — в файле `practice/src/lesson_07.rs`. Проверка — из папки `m15-ecosystem/practice`: `cargo test lesson_07`. В `Cargo.toml` практикума появились `prost` и `tonic` без возможностей по умолчанию: задачам нужны только типаж `Message` и типы `Status` и `Code`.

Схема, `protoc` и сеть не нужны: разбор формата protobuf, рамка сообщения gRPC и коды состояния проверяются на байтах и на типах `tonic`. Задача 5 — со звёздочкой.

### Задача 1. Точка в байтах

Напишите `encode_point(x: i64, y: i64) -> Vec<u8>` и `decode_point(bytes: &[u8]) -> Result<Point, prost::DecodeError>`: структура `Point` с атрибутами `prost` уже описана в файле задач.

**Ожидаемый результат:** `encode_point(1, 2)` даёт байты `08 01 10 02`; `encode_point(0, 7)` — `10 07`; `encode_point(0, 0)` — пустой вектор; `encode_point(150, 0)` — `08 96 01`; `decode_point` читает то, что записал `encode_point`, а на обрыве `[0x08]` возвращает ошибку.

**Подсказка:** `Point { x, y }.encode_to_vec()` и `Point::decode(bytes)`; без строки `use prost::Message;` методов типажа не видно.

### Задача 2. Рамка сообщения gRPC

Напишите `frame(payload: &[u8]) -> Vec<u8>` — рамку длины gRPC: один байт признака сжатия (ноль), четыре байта длины `payload` старшими разрядами вперёд и сами данные. И `payload(frame: &[u8]) -> Result<&[u8], FrameError>`: проверяет рамку и возвращает данные.

**Ожидаемый результат:** `frame(b"abc")` даёт `00 00 00 00 03 61 62 63`; для 300 байт данных длина записывается как `00 00 01 2C`; `payload` возвращает `b"abc"` из рамки выше и даёт `Short` для трёх байт, `Compressed(1)` для рамки с первым байтом `01` и `Length(3)` для рамки, где заявлены три байта, а после заголовка один.

**Подсказка:** `u32::to_be_bytes` и `u32::from_be_bytes`; длину и признак удобно достать образцом-срезом `[flag, a, b, c, d, rest @ ..]` в `let-else`.

### Задача 3. Код состояния

Напишите `status_for(failure: Failure) -> Status`: `BlankTitle` — `invalid_argument` с текстом «название пусто», `NotFound` — `not_found` («задача не найдена»), `StorageDown` — `unavailable` («хранилище недоступно»), `NotSignedIn` — `unauthenticated` («нужен вход»). И `retryable(code: Code) -> bool`: `true` только для `Unavailable`.

**Ожидаемый результат:** коды и тексты как перечислено; `retryable(Code::Unavailable)` — `true`; для `NotFound`, `InvalidArgument` и `Unauthenticated` — `false`.

**Подсказка:** конструкторы `tonic::Status::invalid_argument(..)` и остальные названы по кодам; коды сравниваются через `==`.

### Задача 4. Varint руками

Напишите `encode_varint(value: u64) -> Vec<u8>` и `decode_varint(bytes: &[u8]) -> Result<u64, VarintError>`: число в семибитных группах и обратно. Байты после числа игнорируются; пустой ввод даёт `Empty`, оборванный последний байт — `Truncated`, число длиннее десяти байт — `TooLong`.

**Ожидаемый результат:** 0 → `00`; 127 → `7F`; 128 → `80 01`; 150 → `96 01`; 300 → `AC 02`; `u64::MAX` — десять байт; `decode_varint(&[0x96, 0x01, 0x00])` — `Ok(150)`; `decode_varint(&[0x96])` — `Err(Truncated)`.

**Подсказка:** младшие семь бит — `value & 0x7F`, бит продолжения — `0x80`, следующий разряд — `value >>= 7`; при чтении очередная группа сдвигается на `7 * index`.

### Задача 5 со звёздочкой. Ключ поля

Напишите `wire_key(field: u32, wire_type: u8) -> Vec<u8>` — varint числа `(field << 3) | wire_type` — и `read_key(bytes: &[u8]) -> Result<(u32, u8, usize), VarintError>`: номер поля, тип значения и число прочитанных байт. Нулевой номер поля даёт `ZeroField`.

**Ожидаемый результат:** `wire_key(1, 0)` — `08`; `wire_key(1, 2)` — `0A`; `wire_key(16, 2)` — `82 01`; `read_key(&[0x82, 0x01])` — `Ok((16, 2, 2))`; `read_key(&[0x06])` — `Err(ZeroField)`; первый байт `encode_point(300, 5)` — ключ поля 1, четвёртый — ключ поля 2.

**Подсказка:** ключ — тот же varint, его кодирует задача 4; номер — `key >> 3`, тип — `key & 7`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что попадает в байты protobuf вместо имени поля?

а) имя латиницей  
б) тип значения  
в) длина поля  
г) номер поля

**2.** Поле `optional uint32` в proto3 превращается в Rust в:

а) `u32`  
б) `Option<u32>`  
в) `Vec<u32>`  
г) `bool`

**3.** Зачем генератору `prost-build` нужен `protoc`?

а) он компилирует Rust-код в машинный  
б) он скачивает крейты  
в) он разбирает `.proto` в описание, из которого `prost-build` пишет Rust  
г) он запускает тесты схемы

**4.** Где лежит результат работы `build.rs`?

а) в каталоге `OUT_DIR`  
б) в каталоге `target/proto`  
в) в каталоге `src/generated`  
г) в домашнем каталоге Cargo

**5.** Что делает `tonic::include_proto!("todo.v1")`?

а) загружает схему по сети при запуске  
б) вставляет текст сгенерированного файла в модуль  
в) скачивает крейт `tonic`  
г) создаёт файл `todo.v1.proto`

**6.** Сервер вернул `Unavailable`. Как поступит клиент?

а) исправит запрос  
б) пройдёт вход заново  
в) ничего не сделает: ошибка окончательная  
г) повторит вызов с паузой

**7.** Как забрать сообщение из `Request<Task>`, освободив конверт?

а) `request.metadata()`  
б) `request.remote_addr()`  
в) `request.into_inner()`  
г) `request.set_timeout(..)`

**8.** Почему поле перечисления в сообщении `prost` — это `i32`?

а) неизвестное значение перечисления должно читаться без ошибки  
б) так экономится память  
в) `prost` не умеет генерировать перечисления  
г) так требует HTTP/2

**9.** Что из этого блокирует рабочий поток рантайма?

а) `await` на канале `tokio`  
б) синхронный запрос к базе внутри метода сервиса  
в) `tokio::spawn`  
г) чтение элемента из `Streaming`

**10.** Открытый вопрос. Сервис `Orders` работает год. Нужно добавить поле «комментарий» и перестать пользоваться полем «промокод». Опишите изменения в схеме, в коде и порядок выкладки, чтобы старые клиенты продолжили работать, — и какие коды состояния вернуть за пустой комментарий, недоступную базу и неизвестный номер заказа.

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `#[derive(Clone, PartialEq, prost::Message)]`, `#[prost(тип, tag = "номер")]` | сообщение protobuf на своей структуре |
| `.encode_to_vec()`, `Message::decode(байты)` | кодирование и декодирование |
| `.encode_length_delimited_to_vec()`, `decode_length_delimited(байты)` | то же с префиксом длины |
| `tonic_prost_build::compile_protos("путь.proto")?` | генерация в `build.rs`; нужен `protoc` |
| `mod pb { tonic::include_proto!("пакет"); }` | подключение сгенерированного кода |
| `#[tonic::async_trait] impl Tasks for Сервис { .. }` | сервер: реализация типажа |
| `request.into_inner()`, `Response::new(сообщение)` | достать запрос, собрать ответ |
| `Status::not_found("…")`, `status.code()`, `status.message()` | ошибки вызова |
| `Server::builder().add_service(..).serve(адрес).await` | запуск сервера |
| `TasksClient::connect("http://[::1]:50051").await?` | клиент |
| связанный тип `..Stream` + `ReceiverStream` | поток с сервера |
| varint: `value & 0x7F`, `value >>= 7`; ключ: `field << 3` плюс `wire_type` | формат в байтах |

### Что вы теперь умеете

- [ ] читать `.proto` и предсказывать структуру сгенерированного кода;
- [ ] кодировать и декодировать сообщения `prost` — со схемой и без неё;
- [ ] собирать проект с `build.rs`, `protoc` и `tonic-prost-build`;
- [ ] писать сервер и клиент gRPC: унарные методы, поток с сервера, коды состояния;
- [ ] объяснять формат protobuf в байтах и находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Формат protobuf | [Язык proto3](https://protobuf.dev/programming-guides/proto3/) · [Кодировка](https://protobuf.dev/programming-guides/encoding/) · [Установка `protoc`](https://protobuf.dev/downloads/) |
| gRPC | [Введение](https://grpc.io/docs/what-is-grpc/introduction/) · [Основные понятия](https://grpc.io/docs/what-is-grpc/core-concepts/) · [Коды состояния](https://grpc.io/docs/guides/status-codes/) |
| `prost` | [`prost`](https://docs.rs/prost/latest/prost/) · [`Message`](https://docs.rs/prost/latest/prost/trait.Message.html) · [`prost-build`](https://docs.rs/prost-build/latest/prost_build/) |
| `tonic` | [`tonic`](https://docs.rs/tonic/latest/tonic/) · [`tonic-prost-build`](https://docs.rs/tonic-prost-build/latest/tonic_prost_build/) · [`Server`](https://docs.rs/tonic/latest/tonic/transport/server/struct.Server.html) · [`Channel`](https://docs.rs/tonic/latest/tonic/transport/struct.Channel.html) |
| Запрос, ответ, ошибка | [`Status`](https://docs.rs/tonic/latest/tonic/struct.Status.html) · [`Code`](https://docs.rs/tonic/latest/tonic/enum.Code.html) · [`Request`](https://docs.rs/tonic/latest/tonic/struct.Request.html) · [`metadata`](https://docs.rs/tonic/latest/tonic/metadata/index.html) |
| Спутники `tonic` | [`tonic-health`](https://docs.rs/tonic-health/latest/tonic_health/) · [`tonic-reflection`](https://docs.rs/tonic-reflection/latest/tonic_reflection/) · [`tonic-web`](https://docs.rs/tonic-web/latest/tonic_web/) |
| Cargo | [Сценарии сборки](https://doc.rust-lang.org/cargo/reference/build-scripts.html) |
| Репозитории | [`grpc/grpc-rust`](https://github.com/grpc/grpc-rust) · [`tokio-rs/prost`](https://github.com/tokio-rs/prost) · [protobuf для Rust](https://github.com/protocolbuffers/protobuf/tree/main/rust) |

---

<details><summary>Ответы на тест</summary>

**1.** г) — в байты попадает номер поля, поэтому поле можно переименовать, но нельзя перенумеровать.

**2.** б) — `optional` отличает «поле не задано» от нуля: `Option<u32>`. Без модификатора скаляр был бы просто `u32`.

**3.** в) — `protoc` разбирает схему в промежуточное описание, а `prost-build` пишет по нему Rust. С версии prost-build 0.11 компилятор не входит в крейт, и его ставят отдельно.

**4.** а) — Cargo выполняет сценарий до компиляции крейта и выделяет ему каталог `OUT_DIR`; код крейта обращается к нему через `env!("OUT_DIR")`.

**5.** б) — макрос раскрывается в `include!` файла `todo.v1.rs` из `OUT_DIR`: сгенерированный текст становится частью вашего модуля.

**6.** г) — `Unavailable` описывает временное состояние: клиент повторяет вызов с паузой. Текст сообщения пользователю показывать не нужно.

**7.** в) — `into_inner()` забирает сообщение по значению. `metadata()` и `remote_addr()` дают только служебные данные, `set_timeout` задаёт крайний срок.

**8.** а) — стандарт требует читать неизвестные значения перечисления; число сохраняется в поле `i32`, а метод-аксессор вернёт значение по умолчанию.

**9.** б) — синхронный вызов занимает рабочий поток целиком. Остальное — асинхронные операции: они приостанавливают задачу, а не поток.

**10.** Развёрнутый ответ. Схема: поле «комментарий» получает следующий свободный номер; поле «промокод» не удаляется и не меняет номер и тип — его номер и имя помечают `reserved`, чтобы их не заняли снова. Код: сервер учится читать оба поля и отвечать по новым правилам; старые клиенты продолжают присылать прежние сообщения, новые — уже с комментарием. Порядок выкладки: сначала сервер, понимающий обе версии, затем клиенты по мере обновления; убрать поле из схемы можно, только когда старых клиентов не осталось. Коды: пустой обязательный комментарий — `InvalidArgument` с понятным текстом; недоступная база — `Unavailable`, чтобы клиент повторил; неизвестный номер заказа — `NotFound`. В сообщениях — только то, что поможет клиенту, а внутренние подробности — в журнал.

</details>
