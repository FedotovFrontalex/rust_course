# Проект модуля 13. «Динамический массив на сырых указателях»

**Модуль:** 13. `unsafe` и взаимодействие с C · **Проект**  
**Предыдущий урок:** [13.7. Безопасные обёртки](07-safe-wrappers.md) · **Дальше:** [Экзамен по модулю 13](exam.md)

## Постановка

Напишите `MiniVec<T>` — учебный аналог `Vec<T>`: массив, который сам выделяет память, растёт, когда место кончается, и освобождает её, когда массив уничтожают. Снаружи это обычный безопасный контейнер: `push`, `pop`, срезы, итератор. Внутри — сырые указатели, ручное выделение памяти и инвариант, который обязан держать каждый метод.

`Vec` — самый известный пример безопасной обёртки над небезопасным кодом. Собрав свой, вы увидите, где именно проходит граница: какие операции компилятор не проверяет и что автор типа должен обеспечить сам.

```text
minivec
|-- src
|   |-- lib.rs        корень библиотеки: модули и то, что видно снаружи
|   |-- raw_vec.rs    владелец памяти: выделение, рост, освобождение
|   |-- mini_vec.rs   сам массив: элементы, инвариант, методы
|   `-- iter.rs       итератор по значению
|-- tests
|   `-- mini_vec.rs   интеграционные тесты через открытый интерфейс
`-- Cargo.toml
```

Проект собирает приёмы всего модуля:

- сырые указатели, `ptr::read`, `ptr::write` и перенос памяти (уроки 13.2 и 13.4);
- раскладка и выравнивание: память выделяется под раскладку массива (урок 13.5);
- ручные `Drop`, `Clone`, `Send` и `Sync` для владельца ресурса (уроки 13.3 и 13.7);
- проверка небезопасного кода тестами и Miri (уроки 13.4 и 13.7).

Главная идея проекта: **инвариант держит тип.** Первые `length` элементов блока инициализированы, `length` не превышает ёмкости — и каждого, кто это обещание нарушит, находит Miri.

## Что понадобится

- Только стандартная библиотека: `std::alloc` (выделение памяти), `std::ptr`, `std::slice`, `std::mem`.
- Nightly-инструментарий с компонентом Miri (урок 13.4) — для финальной проверки.

## Как работать

Проект — задача с критериями готовности, а не пошаговый разбор. Сначала попробуйте сами: создайте крейт командой `cargo new --lib minivec` и реализуйте методы, перечисленные на этапах. Если застряли — читайте этапы: на каждом объяснено устройство соответствующей части. Готовые файлы лежат в папке `project/`; заглядывайте в них, когда собственная версия уже написана. После каждого этапа запускайте `cargo test`.

Критерии готовности:

- `cargo test` проходит все тесты из этапа 6;
- `cargo +nightly miri test` заканчивается без сообщений `Undefined Behavior` и `memory leak`;
- `cargo clippy --all-targets -- -D warnings` молчит;
- в открытый интерфейс не выходит ни одного сырого указателя и ни одной `unsafe fn`.

## Инвариант и устройство

Память массива делится на занятую часть и запас:

```text
            ёмкость (capacity)
     |<--------------------------->|
     +---+---+---+---+---+---+---+
     | 0 | 1 | 2 | 3 | 4 | 5 | 6 |     индексы
     +---+---+---+---+---+---+---+
     |###|###|###|###|###|   |   |     ### — элемент инициализирован
     |<----------->|<--------->|
        длина 5          запас
