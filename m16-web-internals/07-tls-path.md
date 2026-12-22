# 16.7. TLS и путь запроса

**Модуль:** 16. Веб изнутри · **Урок 7 из 8**  
**Предыдущий урок:** [16.6. Собственный мини-фреймворк](06-mini-framework.md) · **Следующий:** [16.8. Производительность и устойчивость](08-performance.md)

## Цель урока

После этого урока вы сможете:

- решать, где завершается TLS: в приложении или в обратном прокси-сервере;
- поднимать HTTPS-сервер на `tokio-rustls` — с сертификатом из файлов и таймаутом рукопожатия;
- объяснять путь запроса от браузера до приложения — DNS, TCP, TLS, HTTP;
- выбирать протокол по ALPN: один порт, HTTP/1.1 и HTTP/2 рядом.

## Теория

### Кто шифрует трафик

В продакшене TLS чаще всего живёт не в приложении. Перед ним стоит **обратный прокси-сервер** — nginx, Envoy или облачный шлюз, — который владеет сертификатом, заканчивает TLS и дальше говорит с приложением обычным HTTP по замкнутой сети:

| | TLS у прокси-сервера | TLS в приложении |
|---|---|---|
| Сертификат | один, у прокси-сервера | у каждой службы |
| Приложение видит | HTTP по локальной сети | TLS-поток |
| Обновление сертификата | перезагрузка прокси-сервера | перезапуск служб |
| Сборка | без TLS-крейтов | с `rustls` |
| Когда выбирают | несколько служб за одним входом | служба сама выходит в сеть, нет прокси-сервера |

Правила не меняются от выбора: наш маршрутизатор из урока 16.6 реализует `Service<Request<Incoming>>`, а `hyper` — `serve_connection` поверх типажей чтения и записи. TLS-поток — это те же типажи, поэтому разница между «за прокси-сервером» и «с TLS» — одна обёртка вокруг сокета. Решение о размещении — про эксплуатацию, а не про код.

Урок 15.6 разобрал, что именно даёт TLS и как собирать клиент; здесь место TLS — в сервере.

### Сертификаты и ключи

Сертификат — открытая подписанная карточка: имя узла, срок действия, открытый ключ, подпись центра. На диске он лежит в формате PEM — текст с заголовками `BEGIN CERTIFICATE` — вместе с закрытым ключом `BEGIN PRIVATE KEY`. Крейт `rustls-pemfile` разбирает такие файлы: `certs()` отдаёт сертификаты, `pkcs8_private_keys()` — ключи.

Где брать сертификаты:

- **разработка** — самоподписанный: генерируется за секунду (`rcgen` или `openssl`), браузеры и `curl -k` его не примут без просьбы — доверия нет;
- **продакшен** — подписанный центром: Let's Encrypt выдаёт бесплатно и продлевает автоматически, прокси-серверы делают это сами.

ALPN — согласование протокола внутри рукопожатия TLS: сервер объявляет список (`h2`, затем `http/1.1`), клиент отвечает тем, что умеет, — выбор делает сервер по своему порядку предпочтений.

### Сервер: `TlsAcceptor`

Серверная конфигурация собирается из той же цепочки строителя, что и клиентская в уроке 15.6, — по документации `rustls`:

```rust,ignore
let certs = rustls_pemfile::certs(&mut cert_reader)
    .collect::<Result<Vec<_>, _>>()?;
let key = rustls_pemfile::pkcs8_private_keys(&mut key_reader)
    .next()
    .expect("есть ключ")?;

let config = rustls::ServerConfig::builder()
    .with_no_client_auth()
    .with_single_cert(certs, key)
    .expect("сертификат и ключ подходят");
```

Блок помечен `ignore`: это фрагмент функции; полный проект — в примере 1.

Порядок обязанностей зафиксирован типами-состояниями строителя: «проверять ли клиента» (`with_no_client_auth` — обычный случай), затем «какой сертификат предъявлять» (`with_single_cert`). Дальше включается Tokio:

