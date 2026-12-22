# 16.5. Абстракция `Service` из Tower

**Модуль:** 16. Веб изнутри · **Урок 5 из 8**  
**Предыдущий урок:** [16.4. Библиотеки `http` и `hyper`](04-http-hyper.md) · **Следующий:** [16.6. Собственный мини-фреймворк](06-mini-framework.md)

## Цель урока

После этого урока вы сможете:

- объяснять типаж `Service`: два метода, три связанных типа и договор между ними;
- писать службу и обёртку-слой над ней — логирование, таймаут, ограничение частоты;
- понимать обратное давление: кто, когда и почему проверяет готовность;
- видеть, где этот типаж стоит внутри `hyper`, `axum` и утилит крейта `tower`.

## Теория

### Служба: асинхронная функция с договором

Типаж `Service` из крейта `tower-service` — это «асинхронная функция из запроса в ответ», и больше ничего:

```rust,ignore
pub trait Service<Request> {
    type Response;
    type Error;
    type Future: Future<Output = Result<Self::Response, Self::Error>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>>;
    fn call(&mut self, req: Request) -> Self::Future;
}
```

Блок помечен `ignore`: это определение типажа из крейта `tower-service`.

Четыре строки описывают всю веб-разработку: `Response` — что возвращаем, `Error` — чем отказываем, `Future` — где живёт вычисление, `Request` — параметр типажа. Любая сетевая программа — служба: сервер обрабатывает запросы, клиент отправляет, а промежуточное ПО оборачивает одни службы в другие. Так работает и служба из урока 16.4, которую делает `service_fn`, и маршрутизатор `axum`.

Договор между двумя методами — самое важное:

- **`poll_ready`** — «можешь взять запрос?». Вызывающий обязан дождаться `Poll::Ready(Ok(()))` до `call`. Документация разрешает службе паниковать, если `call` пришёл без готовности: готовность — не вежливость, а часть контракта.
- **`call`** — «вот запрос»: немедленно возвращает будущий результат, а работа происходит когда-нибудь и где-нибудь. `&mut self` здесь не случайность: служба может вести учёт — счётчик, бюджет, очередь.

Зачем две фазы? Обратное давление: если служба занята (пул соединений кончился, очередь полна), она отвечает `Poll::Pending` — и вызывающий просто ждёт, не тратя память на запрос, который принять некуда. Так «дерево» обёрнутых служб проталкивает занятость снизу вверх.

### Первая служба

Минимальная служба на строках — приветствие:

```rust,ignore
struct Hello {
    prefix: String,
}

impl Service<String> for Hello {
    type Response = String;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<String, Infallible>>>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, name: String) -> Self::Future {
        let greeting = format!("{}{name}!", self.prefix);
        Box::pin(async move { Ok(greeting) })
    }
}
```

Блок помечен `ignore`: это фрагмент функции; полный проект — в примере 1.

Разберите по строкам:

- `Poll::Ready(Ok(()))` — служба всегда готова: приветствие не держит ресурсов;
- `Infallible` — ошибка, которой не бывает: служба не может отказать;
- `Pin<Box<dyn Future>>` — будущее «где-то в памяти»: та же конструкция `BoxStream` из урока 12.8; будущее забирает данные с собой;
- `call` берёт `&mut self`, но данные уезжают в будущее через `move` — служба остаётся готовой к следующему запросу.

### Слой: обёртка над службой

Промежуточное ПО — «сделай то же самое, но чуть вокруг»: запиши в журнал, засеки время, ограничь частоту. Такое поведение хочется писать один раз и вешать на любую службу. Для оборачивания есть типаж `Layer` из крейта `tower-layer`:

```rust,ignore
pub trait Layer<S> {
    type Service;
    fn layer(&self, inner: S) -> Self::Service;
}
```

Блок помечен `ignore`: это определение типажа из крейта `tower-layer`.