```

Инвариант типа: **первые `length` элементов инициализированы, остальные — нет, и `length` не больше `capacity`.** Всё, что находится за длиной, — сырая память, с которой нельзя обращаться как с элементами `T`.

За память отвечает отдельный тип `RawVec<T>` — владелец блока. Он знает указатель и ёмкость, но не знает, что внутри. `MiniVec<T>` добавляет длину и следит за элементами. Так небезопасный код делится на две небольшие части, у каждой свой инвариант:

| Тип | Поля | Инвариант |
|---|---|---|
| `RawVec<T>` | `pointer`, `capacity` | блок выделен под `capacity` элементов; при `capacity == 0` памяти нет |
| `MiniVec<T>` | `raw`, `length` | инициализированы ровно первые `length` элементов, `length` не больше `capacity` |

Два правила компилятор не проверяет, и их придётся держать самому:

- **`ptr::write`, а не присваивание.** Запись в неинициализированный слот через `*pointer = value` сначала прочитала бы старое значение, чтобы его уничтожить, — а там мусор. `write` просто кладёт биты на место.
- **`ptr::read`, а не разыменование.** Разыменование `*pointer` копирует биты, но оставляет элемент в блоке, и `Drop` массива уничтожил бы его второй раз. `read` копирует биты и считает слот освободившимся.

## Этап 1. Манифест

Зависимостей нет — только стандартная библиотека.

**Файл `Cargo.toml`**

```toml
[package]
name = "minivec"
version = "0.1.0"
edition = "2024"
```

## Этап 2. Владелец памяти

`RawVec<T>` отвечает на три вопроса: где взять память, как её увеличить и как отдать. Память берут у глобального распределителя — функциями `alloc` и `dealloc` из `std::alloc`, той же парой, которой пользуется сам `Vec`.

**Файл `src/raw_vec.rs`**

```rust,ignore
//! Владелец памяти для `MiniVec`: выделение, рост и освобождение.
//!
//! Сам `RawVec` не знает, какие элементы инициализированы, — это ведёт `MiniVec`.

use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};
use std::mem::{size_of, swap};
use std::ptr::NonNull;

/// Блок памяти под несколько элементов `T`.
///
/// Инвариант: при положительной `capacity` указатель `pointer` ссылается на блок,
/// выделенный под раскладку `Layout::array::<T>(capacity)`; при нулевой ёмкости
/// памяти нет, а указатель — висячий.
pub(crate) struct RawVec<T> {
    pointer: NonNull<T>,
    capacity: usize,
}

impl<T> RawVec<T> {
    /// Выделяет блок под `capacity` элементов; нулевая ёмкость памяти не занимает.
    pub(crate) fn with_capacity(capacity: usize) -> Self {
        if capacity == 0 {
            return Self { pointer: NonNull::dangling(), capacity: 0 };
        }

        assert!(size_of::<T>() > 0, "типы нулевого размера не поддерживаются");

        let layout = Self::layout(capacity);

        // SAFETY: размер раскладки ненулевой — ёмкость и размер элемента больше нуля.
        let block = unsafe { alloc(layout) } as *mut T;

        let pointer = match NonNull::new(block) {
            Some(pointer) => pointer,
            None => handle_alloc_error(layout),
        };

        Self { pointer, capacity }
    }

    /// Указатель на начало блока.
    pub(crate) fn as_ptr(&self) -> *const T {
        self.pointer.as_ptr()
    }

    /// Изменяемый указатель на начало блока.
    pub(crate) fn as_mut_ptr(&mut self) -> *mut T {
        self.pointer.as_ptr()
    }

    /// Сколько элементов помещается в блок.
    pub(crate) fn capacity(&self) -> usize {
        self.capacity
    }

    /// Выделяет блок вдвое больше и переносит в него первые `length` элементов.
    pub(crate) fn grow(&mut self, length: usize) {
        let capacity = if self.capacity == 0 {
            4
        } else {
            self.capacity.checked_mul(2).expect("ёмкость переполнилась")
        };

        let mut grown = RawVec::with_capacity(capacity);

        // SAFETY: в старом блоке инициализированы `length` элементов — таков инвариант
        // `MiniVec`; новый блок выделен отдельно и вмещает их все.
        unsafe {
            grown.pointer.as_ptr().copy_from_nonoverlapping(self.pointer.as_ptr(), length);
        }

        swap(self, &mut grown);
    }

    fn layout(capacity: usize) -> Layout {
        Layout::array::<T>(capacity).expect("размер блока не помещается в адресное пространство")
    }
}

