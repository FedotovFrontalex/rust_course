pub mod lesson_03;
// Заготовка урока 0.4 не компилируется нарочно: его задачи — чинить программы
// по сообщению компилятора. Поэтому с функцией `solutions` она не собирается.
#[cfg(not(feature = "solutions"))]
pub mod lesson_04;

#[cfg(feature = "solutions")]
pub mod solutions;