Слой — конфигурация, из которой делают обёртки: она живёт в самой структуре слоя, а `layer` надевает её на конкретную службу. Служба-обёртка реализует `Service` так, что каждый метод — либо «сделай своё, потом отдай внутреннему», либо «передай дальше»:

```rust,ignore
impl<S> Service<String> for LogService<S>
where
    S: Service<String>,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = S::Future;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), S::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: String) -> Self::Future {
        println!("[{}] запрос: {request}", self.target);
        self.inner.call(request)
    }
}
```

Блок помечен `ignore`: это фрагмент функции; `LogService` хранит `inner` и имя цели.

Три связанных типа у обёртки — те же, что у внутренней: логирование не меняет ни ответ, ни ошибку, ни будущее. Готовность передаётся без изменений — так занятость внутренней службы доходит до вызывающего. В `call` обёртка делает своё дело и вызывает внутреннюю службу; расширяющийся конвейер обёрток — то, что в `axum` называется «стеком слоёв».

### Таймаут как обёртка

Таймаут меняет ошибку — здесь и виден настоящий кусок работы промежуточного ПО:

```rust,ignore
fn call(&mut self, request: String) -> Self::Future {
    let fut = self.inner.call(request);
    let timeout = tokio::time::sleep(self.timeout);
    Box::pin(async move {
        tokio::select! {
            res = fut => res.map_err(|err| err.into()),
            _ = timeout => Err(Box::new(Expired) as _),
        }
    })
}
```

Блок помечен `ignore`: это фрагмент функции; `Expired` — собственная ошибка таймаута, а полный проект — в примере 2.

- `select!` (урок 12.4) гонит два будущего наперегонки: ответ внутренней службы и `sleep`;
- кто пришёл первым, тот и побеждает; при таймауте будущее внутренней службы бросается — и TCP-соединение за ним закрывается (поведение отмены из документации `hyper`);
- ошибка обёртки — `Box<dyn Error + Send + Sync>`: своя `Expired` или чужая от внутренней службы; типы должны совпасть, поэтому чужая конвертируется через `Into`;
- `poll_ready` передаёт готовность внутренней службы, ошибку — тоже через `Into`.

Это почти дословно пример из документации `tower-service`: типаж придуман так, что таймаут не знает ни про HTTP, ни про то, клиент перед ним или сервер.

### Ограничение частоты

Ещё одна классическая обёртка — лимит: у службы есть бюджет, каждый запрос его тратит, пустой бюджет — ошибка `RateLimited`. Бюджет — поле обёртки, `&mut self` в `call` его уменьшает. В крейте `tower` это поведение готово: возможности `limit` (`RateLimit` с окном) и `load-shed` (отказывать сразу, без очереди) — те же мысли, упакованные в библиотеку, с обратным давлением через `poll_ready`.

### Кто стоит на `Service`

- `hyper` — `serve_connection` принимает любую службу; `service_fn` из урока 16.4 делает её из функции;
- `axum` — маршрутизатор целиком реализует `Service<Request<Body>>`, а его методы `layer` и `route_layer` навешивают слои;
- `tower` — коллекция готовых обёрток: таймаут, лимит, повторы, буфер, балансировка;
- в тестах callers работают через `ServiceExt` крейта `tower`: метод `oneshot` ждёт готовности, делает один вызов и возвращает ответ — как раз для проверки обёрток.

## Примеры

Крейты урока — два типажа без возможностей и без зависимостей: `tower-service` 0.3.3 и `tower-layer` 0.3.3; Tokio нужен для времени и запуска. Команда установки показана один раз.

### Пример 1. Служба и слой журнала

```console
$ cargo add tower-service tower-layer
$ cargo add tokio --features macros,rt-multi-thread
```