impl<T> Drop for RawVec<T> {
    fn drop(&mut self) {
        if self.capacity == 0 {
            return;
        }

        // SAFETY: блок выделен в `with_capacity` той же раскладкой и освобождается один раз.
        unsafe { dealloc(self.pointer.as_ptr().cast(), Self::layout(self.capacity)) };
    }
}
```

Разберите по частям:

- **Нулевая ёмкость.** Пустой массив памяти не занимает: `pointer` — висячий указатель `NonNull::dangling()`, а `capacity == 0` служит признаком «выделения не было». Ни `alloc`, ни `dealloc` с нулевым размером вызывать нельзя.
- **Раскладка.** `Layout::array::<T>(capacity)` описывает блок: размер `capacity * size_of::<T>()` и выравнивание `T` (урок 13.5). `alloc` и `dealloc` должны получить одну и ту же раскладку — поэтому она собрана в одной функции `layout`.
- **Неудача выделения.** `alloc` возвращает нулевой указатель, если памяти не хватило. Паниковать здесь нельзя: раскрутка сама может попросить память. `handle_alloc_error` завершает процесс.
- **Рост.** Новый блок вдвое больше старого, первый — на четыре элемента. Элементы переносятся `copy_from_nonoverlapping`: это перемещение, а не копирование — после переноса старым блоком никто не пользуется, и его `Drop` только освобождает память.
- **Типы нулевого размера** остаются за рамками: для них «ёмкость» и «адрес» не имеют смысла. Проверка `size_of::<T>() > 0` стоит прямо перед выделением памяти.

## Этап 3. Массив

`MiniVec<T>` — сама обёртка. Все функции открытого интерфейса безопасны; каждый блок `unsafe` опирается на инвариант и объясняет, почему тот выполнен.

**Файл `src/mini_vec.rs`**

```rust,ignore
//! Динамический массив `MiniVec`: элементы, инвариант и методы.

use std::fmt;
use std::mem::replace;
use std::ops::{Deref, DerefMut};
use std::slice;

use crate::iter::IntoIter;
use crate::raw_vec::RawVec;

/// Динамический массив, который сам владеет памятью под элементы.
///
/// Инвариант: в блоке `raw` инициализированы ровно первые `length` элементов,
/// и `length` не превышает ёмкости блока. Каждый метод обязан сохранить его.
///
/// Типы нулевого размера не поддерживаются.
pub struct MiniVec<T> {
    raw: RawVec<T>,
    length: usize,
}

impl<T> MiniVec<T> {
    /// Пустой массив без выделенной памяти.
    pub fn new() -> Self {
        Self {
            raw: RawVec::with_capacity(0),
            length: 0,
        }
    }

    /// Пустой массив с запасом памяти под `capacity` элементов.
    ///
    /// # Panics
    ///
    /// Паникует, если `T` — тип нулевого размера и `capacity` больше нуля.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            raw: RawVec::with_capacity(capacity),
            length: 0,
        }
    }

    /// Сколько элементов в массиве.
    pub fn len(&self) -> usize {
        self.length
    }

    /// Пуст ли массив.
    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    /// Сколько элементов помещается без роста.
    pub fn capacity(&self) -> usize {
        self.raw.capacity()
    }

    /// Добавляет элемент в конец, при необходимости увеличивая блок.
    ///
    /// # Panics
    ///
    /// Паникует, если `T` — тип нулевого размера и массив заполнился.
    pub fn push(&mut self, value: T) {
        if self.length == self.raw.capacity() {
            self.raw.grow(self.length);
        }

        // SAFETY: после возможного роста `length` меньше ёмкости. Слот за последним
        // элементом не инициализирован, поэтому запись через `write` не вызовет
        // чужой `Drop`.
        unsafe { self.raw.as_mut_ptr().add(self.length).write(value) };

        self.length += 1;
    }

    /// Удаляет и возвращает последний элемент.
    pub fn pop(&mut self) -> Option<T> {
        if self.length == 0 {
            return None;
        }

        self.length -= 1;

        // SAFETY: элемент с индексом `length` был добавлен раньше и ещё не считывался.
        // После `read` он считается перемещённым и при уничтожении массива пропускается.
        Some(unsafe { self.raw.as_mut_ptr().add(self.length).read() })
    }

    /// Удаляет все элементы.
    pub fn clear(&mut self) {
        while self.pop().is_some() {}
    }

    /// Оставляет первые `length` элементов.
    pub fn truncate(&mut self, length: usize) {
        while self.length > length {
            self.pop();
        }
    }

    /// Вставляет элемент по индексу, сдвигая хвост вправо.
    ///
    /// # Panics
    ///
    /// Паникует, если `index` больше длины массива.
    pub fn insert(&mut self, index: usize, value: T) {
        assert!(index <= self.length, "индекс {index} вне массива длины {}", self.length);

        if self.length == self.raw.capacity() {
            self.raw.grow(self.length);
        }

        // SAFETY: после роста `length` меньше ёмкости, поэтому индекс `length + 1`
        // не выходит за границу блока; `copy_from` допускает перекрытие областей.
        unsafe {
            let pointer = self.raw.as_mut_ptr();

            pointer.add(index + 1).copy_from(pointer.add(index), self.length - index);
            pointer.add(index).write(value);
        }

        self.length += 1;
    }

    /// Удаляет и возвращает элемент по индексу, сдвигая хвост влево.
    ///
    /// # Panics
    ///
    /// Паникует, если `index` не меньше длины массива.
    pub fn remove(&mut self, index: usize) -> T {
        assert!(index < self.length, "индекс {index} вне массива длины {}", self.length);

        self.length -= 1;

        // SAFETY: `index` меньше старой длины, поэтому элемент инициализирован.
        // После `read` он считается перемещённым; хвост сдвигается на его место.
        unsafe {
            let pointer = self.raw.as_mut_ptr();
            let value = pointer.add(index).read();

            pointer.add(index).copy_from(pointer.add(index + 1), self.length - index);

            value
        }
    }

    /// Элементы как срез только для чтения.
    pub fn as_slice(&self) -> &[T] {
        self
    }

    /// Элементы как изменяемый срез.
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        self
    }
}