```rust,ignore
let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
```

Блок помечен `ignore`: это фрагмент функции.

`TlsAcceptor::accept(сокет)` возвращает будущее рукопожатия; его результат — `TlsStream`, который реализует те же асинхронные типажи, что и `TcpStream`. Документация советует ограничить рукопожатие таймаутом (`tokio::time::timeout`) — клиент, молчащий посреди рукопожатия, не должен держать задачу вечно. Дальше знакомый маршрут: `TokioIo::new(tls_stream)` — и `serve_connection` из урока 16.4 работает с TLS, не зная об этом.

### Путь запроса

От клика до ответа запрос проходит четыре слоя, и каждый знает своё:

| Шаг | Кто знает | Что делает |
|---|---|---|
| DNS | имена | `example.org` превращается в адрес; ответ кэшируется у клиента и у провайдера |
| TCP | адреса и порты | соединение с `443`; рукопожатие, медленный старт |
| TLS | имена внутри сертификата | проверка сертификата и имени узла, согласование ключей и ALPN |
| HTTP | пути и методы | запрос и ответ уже внутри зашифрованного канала |

Сниффер в сети видит только шифр; «GET /secret» читает лишь тот, у кого есть ключи сеанса. Поэтому урок 16.2 советовал не печатать в журнал тела запросов: приложение — единственное место, где запрос существует в открытом виде, и журнал — это копия, о которой легко забыть.

> **Частая ошибка.** Проверять имя узла в обработчике и доверять заголовку `Host`. За прокси-сервером реальный узел — в заголовке `X-Forwarded-Host`, а `Host` подделывается любым клиентом. Имя узла знает TLS-рукопожатие (SNI) — до HTTP, до заголовков.

## Примеры

Крейты урока: `tokio-rustls` 0.26.6 (умолчания включают `aws_lc_rs`), `rustls-pemfile` 2.2.0; `rustls`, `hyper` и Tokio — из уроков 15.6, 16.4 и 16.6. Для запуска нужны два файла: самоподписанные сертификат и ключ в формате PEM (их делает `rcgen` или `openssl req -x509 -newkey rsa:2048 -nodes -days 30 -keyout key.pem -out cert.pem -subj "/CN=localhost"`). Команда установки показана один раз.

### Пример 1. HTTPS-сервер

```console
$ cargo add tokio-rustls rustls-pemfile
$ cargo add rustls --no-default-features --features std,aws_lc_rs,logging,tls12
```

```rust,ignore
use std::sync::Arc;

use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener as TokioListener;
use tokio_rustls::TlsAcceptor;

async fn hello(_: Request<Incoming>) -> Result<Response<FullBody>, Infallible> {
    Ok(Response::new(text("hello over TLS")))
}

type FullBody = http_body_util::Full<bytes::Bytes>;
type Infallible = std::convert::Infallible;

fn text(text: &str) -> Response<FullBody> {
    Response::new(FullBody::from(String::from(text)))
}

fn load_config() -> Result<rustls::ServerConfig, Box<dyn std::error::Error>> {
    let cert_file = std::fs::File::open("cert.pem")?;
    let key_file = std::fs::File::open("key.pem")?;
    let mut cert_reader = std::io::BufReader::new(cert_file);
    let mut key_reader = std::io::BufReader::new(key_file);

    let certs: Vec<_> = rustls_pemfile::certs(&mut cert_reader)
        .collect::<Result<Vec<_>, _>>()?;
    let key = rustls_pemfile::pkcs8_private_keys(&mut key_reader)
        .next()
        .expect("в key.pem есть ключ")?;

    Ok(rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .expect("сертификат и ключ подходят"))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = load_config()?;
    let acceptor = TlsAcceptor::from(Arc::new(config));

    let listener = TokioListener::bind("127.0.0.1:8443").await?;
    println!("HTTPS-сервер слушает 127.0.0.1:8443");

    loop {
        let (socket, _) = listener.accept().await?;
        let acceptor = acceptor.clone();
        tokio::task::spawn(async move {
            let handshake = acceptor.accept(socket);
            let guarded = tokio::time::timeout(std::time::Duration::from_secs(10), handshake);
            let tls = match guarded.await {
                Ok(Ok(tls)) => tls,
                Ok(Err(error)) => {
                    eprintln!("рукопожатие не удалось: {error}");
                    return;
                }
                Err(_) => {
                    eprintln!("рукопожатие молчало дольше десяти секунд");
                    return;
                }
            };
            let io = TokioIo::new(tls);
            let service = service_fn(hello);
            if let Err(error) = hyper::server::conn::http1::Builder::new()
                .serve_connection(io, service)
                .await
            {
                eprintln!("ошибка соединения: {error}");
            }
        });
    }
}
```