```rust,ignore
use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use tower_layer::Layer;
use tower_service::Service;

struct Hello {
    prefix: String,
}

impl Service<String> for Hello {
    type Response = String;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<String, Infallible>>>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, name: String) -> Self::Future {
        let greeting = format!("{}{name}!", self.prefix);
        Box::pin(async move { Ok(greeting) })
    }
}

struct LogService<S> {
    inner: S,
    target: &'static str,
}

impl<S> Service<String> for LogService<S>
where
    S: Service<String>,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = S::Future;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), S::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: String) -> Self::Future {
        println!("[{}] запрос: {request}", self.target);
        self.inner.call(request)
    }
}

struct LogLayer {
    target: &'static str,
}

impl<S> Layer<S> for LogLayer {
    type Service = LogService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        LogService {
            inner,
            target: self.target,
        }
    }
}

#[tokio::main]
async fn main() {
    let hello = Hello {
        prefix: String::from("Привет, "),
    };
    let mut service = LogLayer { target: "журнал" }.layer(hello);

    let answer = service.call(String::from("Анна")).await.expect("ошибки не бывает");
    println!("ответ: {answer}");
}
```

```console
$ cargo run
[журнал] запрос: Анна
ответ: Привет, Анна!
```

Разберите по строкам:

- `Hello` — служба из теории: всегда готова, ошибок не бывает, будущее уносит имя с собой;
- `LogService` хранит внутреннюю службу и цель журнала; три связанных типа переезжают от внутренней службы без изменений;
- `poll_ready` — прозрачная: занятость внутренней службы доходит до вызывающего без нашего участия;
- `call` печатает и передаёт запрос дальше: обёртка «вокруг», а не «вместо»;
- `LogLayer` — фабрика: одна конфигурация, много обёрнутых служб;
- `call` в `main` идёт без ожидания готовности, потому что служба всегда готова; настоящий вызывающий дожидался бы её методом `ready` из `ServiceExt`.

### Пример 2. Таймаут

```rust,ignore
use std::error::Error;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use tower_service::Service;

struct Slow {
    delay: Duration,
    text: String,
}

impl Service<String> for Slow {
    type Response = String;
    type Error = std::io::Error;
    type Future = Pin<Box<dyn Future<Output = Result<String, std::io::Error>>>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), std::io::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _: String) -> Self::Future {
        let delay = self.delay;
        let text = self.text.clone();
        Box::pin(async move {
            tokio::time::sleep(delay).await;
            Ok(text)
        })
    }
}

struct Timeout<S> {
    inner: S,
    timeout: Duration,
}

/// Ошибка таймаута: свой срок истёк.
#[derive(Debug)]
struct Expired;

impl fmt::Display for Expired {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "истёк таймаут")
    }
}

impl Error for Expired {}

impl<S> Service<String> for Timeout<S>
where
    S: Service<String>,
    S::Error: Into<Box<dyn Error + Send + Sync>>,
{
    type Response = S::Response;
    type Error = Box<dyn Error + Send + Sync>;
    type Future = Pin<Box<dyn Future<Output = Result<String, Self::Error>>>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx).map_err(Into::into)
    }

    fn call(&mut self, request: String) -> Self::Future {
        let fut = self.inner.call(request);
        let timeout = tokio::time::sleep(self.timeout);
        Box::pin(async move {
            tokio::select! {
                res = fut => res.map_err(|err| err.into()),
                _ = timeout => Err(Box::new(Expired) as _),
            }
        })
    }
}

#[tokio::main]
async fn main() {
    let slow = Timeout {
        inner: Slow {
            delay: Duration::from_millis(200),
            text: String::from("медленный ответ"),
        },
        timeout: Duration::from_millis(50),
    };
    let fast = Timeout {
        inner: Slow {
            delay: Duration::from_millis(10),
            text: String::from("быстрый ответ"),
        },
        timeout: Duration::from_millis(1_000),
    };

    let mut slow = slow;
    match slow.call(String::from("раз")).await {
        Ok(text) => println!("медленный: {text}"),
        Err(error) => println!("медленный: {error}"),
    }

    let mut fast = fast;
    let answer = fast.call(String::from("два")).await.expect("таймаут не истёк");
    println!("быстрый: {answer}");
}
```