impl<T> Deref for MiniVec<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        // SAFETY: первые `length` элементов инициализированы — инвариант типа.
        unsafe { slice::from_raw_parts(self.raw.as_ptr(), self.length) }
    }
}

impl<T> DerefMut for MiniVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        // SAFETY: как в `Deref`; `&mut self` даёт право менять элементы.
        unsafe { slice::from_raw_parts_mut(self.raw.as_mut_ptr(), self.length) }
    }
}

impl<T> Drop for MiniVec<T> {
    fn drop(&mut self) {
        self.clear();
    }
}

impl<T: Clone> Clone for MiniVec<T> {
    fn clone(&self) -> Self {
        let mut copy = MiniVec::with_capacity(self.length);

        for value in self.iter() {
            copy.push(value.clone());
        }

        copy
    }
}

impl<T> Default for MiniVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: fmt::Debug> fmt::Debug for MiniVec<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_slice(), formatter)
    }
}

impl<T> FromIterator<T> for MiniVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut vec = MiniVec::new();

        for value in iter {
            vec.push(value);
        }

        vec
    }
}

impl<T> IntoIterator for MiniVec<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> IntoIter<T> {
        let mut vec = self;

        // Блок переходит итератору; массив остаётся пустым, и его `Drop` ничего не делает.
        let raw = replace(&mut vec.raw, RawVec::with_capacity(0));
        let length = replace(&mut vec.length, 0);

        IntoIter::new(raw, length)
    }
}

// SAFETY: массив единолично владеет блоком памяти; после переноса в другой поток
// прежний поток теряет к нему доступ.
unsafe impl<T: Send> Send for MiniVec<T> {}

