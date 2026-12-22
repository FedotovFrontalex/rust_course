# 16.6. Собственный мини-фреймворк

**Модуль:** 16. Веб изнутри · **Урок 6 из 8**  
**Предыдущий урок:** [16.5. Абстракция `Service` из Tower](05-tower.md) · **Следующий:** [16.7. TLS и путь запроса](07-tls-path.md)

## Цель урока

После этого урока вы сможете:

- собрать маршрутизатор, реализующий `Service`, — на Tokio, `hyper` и типажах Tower;
- извлекать параметры из пути и передавать их обработчикам через расширения;
- давать обработчикам общее состояние и превращать их ошибки в коды состояния;
- объяснять, что из этого делает `axum` и чем ваш каркас от него отличается.

## Теория

### Чего не хватало

К этому моменту всё по частям готово. `hyper` (урок 16.4) делает движок: соединения, рамки, keep-alive. Типажи Tower (урок 16.5) дают форму: служба и слои. Не хватает последнего слоя — «скелета приложения»: маршрутизатора, который смотрит на метод и путь и зовёт нужный обработчик, передаёт параметры и общее состояние. Именно это и делает веб-фреймворк; напишем свой — строк на сто, и станет ясно, чем занимается `axum` под обёрткой.

### Маршрутизатор как служба

Маршрутизатор — служба, которая сама ничего не отвечает: она выбирает, кто ответит. Хранение и выбор:

```rust,ignore
struct Route {
    method: Method,
    pattern: &'static str,
    handler: Handler,
}

struct Router {
    routes: Vec<Route>,
}

impl Service<Request<Incoming>> for Router {
    type Response = Response<Full<Bytes>>;
    type Error = Infallible;
    type Future = BoxFuture;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, req: Request<Incoming>) -> Self::Future {
        // найти маршрут, вызвать его обработчик или ответить 404
    }
}
```

Блок помечен `ignore`: это каркас; полный проект — в примере 1.

- `Handler` — тип-псевдоним: `Arc<dyn Fn(Request<Incoming>) -> BoxFuture + Send + Sync>` — асинхронная функция в `Box`; маршрутизатор хранит их в векторе и не знает, что внутри;
- обработчик всегда отвечает: ошибка обработки превращается в ответ с кодом (ниже), поэтому `Error = Infallible`;
- `poll_ready` — всегда готов: маршрутизатор не держит ресурсов;
- метод и путь снимаются с запроса до входа в будущее — запрос целиком уезжает к обработчику.

Схема вызова: по методу и пути найти маршрут → есть — вызвать обработчик → нет — `404`, а если путь есть, но метод чужой — `405`. Три исхода и есть вся маршрутизация.

### Параметры пути и состояние

Пути вида `/hello/:name` содержат параметр: шаблон режется по слешам, куски с двоеточием — «сюда подставь что угодно». Параметры передаются обработчику в расширениях запроса — том самом механизме `Extensions`, который `hyper` предлагает для своих меток: маршрутизатор собирает пары «имя → значение» и вставляет их в `req.extensions_mut()`, обработчик достаёт из `extensions()`. Это способ передавать данные рядом с запросом, не меняя тип запроса: служба остаётся `Service<Request<Incoming>>` для любых обработчиков.

Состояние приложения — счётчик, пул соединений, настройки — это просто `Arc`, захваченный замыканием обработчика:

```rust,ignore
let visits = Arc::new(AtomicUsize::new(0));
let visits_for_hello = Arc::clone(&visits);
let handler = Arc::new(move |req| {
    let visits = Arc::clone(&visits_for_hello);
    Box::pin(async move {
        visits.fetch_add(1, Ordering::Relaxed);
        Ok(text_response(StatusCode::OK, "привет"))
    }) as BoxFuture
});
```

Блок помечен `ignore`: это фрагмент функции.

Замыкание захватывает свою копию `Arc`, будущее — ещё одну: обработчик живёт столько, сколько нужно, а счётчик один на всех. Общий изменяемый счётчик без мьютекса — `AtomicUsize` (урок 11.3); для сложного состояния — `Mutex` или `RwLock` (урок 7.4).

### Ошибки обработчика

Обработчик решает сам, что значит «не получилось»: деление на ноль и битое число — это `400 Bad Request`, а не паника и не `500`. Договор простой: любой сбой внутри обработчика превращается в ответ с честным кодом, поэтому наверху — `Infallible`, и движку нечего разматывать. Ошибки уровня маршрутизатора — два: нет пути (`404`), чужой метод (`405`).