```console
$ cargo run
медленный: истёк таймаут
быстрый: быстрый ответ
```

Разберите по строкам:

- `Slow` — служба-заглушка, которая честно спит: как настоящая база данных, отвечающая две секунды;
- `Timeout` хранит внутреннюю службу и срок; ответ и будущее берутся от внутренней службы, ошибка упакована в `Box`;
- `Expired` — обычная ошибка с `Display` и `Error`: её видит вызывающий;
- `map_err(|err| err.into())` — чужая ошибка конвертируется в `Box`, чтобы типы совпали;
- `select!` — гонка: медленный ответ проигрывает `sleep`, будущее внутренней службы бросается и его работа прекращается;
- `let mut slow = slow;` — `call` требует изменяемой ссылки, а связанное значение по умолчанию неизменяемое;
- тот же `Timeout` можно надеть на службу из примера 1 или на обработчик `hyper` из урока 16.4 — он ничего о них не знает.

## Практика

Задачи — в файле `practice/src/lesson_05.rs`. Проверка — из папки `m16-web-internals/practice`: `cargo test lesson_05`. В `Cargo.toml` практикума появились `tower-service` и `tower-layer` — два типажа без возможностей, а тестам таймаутов нужен Tokio со временем: в `[dev-dependencies]` расширены возможности `tokio`. Запросы в службах урока — строки: типажу всё равно, что перевозить. Задача 5 — со звёздочкой.

### Задача 1. Приветствие как служба

Напишите структуру `Hello { prefix: String }` и реализацию `Service<String>` для неё: ответ — `{prefix}{имя}!`, ошибок не бывает (`Infallible`), будущее упаковано в `Box`. Служба всегда готова.

**Ожидаемый результат:** вызов `"Анна"` у службы с префиксом «Привет, » даёт `Ok("Привет, Анна!")`; два вызова подряд дают одинаково правильные ответы.

**Подсказка:** `type Future = Pin<Box<dyn Future<Output = Result<String, Infallible>>>>;` и `Box::pin(async move { .. })`, как в примере 1.

### Задача 2. Слой журнала со счётчиком

Напишите `LogService<S> { inner: S, target: &'static str, calls: usize }` и реализацию `Service<String>`: запрос передаётся внутренней службе, счётчик растёт; `LogLayer { target }` реализует `Layer<S>` и надевает обёртку. У обёртки — метод `calls(&self) -> usize`.

**Ожидаемый результат:** после двух вызовов обёрнутой службы счётчик равен двум, ответы — ответы внутренней службы; `layer` возвращает обёртку с нулём на счётчике.

**Подсказка:** связанные типы и `poll_ready` — от внутренней службы; `call` — `&mut self`, поэтому счётчик растёт без мьютекса.

### Задача 3. Таймаут со своей ошибкой

Напишите `Timeout<S> { inner: S, timeout: Duration }` и ошибку `Expired` (с `Debug`, `Display` и `Error`) — как в примере 2, но для служб с ошибкой `Infallible`: обёртка над `Hello` из задачи 1, `Expired` упаковывается в `Box` внутри `Error`.

**Ожидаемый результат:** внутренняя служба на 200 мс с таймаутом 50 мс даёт ошибку, у которой `downcast_ref::<Expired>()` — `Some`; на 10 мс с таймаутом одной секунды — ответ проходит.

**Подсказка:** `tokio::select!` гонит `inner.call` и `sleep`; в тестах помеченных `#[tokio::test]` время реальное, поэтому смотрите на миллисекунды; ошибку из `Box` распаковывают `error.downcast_ref::<Expired>()`.

### Задача 4. Лимит без окна

Напишите `RateLimit<S> { inner: S, budget: u32, left: u32 }` и реализацию `Service<String>`: запрос при `left > 0` проходит и уменьшает остаток; при пустом бюджете — `Err(RateLimitError::Limited)`. `poll_ready` — всегда готова.