// SAFETY: через общую ссылку элементы только читаются; менять их может только `&mut`.
unsafe impl<T: Sync> Sync for MiniVec<T> {}
```

Разберите по частям:

- **`push`.** Если место кончилось, блок растёт; после этого `length` меньше ёмкости, и слот с индексом `length` законен. Длина увеличивается последней — когда элемент уже записан: сбой до этого оставляет массив в согласованном состоянии.
- **`pop`.** Длина уменьшается первой, чтобы новый `length` указывал на последний элемент. `read` забирает элемент, а уменьшение длины одновременно сообщает `Drop`, что элемент больше не принадлежит массиву.
- **`insert` и `remove`.** Оба сначала проверяют индекс через `assert!`, потом при необходимости растут и только потом входят в блок `unsafe` (урок 13.7). Хвост сдвигается `copy_from`: это `memmove`, области могут перекрываться.
- **Срезы.** `Deref` и `DerefMut` отдают первые `length` элементов. Благодаря этому у `MiniVec` появляются индексация, `iter` и всё остальное, что умеет `[T]`.
- **`Drop` и типажи.** `Drop` уничтожает элементы через `pop` — по одному, ровно один раз. `Clone` — глубокая копия: новый массив и новые элементы. `Send` и `Sync` реализуются с условием на `T`: массив можно передавать в другой поток ровно тогда, когда можно передавать его элементы.
- **`into_iter`.** Блок переходит итератору через `mem::replace`, а массив остаётся пустым: его `Drop` в конце функции ничего не делает и ничего не освобождает дважды.

## Этап 4. Итератор

`IntoIter<T>` забирает блок у массива и отдаёт элементы по одному. Его собственный инвариант: элементы до `position` уже отданы, остальные принадлежат итератору.

**Файл `src/iter.rs`**

```rust,ignore
//! Итератор по значению: забирает элементы у `MiniVec` по одному.

use std::fmt;
use std::iter::FusedIterator;
use std::slice;

use crate::raw_vec::RawVec;

/// Итератор, который отдаёт элементы массива, забирая их у блока памяти.
///
/// Инвариант: элементы с индексами от `position` до `length` ещё принадлежат
/// итератору; элементы до `position` уже отданы наружу и повторно не трогаются.
#[must_use = "итераторы ленивы: без обхода они ничего не делают"]
pub struct IntoIter<T> {
    raw: RawVec<T>,
    position: usize,
    length: usize,
}

impl<T> IntoIter<T> {
    pub(crate) fn new(raw: RawVec<T>, length: usize) -> Self {
        Self {
            raw,
            position: 0,
            length,
        }
    }

    /// Элементы, которые итератор ещё не отдал.
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: элементы от `position` до `length` инициализированы — инвариант итератора.
        unsafe { slice::from_raw_parts(self.raw.as_ptr().add(self.position), self.remaining()) }
    }

    fn remaining(&self) -> usize {
        self.length - self.position
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.position == self.length {
            return None;
        }

        // SAFETY: элемент с индексом `position` инициализирован. После `read` он считается
        // перемещённым: итератор не отдаст его снова и не станет уничтожать.
        let value = unsafe { self.raw.as_mut_ptr().add(self.position).read() };

        self.position += 1;

        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining(), Some(self.remaining()))
    }
}

impl<T> ExactSizeIterator for IntoIter<T> {}

impl<T> FusedIterator for IntoIter<T> {}

impl<T> Drop for IntoIter<T> {
    fn drop(&mut self) {
        // Неотданные элементы уничтожаются здесь ровно один раз; память освободит `RawVec`.
        while self.next().is_some() {}
    }
}

impl<T> fmt::Debug for IntoIter<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_slice(), formatter)
    }
}

// SAFETY: итератор единолично владеет блоком памяти; после переноса в другой поток
// прежний поток теряет к нему доступ.
unsafe impl<T: Send> Send for IntoIter<T> {}

// SAFETY: через общую ссылку элементы только читаются.
unsafe impl<T: Sync> Sync for IntoIter<T> {}
```

- **`next`.** Читает элемент через `read` и сдвигает `position`. Прочитанный элемент больше не принадлежит блоку.
- **`Drop`.** Если итератор бросили на полпути, неотданные элементы нужно уничтожить — ровно один раз. Цикл по `next` делает это, не повторяя код чтения; память затем освобождает `RawVec` в собственном `Drop`.
- **`as_slice`.** Показывает остаток — удобно в тестах и отладке.

## Этап 5. Корень библиотеки

`lib.rs` прячет внутренние модули и открывает наружу два имени.

**Файл `src/lib.rs`**

```rust,ignore
//! `MiniVec` — учебный динамический массив на сырых указателях.
//!
//! Снаружи это обычный безопасный контейнер; всё небезопасное спрятано в трёх
//! модулях. Проверка — тестами и интерпретатором Miri (урок 13.4):
//!
//! ```console
//! $ cargo test
//! $ cargo +nightly miri test
//! ```
//!
//! Типы нулевого размера не поддерживаются: работа с ними остаётся заданием
//! для самостоятельного расширения.