Запуск с самоподписанным сертификатом — `curl` должен согласиться не проверять цепочку:

```console
$ cargo run
HTTPS-сервер слушает 127.0.0.1:8443

$ curl -k https://localhost:8443/
hello over TLS
```

Разберите по строкам:

- `rustls_pemfile::certs(..)` и `pkcs8_private_keys(..)` — итераторы по файлу PEM; сертификатов может быть несколько (цепочка), ключ — один;
- цепочка `ServerConfig::builder().with_no_client_auth().with_single_cert(..)` — из документации `rustls`: сначала «клиент без сертификата», затем «наш сертификат»; типы-состояния не дают поменять шаги местами;
- `TlsAcceptor::from(Arc::new(config))` — конфигурация за общим `Arc`; сам `TlsAcceptor` дёшево клонируется — как `Router` из урока 16.6;
- `tokio::time::timeout(10 секунд, handshake)` — совет из документации `TlsAcceptor`: молчащий клиент не держит задачу;
- `TlsStream` заворачивается в `TokioIo` — дальше всё как в уроке 16.4: движок не различает обычный и шифрованный поток;
- `FullBody` и `Infallible` — псевдонимы, чтобы сигнатура обработчика читалась;
- в настоящем проекте за сертификатом — прокси-сервер или ACME-клиент, обновляющий файлы, а пути берутся из настроек.

### Пример 2. Один порт, два протокола

ALPN уже согласован в рукопожатии — осталось узнать его результат и выбрать движок. Добавим к примеру 1 объявление протоколов и выбор после рукопожатия.

В `load_config` перед возвратом конфигурации:

```rust,ignore
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
```

А обработка соединения различает согласованное:

```rust,ignore
        tokio::task::spawn(async move {
            let handshake = acceptor.accept(socket);
            let guarded = tokio::time::timeout(std::time::Duration::from_secs(10), handshake);
            let tls = match guarded.await {
                Ok(Ok(tls)) => tls,
                Ok(Err(error)) => {
                    eprintln!("рукопожатие не удалось: {error}");
                    return;
                }
                Err(_) => {
                    eprintln!("рукопожатие молчало дольше десяти секунд");
                    return;
                }
            };
            let (_, connection) = tls.get_ref();
            let alpn = connection
                .alpn_protocol()
                .map(|protocol| String::from_utf8_lossy(protocol).into_owned());
            println!("согласовано: {:?}", alpn.as_deref().unwrap_or("ничего"));

            let io = TokioIo::new(tls);
            let service = service_fn(hello);
            let result = match alpn.as_deref() {
                Some("h2") => hyper::server::conn::http2::Builder::new()
                    .serve_connection(io, service)
                    .await,
                _ => hyper::server::conn::http1::Builder::new()
                    .serve_connection(io, service)
                    .await,
            };
            if let Err(error) = result {
                eprintln!("ошибка соединения: {error}");
            }
        });
```

`curl` с HTTP/2 по TLS требует поддержки ALPN — она у него есть по умолчанию для HTTPS:

```console
$ cargo run
HTTPS-сервер слушает 127.0.0.1:8443
согласовано: "h2"
согласовано: "http/1.1"

$ curl -k --http2 https://localhost:8443/
hello over TLS
$ curl -k --http1.1 https://localhost:8443/
hello over TLS
```

Разберите по строкам:

- `alpn_protocols` — список сервера, «самый предпочтительный первым»: `h2` старше `http/1.1`;
- `tls.get_ref()` — пара «соединение TLS, сокет»; первое — `ServerConnection`, у которого и спрашивают согласованное;
- `alpn_protocol()` — `Option<&[u8]>`: `None` — клиент не просил ALPN, обычный HTTP/1.1;
- `String::from_utf8_lossy` — имя протокола приходит байтами (`b"h2"`), печатаем для человека;
- выбор движка — одна ветка: `http2::Builder` вместо `http1::Builder`; служба одна и та же — обработчик `hello` ничего не знает о версии;
- `curl --http2` против `--http1.1` — два клиента на одном порту; так живут настоящие серверы: один порт, обе версии, выбор в рукопожатии;
- это и есть то согласование, о котором говорил урок 16.1: `h2` было видимым только внутри TLS.

## Практика

Задачи — в файле `practice/src/lesson_07.rs`. Проверка — из папки `m16-web-internals/practice`: `cargo test lesson_07`. Новых крейтов нет: путь запроса, ALPN и сроки сертификатов — чистые функции. Задача 5 — со звёздочкой.

### Задача 1. Путь запроса

Напишите `steps_for(url: &str) -> Vec<Step>`, где `Step` — перечисление `Dns`, `Tcp`, `Tls`, `Http`: шаги запроса по адресу; у `http://` шага TLS нет, у `https://` он есть. DNS всегда первый, HTTP всегда последний.

**Ожидаемый результат:** `http://example.org/a` — `[Dns, Tcp, Http]`; `https://example.org/a` — `[Dns, Tcp, Tls, Http]`; адрес без схемы — пустой список.

**Подсказка:** `strip_prefix("http://")` и `strip_prefix("https://")` различают схемы; пустой список — `Vec::new()`.

### Задача 2. Срок сертификата

Напишите `is_valid_period(not_before: i64, not_after: i64, now: i64) -> bool`: сертификат действителен, если `now` лежит в интервале включительно — границы не считаются просрочкой.

**Ожидаемый результат:** интервал `1_000..=2_000`: `now` 1_500 — `true`; `now` 1_000 и 2_000 — `true`; `now` 999 — `false`; `now` 2_001 — `false`.

**Подсказка:** два сравнения с `&&`; границы — `>=` и `<=`.

### Задача 3. Где завершается TLS

Напишите `termination_choice(has_proxy: bool, is_https: bool) -> &'static str`: за прокси-сервером с HTTPS TLS завершает прокси-сервер; HTTPS без прокси-сервера — приложение; без HTTPS TLS не нужен вовсе.

**Ожидаемый результат:** `(true, true)` — «TLS завершает прокси-сервер»; `(false, true)` — «TLS завершает приложение»; `(true, false)` и `(false, false)` — «TLS не нужен».

**Подсказка:** `match (has_proxy, is_https)` по парам, как в маршрутах урока 16.2.

### Задача 4. Выбор ALPN

Напишите `alpn_pick(server: &[&str], client: &[&str]) -> Option<String>`: сервер предлагает список «самый предпочтительный первым», клиент — что умеет; результат — первый протокол из списка сервера, который есть у клиента; пересечения нет — `None`.

**Ожидаемый результат:** сервер `["h2", "http/1.1"]`, клиент `["http/1.1", "h2"]` — `"h2"`: порядок сервера важнее; сервер `["h2"]`, клиент `["http/1.1"]` — `None`; сервер `["http/1.1"]`, клиент `["h2", "http/1.1"]` — `"http/1.1"`.