**Ожидаемый результат:** бюджет 2: два вызова — `Ok`, третий — `Err(RateLimited)`; обёртка над задачей 1 с бюджетом 5 после пяти вызовов отвечает ошибкой.

**Подсказка:** ошибку обёртки удобно сделать перечислением: `RateLimitError::Limited` либо «чужая» ошибка внутренней службы — через `Box`, как в таймауте.

### Задача 5 со звёздочкой. Лимит с окном

Расширьте задачу 4 до `RateLimit<S> { .., window: Duration, opened: Instant }`: бюджет восстанавливается, когда окно истекло. При каждом `call` проверяйте `opened.elapsed()`: окно истекло — `left` возвращается к `budget`, `opened` — к текущему моменту, и запрос считается уже по новому окну.

**Ожидаемый результат:** бюджет 2 и окно 100 мс: два вызова — `Ok`, третий — `Err`; пауза 150 мс (`tokio::time::sleep` в тесте) — два вызова снова `Ok`.

**Подсказка:** `Instant::elapsed()` и `Instant::now()` (урок 11.4); в тесте с реальным временем пауза чуть длиннее окна.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что такое `Service` по определению документации?

а) TCP-слушатель  
б) асинхронная функция из запроса в ответ  
в) пул соединений  
г) HTTP-маршрутизатор

**2.** Что обязан сделать вызывающий перед `call`?

а) клонировать службу  
б) дождаться `Poll::Ready(Ok(()))` от `poll_ready`  
в) закрыть предыдущее соединение  
г) ничего: вызов всегда безопасен

**3.** Что произойдёт с будущим внутренней службы при срабатывании таймаута?

а) дождётся своего ответа, ответ потеряется  
б) будет брошено, работа прекратится  
в) перезапустится  
г) остановит весь сервер

**4.** Зачем `poll_ready`, если можно просто ждать в `call`?

а) для красоты  
б) обратное давление: занятая служба не принимает запрос, и память не тратится  
в) так требует Tokio  
г) для совместимости с HTTP/2

**5.** Что делает `Layer`?

а) сам обрабатывает запросы  
б) конфигурация-фабрика: надевает обёртку на службу  
в) заменяет маршрутизатор  
г) считает запросы

**6.** Почему у `LogService` связанные типы совпадают с внутренними?

а) так требует компилятор  
б) логирование не меняет ни ответ, ни ошибку, ни будущее  
в) потому что строка  
г) случайно

**7.** Как обёртка таймаута совмещает свою ошибку с чужой?

а) паникует  
б) возвращает их по очереди  
в) хранит ошибку в `Box<dyn Error + Send + Sync>`  
г) выбирает одну

**8.** Какая возможность крейта `tower` даёт готовый лимит частоты?

а) `timeout`  
б) `retry`  
в) `limit`  
г) таких возможностей нет

**9.** Кто из перечисленного реализует `Service`?

а) только серверы  
б) только клиенты  
в) и сервер, и клиент, и маршрутизатор `axum`, и обёртки  
г) ничего из перечисленного

**10.** Открытый вопрос. Спроектируйте обёртку «журнал времени»: она пишет в журнал метод запроса и длительность обработки. Опишите структуру, связанные типы, оба метода `Service`, что происходит с ошибками и почему связанный тип `Future` у такой обёртки не равен будущему внутренней службы.

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `Service<Request>` | асинхронная функция из запроса в ответ |
| `poll_ready` → `Poll::Ready(Ok(()))` | готовность; обязательная проверка перед `call` |
| `call(&mut self, req) -> Self::Future` | работа начинается сразу, заканчивается когда-нибудь |
| `type Error = Infallible` | «ошибок не бывает» |
| `Pin<Box<dyn Future<…>>>` | фьючерс в `Box` — выходит из `call` |
| `Layer<S>::layer(внутренняя)` | фабрика обёрток с конфигурацией |
| `tokio::select! { res = fut, _ = sleep }` | таймаут: гонка ответа и срока |
| `Box<dyn Error + Send + Sync>` | общий тип для своей и чужой ошибок |
| `ServiceExt::oneshot`, `.ready` | вызов одной службы с проверкой готовности |
| возможности `limit`, `load-shed` | готовые лимиты крейта `tower` |