> **Почему так устроено.** В `axum` те же решения упакованы в удобства: макрос маршрутизации, извлечение параметров типажом `FromRequestParts`, состояние как слой. Каркас этого урока — то же самое без удобств: видно каждое звено, и в следующем уроке TLS ложится поверх него без переделок.

## Примеры

Крейты — из уроков 16.4 и 16.5: `hyper` с возможностями `http1` и `server`, `hyper-util`, `http-body-util`, `tower-service` и Tokio. Команда установки показана один раз.

### Пример 1. Каркас: маршруты и ответы

```console
$ cargo add hyper --features http1,server
$ cargo add hyper-util --features tokio
$ cargo add http-body-util bytes tower-service tokio --features tokio/macros,rt-multi-thread
```

```rust,ignore
use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::Bytes;
use http_body_util::Full;
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener as TokioListener;

type BoxFuture = Pin<
    Box<dyn Future<Output = Result<Response<Full<Bytes>>, Infallible>> + Send>,
>;

type Handler = Arc<dyn Fn(Request<Incoming>) -> BoxFuture + Send + Sync>;

struct Route {
    method: Method,
    pattern: &'static str,
    handler: Handler,
}

struct Router {
    routes: Arc<Vec<Route>>,
}

impl Router {
    fn new() -> Self {
        Router {
            routes: Arc::new(Vec::new()),
        }
    }

    /// Копия маршрутизатора дёшево клонируется: маршруты за общим `Arc`.
    fn route(mut self, method: Method, pattern: &'static str, handler: Handler) -> Self {
        let mut routes = self.routes.as_ref().clone();
        routes.push(Route {
            method,
            pattern,
            handler,
        });
        self.routes = Arc::new(routes);
        self
    }

    fn find(&self, method: &Method, path: &str) -> Option<Handler> {
        self.routes
            .iter()
            .find(|route| route.method == *method && matches(route.pattern, path))
            .map(|route| Arc::clone(&route.handler))
    }
}

/// Шаблон и путь совпадают по кускам; кусок с двоеточием — любой.
fn matches(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    pattern.len() == path.len()
        && pattern.iter().zip(&path).all(|(part, real)| {
            part.starts_with(':') || part == real
        })
}

fn text_response(status: StatusCode, text: &str) -> Response<Full<Bytes>> {
    let mut response = Response::new(Full::from(String::from(text)));
    *response.status_mut() = status;
    response
}

impl Service<Request<Incoming>> for Router {
    type Response = Response<Full<Bytes>>;
    type Error = Infallible;
    type Future = BoxFuture;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, req: Request<Incoming>) -> Self::Future {
        let method = req.method().clone();
        let path = req.uri().path().to_string();
        let handler = self.find(&method, &path);
        Box::pin(async move {
            match handler {
                Some(handler) => handler(req).await,
                None => Ok(text_response(StatusCode::NOT_FOUND, "такого пути нет")),
            }
        })
    }
}

fn index(_: Request<Incoming>) -> BoxFuture {
    Box::pin(async { Ok(text_response(StatusCode::OK, "это главная страница")) })
}

fn echo(req: Request<Incoming>) -> BoxFuture {
    Box::pin(async move {
        let bytes = req.into_body();
        Ok(text_response(StatusCode::OK, "эхо принимает POST"))
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let router = Router::new()
        .route(Method::GET, "/", Arc::new(index))
        .route(Method::POST, "/echo", Arc::new(echo));

    let address = "127.0.0.1:7878".parse()?;
    let listener = TokioListener::bind(address).await?;
    println!("мини-фреймворк слушает {address}");

    loop {
        let (socket, _) = listener.accept().await?;
        let io = TokioIo::new(socket);
        let service = service_fn(move |req| {
            let mut router = router.clone();
            async move { router.call(req).await }
        });
        tokio::task::spawn(async move {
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

Подождите: в `main` появился `router.clone()` — маршруты хранятся за общим `Arc`, поэтому копия маршрутизатора — это копия указателя, а не вектора. Служба для `hyper` собирается так: скопировали, вызвали `call`.

```console
$ cargo run
мини-фреймворк слушает 127.0.0.1:7878