**Подсказка:** внешний цикл — по серверу, внутренний — по клиенту; первый найденный — ответ.

### Задача 5 со звёздочкой. Движок по ALPN

Напишите `decide_protocol(alpn: Option<&str>) -> Protocol`, где `Protocol` — `Http1` и `Http2`: `"h2"` — `Http2`; `"http/1.1"` или `None` (клиент без ALPN) — `Http1`; любой другой протокол — `Http1` с осторожностью по умолчанию.

**Ожидаемый результат:** `Some("h2")` — `Http2`; `Some("http/1.1")` — `Http1`; `None` — `Http1`; `Some("h3")` — `Http1` (HTTP/3 живёт на QUIC, не в этом движке).

**Подсказка:** `match alpn` с образцами `Some("h2")`, `Some(_)` и `None`; это ветка из примера 2.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что делает обратный прокси-сервер с TLS?

а) ничего: шифрует приложение  
б) завершает TLS и говорит с приложением обычным HTTP по локальной сети  
в) передаёт шифрованные байты как есть  
г) выдаёт сертификаты клиентам

**2.** Какие файлы нужны HTTPS-серверу?

а) только сертификат  
б) только ключ  
в) сертификат и закрытый ключ в PEM  
г) список доверенных клиентов

**3.** Почему рукопожатие TLS оборачивают таймаутом?

а) рукопожатие стоит денег  
б) молчащий клиент не должен держать задачу вечно — так советует документация `TlsAcceptor`  
в) TLS не работает дольше десяти секунд  
г) для HTTP/2

**4.** Что знает TLS-рукопожатие про узел?

а) путь запроса  
б) имя узла — SNI, сверяется с сертификатом  
в) тело запроса  
г) куки

**5.** Что видит сниффер в сети между клиентом и HTTPS-сервером?

а) пути запросов  
б) заголовки  
в) шифрованные байты  
г) имена узлов никогда

**6.** Что такое ALPN?

а) сжатие заголовков  
б) согласование протокола внутри рукопожатия TLS  
в) новый метод HTTP  
г) кэш сертификатов

**7.** Сервер предлагает `["h2", "http/1.1"]`, клиент умеет `["http/1.1", "h2"]`. Что выберут?

а) `"h2"`: порядок сервера важнее  
б) `"http/1.1"`: порядок клиента важнее  
в) ничего: перечисление равно  
г) оба протокола

**8.** Какая часть сервера меняется при включении HTTP/2 рядом с HTTP/1.1?

а) обработчики  
б) выбор движка по ALPN — `http2::Builder` вместо `http1::Builder`  
в) маршруты  
г) сертификат

**9.** Самоподписанный сертификат в разработке отличается от продакшена тем, что…

а) шифрует слабее  
б) нет подписи доверенного центра: клиент не поверит без просьбы  
в) короче  
г) не работает на localhost

**10.** Открытый вопрос. Ваш сервис уезжает из ноутбука на сервер с доменом `app.example.org`. Опишите путь запроса браузера — DNS, TCP, TLS, HTTP — и где в этой цепочке вы поставите TLS: решите, будет ли прокси-сервер, откуда возьмётся сертификат и что изменится в сборке и журнале.

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `ServerConfig::builder().with_no_client_auth().with_single_cert(..)` | серверная конфигурация TLS |
| `rustls_pemfile::certs(..)`, `pkcs8_private_keys(..)` | чтение сертификатов и ключа из PEM |
| `TlsAcceptor::from(Arc::new(config))` | конфигурация за общим `Arc`, клонируется |
| `acceptor.accept(сокет)` + `tokio::time::timeout` | рукопожатие с ограничением времени |
| `config.alpn_protocols = vec![b"h2".., b"http/1.1"..]` | список протоколов сервера |
| `connection.alpn_protocol()` | согласовано в рукопожатии |
| `http2::Builder` против `http1::Builder` | движок выбирается по ALPN |
| DNS → TCP → TLS → HTTP | путь запроса; сниффер видит только шифр |