### Что вы теперь умеете

- [ ] реализовывать `Service`: три связанных типа, два метода и договор между ними;
- [ ] писать слои-обёртки: журнал со счётчиком, таймаут со своей ошибкой, лимит с бюджетом;
- [ ] объяснять обратное давление и роль `poll_ready` в дереве служб;
- [ ] называть, кто из экосистемы стоит на этом типаже: `hyper`, `axum`, готовые обёртки `tower`;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Типажи | [`Service`](https://docs.rs/tower-service/latest/tower_service/trait.Service.html) · [`Layer`](https://docs.rs/tower-layer/latest/tower_layer/trait.Layer.html) |
| Готовые обёртки | [`tower`](https://docs.rs/tower/latest/tower/) · [модуль `timeout`](https://docs.rs/tower/latest/tower/timeout/index.html) · [модуль `limit`](https://docs.rs/tower/latest/tower/limit/index.html) |
| Помощники для вызова | [`ServiceExt`](https://docs.rs/tower/latest/tower/trait.ServiceExt.html) · [`Oneshot`](https://docs.rs/tower/latest/tower/util/struct.Oneshot.html) |
| Время | [`tokio::time::sleep`](https://docs.rs/tokio/latest/tokio/time/fn.sleep.html) · [`select!`](https://docs.rs/tokio/latest/tokio/macro.select.html) |

---

<details><summary>Ответы на тест</summary>

**1.** б) — документация `tower-service` называет службу «асинхронной функцией из запроса в ответ»; всё остальное — конкретные реализации.

**2.** б) — готовность — часть договора: служба имеет право паниковать при `call` без неё. Помощники вроде `oneshot` делают это за вызывающего.

**3.** б) — `select!` бросает проигравшее будущее; по документации `hyper` для HTTP/1.1 это значит закрыть соединение, для HTTP/2 — сбросить один поток.

**4.** б) — обратное давление: вызов без готовности кладёт запрос туда, где его некому обработать; `poll_ready` даёт вызывающему подождать, ничего не расходуя.

**5.** б) — слой хранит конфигурацию и методом `layer` возвращает обёрнутую службу; запросы обрабатывает сама обёртка.

**6.** б) — журнал не меняет смысл обработки: ответ, ошибка и будущее проходят от внутренней службы как есть.

**7.** в) — `Box` — единый тип ошибки обёртки: своя `Expired` или чужая через `Into`.

**8.** в) — возможность `limit` даёт `RateLimit` с окном и обратным давлением; `timeout` — про сроки, `retry` — про повторы.

**9.** в) — типаж один для всех ролей: служба может быть сервером, клиентом, маршрутизатором или промежуточным ПО.

**10.** Развёрнутый ответ. Структура `TimedLog<S> { inner: S, target: &'static str }` хранит внутреннюю службу и цель журнала. Связанные типы: `Response = S::Response` и `Error = S::Error` — длительность не меняет ни ответ, ни ошибку; `Future` — свой: `Pin<Box<dyn Future<Output = Result<S::Response, S::Error>>>>`, потому что будущее обёртки должно успеть засечь время вокруг чужого будущего, а чужое будущее про время не знает. `poll_ready` прозрачен — `self.inner.poll_ready(cx)`. `call` берёт `Instant::now()`, вызывает `inner.call(request)` и возвращает фьючерс в `Box`: дождаться ответа, посчитать `elapsed()` и напечатать длительность, вернуть результат как есть. Ошибки не меняются — журнал их не заменяет. Обёртка из задачи 2 урока превратится в эту, если в `call` добавить момент конца — и замерить его сможет только новое будущее, что и объясняет четвёртый связанный тип.

</details>