$ curl http://127.0.0.1:7878/
это главная страница
$ curl --data "" http://127.0.0.1:7878/echo
эхо принимает POST
$ curl http://127.0.0.1:7878/нет
такого пути нет
```

Разберите по строкам:

- `BoxFuture` — фьючерс в `Box` из урока 16.5, теперь с телом-ответом `hyper`;
- `Handler` — `Arc<dyn Fn(…) -> BoxFuture>`: обработчик — замыкание в `Box`; маршрутизатору всё равно, что внутри;
- `matches` режет шаблон и путь по слешам: длины равны, куски равны, а кусок шаблона с двоеточием согласен на любой;
- `text_response` — тот же помощник, что в уроке 16.4: статус меняется у готового ответа;
- `call` копирует метод и путь, ищет обработчик и уже в будущем вызывает его — запрос уезжает целиком;
- обработчики `index` и `echo` — обычные функции, приведённые к `Handler` через `Arc::new`;
- `Router` с `Arc<Vec<Route>>` клонируется дёшево — на каждое соединение своя копия указателя, а маршруты одни;
- в `main` служба для `hyper` делается замыканием: скопировали маршрутизатор, вызвали `call` — это и есть служба из `service_fn`.

### Пример 2. Параметры, состояние и коды ошибок

В файле примера 1 три изменения: вместо `matches` — извлечение параметров, маршрутизатор вставляет их в расширения запроса, а на пути без совпадающего метода отвечает `405`.

```rust,ignore
/// Куски шаблона с двоеточием собирают параметры из пути.
fn extract_params(pattern: &str, path: &str) -> Option<Vec<(String, String)>> {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    if pattern.len() != path.len() {
        return None;
    }
    let mut params = Vec::new();
    for (part, real) in pattern.iter().zip(&path) {
        if let Some(name) = part.strip_prefix(':') {
            params.push((String::from(*name), String::from(*real)));
        } else if part != real {
            return None;
        }
    }
    Some(params)
}

type Params = Vec<(String, String)>;
```

Метод `find` маршрутизатора теперь различает три исхода, а `call` вставляет параметры в расширения:

```rust,ignore
impl Router {
    fn decide(&self, method: &Method, path: &str) -> Decision {
        let mut wrong_method = false;
        for route in &self.routes {
            let Some(params) = extract_params(route.pattern, path) else {
                continue;
            };
            if route.method == *method {
                return Decision::Handle(route.handler.clone(), params);
            }
            wrong_method = true;
        }
        if wrong_method {
            Decision::WrongMethod
        } else {
            Decision::NotFound
        }
    }
}

enum Decision {
    Handle(Handler, Params),
    WrongMethod,
    NotFound,
}
```

`call` превращает решение в ответ:

```rust,ignore
    fn call(&mut self, req: Request<Incoming>) -> Self::Future {
        let method = req.method().clone();
        let path = req.uri().path().to_string();
        let decision = self.decide(&method, &path);
        Box::pin(async move {
            match decision {
                Decision::Handle(handler, params) => {
                    let mut req = req;
                    req.extensions_mut().insert(params);
                    handler(req).await
                }
                Decision::WrongMethod => Ok(text_response(
                    StatusCode::METHOD_NOT_ALLOWED,
                    "метод для этого пути не разрешён",
                )),
                Decision::NotFound => {
                    Ok(text_response(StatusCode::NOT_FOUND, "такого пути нет"))
                }
            }
        })
    }
```

Приложение пользуется всем сразу: параметр пути, общее состояние и проверка данных с кодом `400`:

```rust,ignore
struct Visits {
    count: AtomicUsize,
}

fn hello(state: Arc<Visits>) -> Handler {
    Arc::new(move |req| {
        let state = Arc::clone(&state);
        Box::pin(async move {
            let params: Params = req
                .extensions()
                .get::<Params>()
                .cloned()
                .unwrap_or_default();
            let who = params
                .iter()
                .find(|(name, _)| name == "name")
                .map(|(_, value)| value.clone())
                .unwrap_or_default();
            state.count.fetch_add(1, Ordering::Relaxed);
            let total = state.count.load(Ordering::Relaxed);
            Ok(text_response(
                StatusCode::OK,
                &format!("привет, {who}! ты {total}-й"),
            ))
        })
    })
}