mod iter;
mod mini_vec;
mod raw_vec;

pub use iter::IntoIter;
pub use mini_vec::MiniVec;
```

## Этап 6. Тесты

Тесты работают только через открытый интерфейс, как обычный пользователь библиотеки. Главный из них — `behaviour_matches_std_vec`: две тысячи случайных шагов `push`, `pop` и `remove` повторяются над `MiniVec` и над `Vec`, и после каждого шага содержимое сравнивается. Генератор случайных чисел — линейный конгруэнтный: он умножает состояние на большую константу и сдвигает биты, поэтому последовательность каждый раз одна и та же.

**Файл `tests/mini_vec.rs`**

```rust,ignore
//! Интеграционные тесты `MiniVec` через открытый интерфейс.
//!
//! Кроме `cargo test`, их нужно прогнать через Miri — интерпретатор проверит
//! каждое обращение к памяти: `cargo +nightly miri test`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use minivec::{IntoIter, MiniVec};

fn require_send<T: Send>() {}
fn require_sync<T: Sync>() {}

#[test]
fn new_vec_is_empty_and_has_no_capacity() {
    let vec: MiniVec<i32> = MiniVec::new();

    assert!(vec.is_empty());
    assert_eq!(vec.len(), 0);
    assert_eq!(vec.capacity(), 0);
    assert_eq!(format!("{vec:?}"), "[]");
}

#[test]
fn push_and_pop_behave_like_a_stack() {
    let mut vec = MiniVec::new();

    assert_eq!(vec.pop(), None);
    vec.push(1);
    vec.push(2);

    assert_eq!(vec.len(), 2);
    assert_eq!(vec.pop(), Some(2));
    assert_eq!(vec.pop(), Some(1));
    assert_eq!(vec.pop(), None);
}

#[test]
fn push_grows_the_storage() {
    let mut vec = MiniVec::with_capacity(2);

    for value in 0..100 {
        vec.push(value);
        assert_eq!(vec.len(), value as usize + 1);
    }

    assert_eq!(vec.capacity(), 128);
    assert_eq!(vec[99], 99);
}

#[test]
fn elements_are_available_as_a_slice() {
    let mut vec: MiniVec<&str> = MiniVec::new();
    vec.push("uno");
    vec.push("dos");

    assert_eq!(vec.as_slice(), &["uno", "dos"][..]);

    vec.as_mut_slice()[1] = "dos dos";

    assert_eq!(vec[1], "dos dos");
}

#[test]
fn insert_and_remove_shift_the_tail() {
    let mut vec: MiniVec<i32> = (0..5).collect();

    vec.insert(2, 99);
    assert_eq!(vec.as_slice(), &[0, 1, 99, 2, 3, 4][..]);

    assert_eq!(vec.remove(2), 99);
    assert_eq!(vec.as_slice(), &[0, 1, 2, 3, 4][..]);

    vec.insert(5, 50);
    assert_eq!(vec.as_slice(), &[0, 1, 2, 3, 4, 50][..]);

    assert_eq!(vec.remove(5), 50);
    assert_eq!(vec.remove(0), 0);
    assert_eq!(vec.as_slice(), &[1, 2, 3, 4][..]);
}

#[test]
fn insert_into_a_full_vec_grows_it_first() {
    let mut vec: MiniVec<i32> = MiniVec::with_capacity(2);

    vec.push(1);
    vec.push(2);
    vec.insert(0, 0);

    assert_eq!(vec.as_slice(), &[0, 1, 2][..]);
}

#[test]
#[should_panic(expected = "вне массива")]
fn insert_past_the_end_panics() {
    let mut vec: MiniVec<i32> = MiniVec::new();

    vec.insert(1, 1);
}

#[test]
#[should_panic(expected = "вне массива")]
fn remove_from_an_empty_vec_panics() {
    let mut vec: MiniVec<i32> = MiniVec::new();

    vec.remove(0);
}

#[test]
fn truncate_and_clear_drop_the_tail() {
    let mut vec: MiniVec<i32> = (0..10).collect();

    vec.truncate(4);
    assert_eq!(vec.as_slice(), &[0, 1, 2, 3][..]);

    vec.clear();
    assert!(vec.is_empty());
    assert_eq!(vec.capacity(), 16);
}