### Что вы теперь умеете

- [ ] выбирать между TLS у прокси-сервера и TLS в приложении — и объяснять последствия;
- [ ] поднимать HTTPS-сервер: файлы PEM, конфигурация `rustls`, таймаут рукопожатия;
- [ ] запускать HTTP/1.1 и HTTP/2 на одном порту через ALPN;
- [ ] называть путь запроса и знать, что на каждом слое видят;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| TLS в Tokio | [`tokio-rustls`](https://docs.rs/tokio-rustls/latest/tokio_rustls/) · [`TlsAcceptor`](https://docs.rs/tokio-rustls/latest/tokio_rustls/server/struct.TlsAcceptor.html) · [`TlsStream`](https://docs.rs/tokio-rustls/latest/tokio_rustls/enum.TlsStream.html) |
| Конфигурация | [`ServerConfig`](https://docs.rs/rustls/latest/rustls/server/struct.ServerConfig.html) · [`ConfigBuilder`](https://docs.rs/rustls/latest/rustls/struct.ConfigBuilder.html) — цепочка сервера и клиента |
| Файлы сертификатов | [`rustls-pemfile`](https://docs.rs/rustls-pemfile/latest/rustls_pemfile/) |
| Обратные прокси-серверы | [nginx: HTTPS-серверы](https://nginx.org/en/docs/http/configuring_https_servers.html) · [Cloudflare: туннели](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/get-started/create-remote-tunnel/) |
| Движки протоколов | [`http1::Builder`](https://docs.rs/hyper/latest/hyper/server/conn/http1/struct.Builder.html) · [`http2::Builder`](https://docs.rs/hyper/latest/hyper/server/conn/http2/struct.Builder.html) |

---

<details><summary>Ответы на тест</summary>

**1.** б) — прокси-сервер владеет сертификатом, заканчивает TLS и дальше говорит с приложением обычным HTTP по замкнутой сети.

**2.** в) — сертификат предъявляет открытый ключ, а доказать владение им может только закрытый ключ; оба в формате PEM.

**3.** б) — клиент, подключившийся и молчащий посреди рукопожатия, держал бы задачу вечно; таймаут превращает это в ошибку.

**4.** б) — SNI передаёт имя узла до HTTP; по нему сервер выбирает сертификат, а клиент сверяет его с сертификатом сервера. Пути и тела спрятаны шифром.

**5.** в) — всё после рукопожатия зашифровано; видны адреса, порты и размеры, но не содержание HTTP.

**6.** б) — ALPN — согласование версии протокола внутри рукопожатия TLS: сервер предлагает, клиент выбирает из его списка.

**7.** а) — выбор делает сервер по своему порядку предпочтений; клиентский список — лишь набор допустимого.

**8.** б) — служба одна: обработчик не знает о версии; движок выбирается по результату ALPN — это и есть пример 2.

**9.** б) — самоподписанный сертификат шифрует так же, но не подтверждён доверенным центром, поэтому клиент обязан явно согласиться доверять.

**10.** Развёрнутый ответ. Браузер спрашивает у DNS адрес `app.example.org`, соединяется по TCP с портом `443`, в рукопожатии TLS проверяет сертификат и имя узла, договаривается о ключах и ALPN, и только внутри канала идёт HTTP. Прокси-сервер стоит поставить: он завершает TLS, владеет сертификатом (Let's Encrypt продлит его сам), раздаёт traffic между версиями и держит порт, а приложение слушает обычный HTTP на локальном порту — сборка остаётся без TLS-крейтов, как в уроке 16.6. Сертификат — не в коде и не в репозитории: файлы на сервере, путь в настройках. Журнал приложения видит запросы уже после прокси-сервера, поэтому реальный адрес клиента — в `X-Forwarded-For`, а имя узла — в `X-Forwarded-Host`; доверять этим заголовкам можно, только если соединение пришло от прокси-сервера.

</details>