fn divide(req: Request<Incoming>) -> BoxFuture {
    Box::pin(async move {
        let path = req.uri().path().to_string();
        let numbers: Vec<&str> = path.split('/').skip(2).collect();
        let (Ok(a), Ok(b)) = (
            numbers.first().unwrap_or(&"").parse::<u32>(),
            numbers.get(1).unwrap_or(&"").parse::<u32>(),
        ) else {
            return Ok(text_response(StatusCode::BAD_REQUEST, "нужны два числа"));
        };
        let Some(result) = a.checked_div(b) else {
            return Ok(text_response(
                StatusCode::BAD_REQUEST,
                "делить на ноль нельзя",
            ));
        };
        Ok(text_response(StatusCode::OK, &result.to_string()))
    })
}
```

Сборка маршрутов и запуск — как в примере 1, плюс состояние и два маршрута:

```rust,ignore
    let state = Arc::new(Visits {
        count: AtomicUsize::new(0),
    });
    let router = Router::new()
        .route(Method::GET, "/", Arc::new(index))
        .route(Method::GET, "/hello/:name", hello(Arc::clone(&state)))
        .route(Method::GET, "/div/:a/:b", Arc::new(divide));
```

```console
$ cargo run
мини-фреймворк слушает 127.0.0.1:7878