#[test]
fn clone_is_independent() {
    let mut vec: MiniVec<String> = MiniVec::new();
    vec.push("uno".to_owned());

    let mut copy = vec.clone();
    copy.push("dos".to_owned());

    assert_eq!(vec.len(), 1);
    assert_eq!(copy.len(), 2);
    assert_eq!(vec.as_slice(), &["uno".to_owned()][..]);
}

#[test]
fn elements_are_dropped_exactly_once() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);

    struct Counter;

    impl Drop for Counter {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }

    let mut vec: MiniVec<Counter> = MiniVec::new();

    for _ in 0..10 {
        vec.push(Counter);
    }

    vec.pop();
    vec.remove(0);
    drop(vec);

    assert_eq!(DROPS.load(Ordering::SeqCst), 10);
}

#[test]
fn into_iter_yields_every_element_once() {
    let vec: MiniVec<i32> = (0..5).collect();
    let collected: Vec<i32> = vec.into_iter().collect();

    assert_eq!(collected, (0..5).collect::<Vec<i32>>());
}

#[test]
fn into_iter_can_be_partially_consumed() {
    let mut iter: IntoIter<i32> = (0..5).collect::<MiniVec<i32>>().into_iter();

    assert_eq!(iter.as_slice(), &[0, 1, 2, 3, 4][..]);
    assert_eq!(iter.next(), Some(0));
    assert_eq!(iter.as_slice(), &[1, 2, 3, 4][..]);
    assert_eq!(iter.len(), 4);
    assert_eq!(format!("{iter:?}"), "[1, 2, 3, 4]");
}

#[test]
fn behaviour_matches_std_vec() {
    let mut mine: MiniVec<i32> = MiniVec::new();
    let mut reference: Vec<i32> = Vec::new();
    let mut state = 42u64;

    for step in 0..2_000 {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);

        match (state >> 33) % 4 {
            0 | 1 => {
                mine.push(step as i32);
                reference.push(step as i32);
            }
            2 => {
                assert_eq!(mine.pop(), reference.pop());
            }
            _ => {
                if mine.is_empty() {
                    continue;
                }

                let index = (state >> 20) as usize % mine.len();

                assert_eq!(mine.remove(index), reference.remove(index));
            }
        }

        assert_eq!(mine.as_slice(), reference.as_slice());
    }
}

#[test]
fn vec_is_send_and_sync_when_the_element_is() {
    require_send::<MiniVec<i32>>();
    require_sync::<MiniVec<i32>>();
    require_send::<IntoIter<String>>();

    let vec: MiniVec<String> = (0..3).map(|number| number.to_string()).collect();

    let handle = thread::spawn(move || vec.into_iter().count());

    assert_eq!(handle.join().expect("поток не паниковал"), 3);
}
```

`elements_are_dropped_exactly_once` считает вызовы `Drop` в атомарном счётчике: десять элементов, два удалены вручную, остальные — вместе с массивом; счётчик должен показать десять. Под Miri тот же тест ловит двойное освобождение, которого счётчик мог бы и не заметить.

## Этап 7. Прогон и Miri

```console
$ cargo test
$ cargo +nightly miri test
```

В выводе Miri ищите две вещи: строку `test result: ok` и отсутствие сообщений `Undefined Behavior` и `memory leak`. Miri работает медленно, но две тысячи шагов над массивом — это секунды.

Если Miri сообщает об ошибке, в сообщении указано точное место и нарушенное обещание: чтение неинициализированной памяти, освобождение чужого блока, повторное уничтожение. Чаще всего причина — метод, который забыл обновить `length` до или после небезопасной операции.

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
$ cargo +nightly miri test
```

Проект засчитан, если первые три команды молчат или заканчиваются строками `test result: ok`, а Miri не находит ни одной ошибки. Проверьте руками:

- инвариант: добавьте `debug_assert!(self.length <= self.raw.capacity())` в начало каждого метода, который меняет массив, и прогоните тесты;
- граница: в открытый интерфейс не выходит ни одного сырого указателя, и среди открытых функций нет `unsafe`;
- рост: `MiniVec::with_capacity(2)` после ста `push` имеет ёмкость 128 — шесть удвоений;
- уничтожение: счётчик в `elements_are_dropped_exactly_once` показывает десять при любом порядке тестов.

## Справочная реализация

Готовый проект — в папке `project/`: библиотека из трёх модулей без зависимостей и пятнадцать интеграционных тестов. Все тесты подходят для Miri: внешний код в них не вызывается.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Учебная реализация `Vec` | [Книга «The Rustonomicon», «Implementing Vec»](https://doc.rust-lang.org/nomicon/vec/vec.html) · [«Layout»](https://doc.rust-lang.org/nomicon/vec/vec-layout.html) · [«Allocating»](https://doc.rust-lang.org/nomicon/vec/vec-alloc.html) · [«Push and Pop»](https://doc.rust-lang.org/nomicon/vec/vec-push-pop.html) |
| Выделение памяти | [`std::alloc`](https://doc.rust-lang.org/std/alloc/index.html) · [`alloc`](https://doc.rust-lang.org/std/alloc/fn.alloc.html) · [`dealloc`](https://doc.rust-lang.org/std/alloc/fn.dealloc.html) · [`Layout`](https://doc.rust-lang.org/std/alloc/struct.Layout.html) |
| Работа с памятью | [`NonNull`](https://doc.rust-lang.org/std/ptr/struct.NonNull.html) · [`ptr::read`](https://doc.rust-lang.org/std/ptr/fn.read.html) · [`ptr::write`](https://doc.rust-lang.org/std/ptr/fn.write.html) · [`copy_from_nonoverlapping`](https://doc.rust-lang.org/std/primitive.pointer.html#method.copy_from_nonoverlapping) |
| Интерфейс контейнера | [`Deref`](https://doc.rust-lang.org/std/ops/trait.Deref.html) · [`FromIterator`](https://doc.rust-lang.org/std/iter/trait.FromIterator.html) · [`IntoIterator`](https://doc.rust-lang.org/std/iter/trait.IntoIterator.html) · [`ExactSizeIterator`](https://doc.rust-lang.org/std/iter/trait.ExactSizeIterator.html) |
| Обёртки и раскладка | [Справочник: раскладка типов](https://doc.rust-lang.org/reference/type-layout.html) · [Книга «The Rustonomicon», «Working with Unsafe»](https://doc.rust-lang.org/nomicon/working-with-unsafe.html) |
| Проверка | [Репозиторий Miri](https://github.com/rust-lang/miri) · [cargo-nextest: запуск Miri](https://nexte.st/docs/integrations/miri/) |

## Задания для самостоятельного расширения

1. **Типы нулевого размера.** Поддержите `MiniVec<()>`: для них память не нужна, ёмкость считается бесконечной, а указатель остаётся висячим. Подсказка: уберите проверку `size_of` и не вызывайте `alloc`, когда размер элемента равен нулю; сверьтесь с главой [«ZSTs»](https://doc.rust-lang.org/nomicon/vec-zsts.html) учебной реализации `Vec`.
2. **`shrink_to_fit`.** Метод, который выделяет блок точно по длине, если запас больше половины ёмкости. Подсказка: это тот же `grow` с другой ёмкостью; разберите случай нулевой длины отдельно.
3. **`swap_remove` и `retain`.** `swap_remove(index)` меняет элемент с последним и удаляет его за один шаг — без сдвига хвоста. `retain(условие)` оставляет только те элементы, для которых условие верно. Подсказка: `retain` удобно писать двумя индексами — место чтения и место записи.
4. **Итераторы по ссылкам.** Реализуйте `IntoIterator` для `&MiniVec<T>` и `&mut MiniVec<T>`, чтобы работал цикл `for value in &vec`. Подсказка: достаточно вернуть `self.as_slice().iter()` и `self.as_mut_slice().iter_mut()`.
5. **Стресс-тест.** Добавьте в `behaviour_matches_std_vec` шаги `insert` и `truncate` и увеличьте число шагов до ста тысяч. Подсказка: сначала прогоните тест без Miri — под интерпретатором он займёт заметно больше времени.