$ curl http://127.0.0.1:7878/hello/anna
привет, anna! ты 1-й
$ curl http://127.0.0.1:7878/hello/oleg
привет, oleg! ты 2-й
$ curl http://127.0.0.1:7878/div/20/4
5
$ curl http://127.0.0.1:7878/div/20/0
делить на ноль нельзя
$ curl http://127.0.0.1:7878/div/двадцать/4
нужны два числа
$ curl -X DELETE http://127.0.0.1:7878/hello/anna
метод для этого пути не разрешён
```

Разберите по строкам:

- `extract_params` — тот же разбор по кускам, но куски с двоеточием собирают пары «имя, значение»;
- `Decision` — три исхода маршрутизации: обработчик с параметрами, чужой метод, нет пути;
- `decide` идёт по всем маршрутам: первый подходящий по шаблону с чужим методом запоминается как `wrong_method` — после цикла он даёт `405`;
- `req.extensions_mut().insert(params)` — параметры уезжают с запросом; обработчик не меняет сигнатуру;
- `hello` — фабрика обработчиков: берёт состояние, возвращает замыкание; `Arc::clone` до `move`, чтобы у каждого будущего была своя копия счётчика;
- `fetch_add` и `load` — счётчик атомарный (урок 11.3): сотни соединений правят его без мьютекса;
- `checked_div` — деление с проверкой: ноль даёт `None`, который превращается в `400`, а не в панику;
- `split('/').skip(2)` — путь `/div/20/4` без первых двух кусков даёт `["20", "4"]`; `first` и `get(1)` не паникуют на нехватке.

## Практика

Задачи — в файле `practice/src/lesson_06.rs`. Проверка — из папки `m16-web-internals/practice`: `cargo test lesson_06`. В `Cargo.toml` практикума появился `http` — задачам нужны типы `Method` и `StatusCode`. Сеть не открывается: маршрутизация и ошибки — чистые функции. Задача 5 — со звёздочкой.

### Задача 1. Совпадение шаблона

Напишите `matches(pattern: &str, path: &str) -> bool`: шаблон и путь совпадают, если куски между слешами равны, а кусок шаблона с двоеточием совпадает с любым текстом.

**Ожидаемый результат:** `/` и `/` — `true`; `/hello/:name` и `/hello/anna` — `true`; `/hello/:name` и `/hello/anna/second` — `false` (длина другая); `/users/:id` и `/posts/:id` — `false` (кусок не тот); `/hello/:name` и `/hello` — `false`.

**Подсказка:** режьте оба по слешам, сверяйте длины и куски — `zip` и `all` (урок 6.4).

### Задача 2. Параметры пути

Напишите `extract_params(pattern: &str, path: &str) -> Option<Vec<(String, String)>>`: то же сравнение, но куски с двоеточием собирают пары «имя, значение»; несовпадение длины или куска — `None`.

**Ожидаемый результат:** `/hello/:name` и `/hello/anna` — `Some([("name", "anna")])`; `/div/:a/:b` и `/div/20/4` — `Some([("a", "20"), ("b", "4")])`; `/fixed/x` и `/fixed/y` — `None`; лишний кусок — `None`.

**Подсказка:** `strip_prefix(':')` отличает параметр от фиксированного куска; имя и значение — `String::from`.

### Задача 3. Ошибка обработчика как код состояния

Напишите `divide(a: u32, b: u32) -> Result<u32, DivideError>` и `status_for(error: &DivideError) -> StatusCode`: частное `a / b`, умноженное на два; `checked_div` даёт `DivideByZero` на нулевом делителе, `checked_mul` — `TooLarge` при переполнении. Статус для нуля — `BAD_REQUEST`, для переполнения — `UNPROCESSABLE_ENTITY`.

**Ожидаемый результат:** `divide(20, 4)` — `Ok(10)`; `divide(20, 0)` — `Err(DivideByZero)`, статус `400`; `divide(u32::MAX, 1)` — `Err(TooLarge)`, статус `422`; `status_for` отвечает за оба варианта.

**Подсказка:** `u32::checked_div` возвращает `None` на делении на ноль, `checked_mul` — на переполнении; статус — константы `StatusCode`.

### Задача 4. Решение маршрутизатора

Напишите `decide(routes: &[Route], method: &Method, path: &str) -> Decision`, где `Route { method: Method, pattern: String }` — маршрут без обработчика, а `Decision` — перечисление `Handle(usize)`, `WrongMethod`, `NotFound`: индекс первого маршрута, у которого совпали шаблон и метод; путь есть, метод чужой — `WrongMethod`; нет ничего — `NotFound`.

**Ожидаемый результат:** маршруты из урока — `GET /`, `POST /echo`: `GET /` — `Handle(0)`; `POST /echo` — `Handle(1)`; `DELETE /echo` — `WrongMethod`; `GET /нет` — `NotFound`.

**Подсказка:** идите по всем маршрутам, запоминая встреченный чужой метод; `matches` из задачи 1 решает совпадение.

### Задача 5 со звёздочкой. Диспетчер с параметрами

Напишите `dispatch(routes: &[Route], method: &Method, path: &str) -> Dispatch`, где `Dispatch` — `Handle(Vec<(String, String)>)`, `WrongMethod`, `NoRoute`: совпавший маршрут отдаёт параметры пути, как это делает маршрутизатор урока перед вызовом обработчика.

**Ожидаемый результат:** `GET /hello/:name` и путь `/hello/anna` — `Handle([("name", "anna")])`; `GET /div/:a/:b` и путь `/div/20/4` — `Handle([("a", "20"), ("b", "4")])`; тот же путь с `POST` — `WrongMethod`; `/нет` — `NoRoute`.

**Подсказка:** это `decide` с `extract_params` вместо `matches`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что делает маршрутизатор как служба?

а) сам отвечает на все запросы текстом «привет»  
б) выбирает, какой обработчик ответит  
в) шифрует соединения  
г) держит пул соединений

**2.** Как обработчик получает параметры пути?

а) глобальной переменной  
б) через расширения запроса, вставленные маршрутизатором  
в) отдельным TCP-соединением  
г) никак: параметры недоступны

**3.** Состояние приложения передаётся обработчикам через…

а) поток на соединение  
б) `Arc`, захваченный замыканием  
в) заголовок запроса  
г) файл на диске

**4.** Путь есть, метод чужой. Что отвечает правильный маршрутизатор?

а) `404`  
б) `405`  
в) `400`  
г) `200`

**5.** Почему у маршрутизатора `Error = Infallible`?

а) так требует `hyper`  
б) ошибки превращаются в ответы с кодами — отказать нечем  
в) потому что Tokio  
г) для скорости

**6.** Что означает кусок шаблона `:name`?

а) имя маршрута  
б) параметр: сюда подставляется любой кусок пути  
в) часть домена  
г) комментарий

**7.** Почему `Router` хранит маршруты за `Arc<Vec<Route>>`?

а) чтобы маршруты не терялись  
б) чтобы копия маршрутизатора была копией указателя — по одной на соединение  
в) чтобы обойти изменяемые ссылки  
г) для совместимости с HTTP/2

**8.** Деление на ноль в обработчике — это…

а) паника всего сервера  
б) ответ с кодом `400` и текстом  
в) `500` с трассировкой клиенту  
г) молчание

**9.** Чем каркас урока отличается от `axum`?

а) ничем  
б) это те же решения без удобств: маршрутизация, параметры и состояние вручную  
в) он работает только на HTTP/2  
г) он не реализует `Service`

**10.** Открытый вопрос. Добавьте в каркас урока слой из урока 16.5: журнал запросов до обработчика и после. Опишите, куда встаёт слой — вокруг маршрутизатора или вокруг каждого обработчика, что печатается при `404` и при `400` изнутри обработчика и как сохранить один журнал на всё приложение.

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `Router` + `Service<Request<Incoming>>` | маршрутизатор — служба, выбирающая обработчик |
| `matches(pattern, path)` | сравнение шаблона и пути по кускам |
| `extract_params(pattern, path)` | пары «имя, значение» из кусков с двоеточием |
| `req.extensions_mut().insert(params)` | параметры уезжают с запросом |
| `req.extensions().get::<Params>()` | обработчик достаёт параметры |
| `Arc<Состояние>` в замыкании | общее состояние без мьютекса на каждый чих |
| `Decision::Handle` / `WrongMethod` / `NotFound` | три исхода маршрутизации |
| `text_response(StatusCode::NOT_FOUND, ..)` | ошибка — это ответ с честным кодом |
| `#[derive(Clone)]` через `Arc<Vec<Route>>` | копия маршрутизатора на каждое соединение |

### Что вы теперь умеете

- [ ] собрать маршрутизатор, реализующий `Service`, и объяснить три его исхода;
- [ ] извлекать параметры пути и передавать их через расширения запроса;
- [ ] давать обработчикам общее состояние через `Arc` и делать его потоко-безопасным;
- [ ] превращать ошибки обработчика в коды состояния вместо паник;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Части каркаса | [`Service`](https://docs.rs/tower-service/latest/tower_service/trait.Service.html) · [`Request`](https://docs.rs/http/latest/http/request/struct.Request.html) · [`Extensions`](https://docs.rs/http/latest/http/struct.Extensions.html) |
| Тела и ответы | [`Full`](https://docs.rs/http-body-util/latest/http_body_util/struct.Full.html) · [`StatusCode`](https://docs.rs/http/latest/http/status/struct.StatusCode.html) |
| Состояние и счётчики | [`Arc`](https://doc.rust-lang.org/std/sync/struct.Arc.html) · [`AtomicUsize`](https://doc.rust-lang.org/std/sync/atomic/type.AtomicUsize.html) |
| Готовый фреймворк | [`axum`](https://docs.rs/axum/latest/axum/) |
| Мост и движок | [`TokioIo`](https://docs.rs/hyper-util/latest/hyper_util/rt/tokio/struct.TokioIo.html) · [`http1::Builder`](https://docs.rs/hyper/latest/hyper/server/conn/http1/struct.Builder.html) |

---

<details><summary>Ответы на тест</summary>

**1.** б) — маршрутизатор ничего не обрабатывает сам: по методу и пути он выбирает обработчик и передаёт ему запрос.

**2.** б) — маршрутизатор собирает пары «имя, значение» и вставляет их в расширения запроса; обработчик читает их из `extensions()`, не меняя сигнатуру службы.

**3.** б) — `Arc` со счётчиком или `Mutex` захватывается замыканием обработчика: одна копия данных на все соединения.

**4.** б) — `405 Method Not Allowed`: путь существует, но метод не разрешён. `404` — нет и пути.

**5.** б) — ошибки двух уровней уже превращены в ответы: `404`/`405` в маршрутизаторе, свои коды в обработчиках; наверху отказать нечем.

**6.** б) — двоеточие в куске шаблона означает «сюда подставляется кусок пути»; имя — ключ в паре параметров.

**7.** б) — каждый запрос получает свежую копию маршрутизатора, но вектор маршрутов один: копия — это указатель. Одновременно это решает задачу `&mut self` в `call`.

**8.** б) — сбой данных клиента — его ошибка: честный код и понятный текст; паника положила бы поток и соединение.

**9.** б) — те же решения (маршрутизация, параметры, состояние, коды), но вручную; `axum` добавляет удобства поверх тех же типажей.

**10.** Развёрнутый ответ. Слой встаёт вокруг маршрутизатора: обёртка получает `Request`, печатает метод и путь, зовёт `inner.call`, дождавшись ответа, печатает код — один журнал на всё приложение, включая `404` и `405`, потому что они уже ответы маршрутизатора. `400` изнутри обработчика тоже проходит как обычный ответ — слой видит только код, поэтому подробности пишет сам обработчик в журнал событиями (`tracing`, урок 15.3). Связанные типы обёртки — от маршрутизатора; `Future` остаётся фьючерсом маршрутизатора в `Box`, если слой печатает после получения ответа внутри этого же фьючерса. Готовые к урокам 16.5 структуры (`LogLayer` и `LogService`) здесь работают без изменений — достаточно поменять тип запроса на `Request<Incoming>` и тип ответа на `Response<Full<Bytes>>`.

</details>
