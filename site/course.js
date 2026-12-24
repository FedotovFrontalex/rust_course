// Сайт курса: интерактивные тесты и экзамены, проверка задач урока на Rust Playground,
// прогресс читателя (хранится в его браузере), поиск по сайту и цели счётчика посещений.
// Разметку для этого готовит tools/build-site.ps1. Подписи служебных элементов
// сайта переводит ru.js; этот файл загружается после него.
(function () {
    'use strict';

    // ---------- Общее ----------

    // Адрес страницы без имени файла: m01-basics/01-variables, у главной — пусто.
    function pageKey() {
        return location.pathname.replace(/index\.html?$/, '').replace(/\.html?$/, '')
            .replace(/^\/+/, '').replace(/\/+$/, '');
    }
    // Тот же адрес для ссылки из оглавления.
    function keyOf(href) {
        return new URL(href, location.href).pathname.replace(/index\.html?$/, '').replace(/\.html?$/, '')
            .replace(/^\/+/, '').replace(/\/+$/, '');
    }
    // Номер урока по адресу страницы: «1.1», для остальных страниц — null.
    function lessonIdOf(key) {
        const m = key.match(/^m(\d+)-[^/]+\/(\d+)-/);
        return m ? (+m[1]) + '.' + (+m[2]) : null;
    }

    const store = {
        get(key, fallback) {
            try {
                const value = localStorage.getItem('rc:' + key);
                return value === null ? fallback : JSON.parse(value);
            } catch (e) {
                return fallback;
            }
        },
        set(key, value) {
            try { localStorage.setItem('rc:' + key, JSON.stringify(value)); } catch (e) { }
        }
    };

    const progress = store.get('progress', null) || { done: {}, last: null };
    if (!progress.done) progress.done = {};

    let counterId = false;
    // Цель счётчика посещений: идентификатор берётся из его кода на странице.
    function goal(name, params) {
        try {
            if (!counterId) {
                for (const script of document.scripts) {
                    const m = /ym\((\d+),\s*'init'/.exec(script.textContent || '');
                    if (m) { counterId = m[1]; break; }
                }
            }
            if (counterId && typeof window.ym === 'function') {
                window.ym(counterId, 'reachGoal', name, params || {});
            }
        } catch (e) { }
    }

    function element(tag, cls, text) {
        const node = document.createElement(tag);
        if (cls) node.className = cls;
        if (text) node.textContent = text;
        return node;
    }

    const key = pageKey();
    const lessonId = lessonIdOf(key);
    const where = { lesson: lessonId || key || 'main' };
    const onPrintPage = /print\.html?$/.test(location.pathname);
    const main = document.querySelector('main');

    // Корень сайта: там лежит этот сценарий, индекс поиска и список умений.
    function rootUrl() {
        const own = Array.from(document.scripts).map(script => script.src).find(src => /\/course-[0-9a-f]+\.js$/.test(src));
        return new URL('.', own || location.href);
    }

    // ---------- Тесты и экзамены ----------

    // Вопрос начинается абзацем «**N.** текст», варианты — строками «а) …».
    function questionNumber(node) {
        if (node.nodeType !== 1 || node.tagName !== 'P') return 0;
        const first = node.firstElementChild;
        if (!first || first.tagName !== 'STRONG') return 0;
        const m = /^(\d+)\.\s*$/.exec(first.textContent.trim());
        return m ? +m[1] : 0;
    }

    // Абзац с вариантами разбивается по переводам строки на строки «а) текст».
    // Перевод строки — тег <br> (два пробела в конце строки урока) или мягкий
    // перенос, который mdBook оставляет в тексте. Возвращает null, если абзац
    // не начинается с варианта.
    function splitOptions(paragraph) {
        const lines = [[]];
        for (const node of paragraph.childNodes) {
            if (node.nodeType === 3) {
                const pieces = node.nodeValue.split('\n');
                pieces.forEach((piece, i) => {
                    if (i > 0) lines.push([]);
                    if (piece !== '') lines[lines.length - 1].push(document.createTextNode(piece));
                });
            } else if (node.nodeType === 1 && node.tagName === 'BR') lines.push([]);
            else lines[lines.length - 1].push(node);
        }
        const firstText = lines[0][0] && lines[0][0].nodeValue ? lines[0][0].nodeValue : '';
        if (!/^([а-яa-z])\)\s*/.test(firstText)) return null;
        const options = [];
        for (const line of lines) {
            const text = line[0] && line[0].nodeValue ? line[0].nodeValue : '';
            const m = /^([а-яa-z])\)\s*/.exec(text);
            if (m) {
                const nodes = line.slice();
                if (text.length > m[0].length) {
                    const rest = nodes[0].cloneNode();
                    rest.nodeValue = text.slice(m[0].length);
                    nodes[0] = rest;
                } else {
                    nodes.shift();
                }
                options.push({ letter: m[1], nodes: nodes });
            } else if (line.length) {
                options.push({ letter: null, nodes: line.slice() });
            }
        }
        return options;
    }

    // Ответы к вопросам: абзацы «**N.** б) — пояснение» или «**N.** текст»
    // для открытого вопроса. Если в экзамене есть только таблица ключа,
    // верные варианты берутся из неё.
    function readAnswers(box) {
        const answers = {};
        if (!box) return answers;
        for (const p of box.querySelectorAll('p')) {
            const n = questionNumber(p);
            if (!n || answers[n]) continue;
            const rest = p.cloneNode(true);
            rest.removeChild(rest.firstElementChild);
            let letter = null;
            const first = rest.firstChild;
            const text = first && first.nodeValue ? first.nodeValue : '';
            const m = /^\s*([а-яa-z])\)\s*[—–-]?\s*/.exec(text);
            if (m) {
                letter = m[1];
                if (first.nodeValue.length > m[0].length) first.nodeValue = first.nodeValue.slice(m[0].length);
                else rest.removeChild(first);
            } else if (first) {
                first.nodeValue = first.nodeValue.replace(/^\s+/, '');
            }
            answers[n] = { letter: letter, nodes: Array.from(rest.childNodes) };
        }
        const numbers = [];
        const letters = [];
        for (const row of box.querySelectorAll('tr')) {
            const cells = Array.from(row.children).map(cell => cell.textContent.trim());
            if (cells[0] === 'Вопрос') numbers.push.apply(numbers, cells.slice(1));
            else if (cells[0] === 'Ответ') letters.push.apply(letters, cells.slice(1));
        }
        numbers.forEach((n, i) => {
            const known = letters[i] && letters[i].length === 1 ? letters[i] : null;
            if (!answers[+n]) answers[+n] = { letter: known, nodes: [] };
            else if (!answers[+n].letter) answers[+n].letter = known;
        });
        return answers;
    }

    // Из раздела «Тест» («Вопросы» у экзамена) собирается интерактивный тест.
    // Ответы скрыты, пока на все вопросы не дан ответ; после проверки пояснение
    // появляется под каждым вопросом, а блок ответов открывается.
    function buildQuiz(heading, answersBox, saved) {
        const isExam = heading.textContent.trim() === 'Вопросы';
        const answers = readAnswers(answersBox);
        const quiz = element('div', 'rc-quiz');
        const questions = [];
        let current = null;
        let node = heading.nextSibling;
        while (node && !(node.nodeType === 1 && /^H[1-6]$/.test(node.tagName))) {
            const next = node.nextSibling;
            const number = questionNumber(node);
            if (number) {
                current = element('div', 'rc-q');
                current.dataset.n = number;
                current.question = { number: number, options: [], chosen: null };
                questions.push(current.question);
                node.parentNode.removeChild(node);
                node.classList.add('rc-q-text');
                current.appendChild(node);
                quiz.appendChild(current);
            } else if (current && node.nodeType === 1) {
                const options = node.tagName === 'P' ? splitOptions(node) : null;
                node.parentNode.removeChild(node);
                if (options) {
                    for (const option of options) {
                        if (option.letter === null) {
                            const extra = element('p');
                            for (const part of option.nodes) extra.appendChild(part);
                            current.appendChild(extra);
                            continue;
                        }
                        current.question.options.push(option);
                        const label = element('label', 'rc-opt');
                        const input = element('input');
                        input.type = 'radio';
                        input.name = 'rc-question-' + questions.length;
                        input.value = option.letter;
                        label.appendChild(input);
                        label.appendChild(element('span', 'rc-opt-letter', option.letter + ')'));
                        const text = element('span', 'rc-opt-text');
                        for (const part of option.nodes) text.appendChild(part);
                        label.appendChild(text);
                        current.appendChild(label);
                    }
                } else {
                    current.appendChild(node);
                }
            }
            node = next;
        }
        heading.parentNode.insertBefore(quiz, heading.nextSibling);

        // Открытые вопросы: поле для своего ответа, оно не проверяется автоматически.
        for (const q of questions) {
            if (q.options.length === 0) {
                const area = element('textarea', 'rc-open');
                area.rows = 3;
                area.placeholder = 'Свой ответ (не проверяется автоматически)';
                area.setAttribute('aria-label', 'Свой ответ');
                quiz.querySelector('.rc-q[data-n="' + q.number + '"]').appendChild(area);
            }
        }

        const bar = element('div', 'rc-quiz-bar');
        const status = element('span', 'rc-quiz-status');
        const finish = element('button', 'rc-button rc-finish', isExam ? 'Проверить ответы' : 'Проверить тест');
        finish.type = 'button';
        bar.appendChild(status);
        bar.appendChild(finish);
        quiz.appendChild(bar);

        const graded = questions.filter(q => q.options.length > 0);
        let finished = false;

        function updateStatus() {
            const answered = graded.filter(q => q.chosen !== null).length;
            status.textContent = answered < graded.length
                ? 'Отвечено ' + answered + ' из ' + graded.length
                : 'На все вопросы есть ответ — можно проверять.';
            finish.disabled = answered < graded.length || finished;
        }

        function finishQuiz() {
            if (finished || graded.some(q => q.chosen === null)) return;
            finished = true;
            let correct = 0;
            const state = {};
            for (const q of questions) {
                const box = quiz.querySelector('.rc-q[data-n="' + q.number + '"]');
                const answer = answers[q.number] || { letter: null, nodes: [] };
                state[q.number] = q.chosen;
                const right = q.chosen !== null && q.chosen === answer.letter;
                if (right) correct++;
                for (const label of box.querySelectorAll('.rc-opt')) {
                    const input = label.querySelector('input');
                    input.disabled = true;
                    if (input.value === answer.letter) label.classList.add('rc-correct');
                    else if (input.checked) label.classList.add('rc-wrong');
                }
                if (box.querySelector('.rc-open')) box.querySelector('.rc-open').disabled = true;
                const expl = element('div', 'rc-expl');
                expl.appendChild(element('div', 'rc-expl-title', q.options.length
                    ? 'Верный ответ: ' + answer.letter + ')'
                    : 'Разбор вопроса'));
                if (answer.nodes.length) {
                    const p = element('p');
                    for (const part of answer.nodes) p.appendChild(part.cloneNode(true));
                    expl.appendChild(p);
                }
                box.appendChild(expl);
            }
            const percent = graded.length ? Math.round(correct * 100 / graded.length) : 0;
            const result = element('div', 'rc-quiz-result');
            result.appendChild(element('div', 'rc-quiz-score', 'Верных ответов: ' + correct + ' из ' + graded.length
                + (graded.length > 1 ? ' (' + percent + '%)' : '')));
            if (isExam) {
                result.appendChild(element('p', '', percent >= 80
                    ? 'Порог зачёта пройден. Открытый вопрос и практические задачи оцените сами: их разбор открывается ниже.'
                    : 'Ниже порога зачёта (80%). Вернитесь к урокам, указанным в пояснениях, и пройдите экзамен заново.'));
            }
            const restart = element('button', 'rc-button rc-restart', 'Пройти заново');
            restart.type = 'button';
            restart.addEventListener('click', () => {
                store.set('quiz:' + key, null);
                location.reload();
            });
            result.appendChild(restart);
            quiz.insertBefore(result, bar);
            bar.remove();
            if (answersBox) answersBox.hidden = false;
            // Решения практических задач экзамена открываются вместе с ключом.
            for (const details of main.querySelectorAll('details.rc-solution[hidden]')) details.hidden = false;
            store.set('quiz:' + key, { answers: state });
            goal(isExam ? 'exam_done' : 'quiz_done', where);
            if (!isExam && lessonId !== null) setLessonDone(true);
        }

        quiz.addEventListener('change', event => {
            const input = event.target;
            if (input.type !== 'radio' || finished) return;
            const q = questions[+input.name.replace('rc-question-', '') - 1];
            q.chosen = input.value;
            updateStatus();
        });
        finish.addEventListener('click', finishQuiz);
        updateStatus();

        // Пройденный тест показывается в том же виде после возврата на страницу.
        if (saved && saved.answers) {
            for (const q of questions) {
                if (!saved.answers[q.number]) continue;
                const input = quiz.querySelector('.rc-q[data-n="' + q.number + '"] input[value="' + saved.answers[q.number] + '"]');
                if (input) {
                    input.checked = true;
                    q.chosen = input.value;
                }
            }
            updateStatus();
            finishQuiz();
        }
    }

    function initQuiz() {
        if (!main || onPrintPage) return;
        let heading = null;
        for (const h of main.querySelectorAll('h2')) {
            const title = h.textContent.trim();
            if ((title === 'Тест' || title === 'Вопросы') && !h.closest('.rc-answers')) { heading = h; break; }
        }
        if (heading) buildQuiz(heading, main.querySelector('.rc-answers'), store.get('quiz:' + key, null));
    }

    // ---------- Проверка задач на Rust Playground ----------

    // У блока с классом check кнопка запуска отправляет код вместе с тестами урока
    // (они лежат в соседнем скрытом элементе) на Rust Playground.
    function initPractice() {
        for (const pre of document.querySelectorAll('pre.playground')) {
            const code = pre.querySelector('code');
            if (!code || !code.classList.contains('check')) continue;
            const tests = pre.previousElementSibling;
            if (tests && tests.classList.contains('rc-tests')) attachCheck(pre, code, tests.textContent);
        }
    }

    function attachCheck(pre, code, tests) {
        const edition = (code.className.match(/edition(\d{4})/) || [])[1] || '2024';

        function run() {
            const text = window.ace && code.classList.contains('editable')
                ? window.ace.edit(code).getValue() : code.textContent;
            let result = pre.parentNode.querySelector(':scope > .rc-check-result');
            if (result) result.remove();
            result = element('div', 'rc-check-result');
            result.setAttribute('aria-live', 'polite');
            result.appendChild(element('div', 'rc-check-summary', 'Тесты выполняются…'));
            pre.parentNode.insertBefore(result, pre.nextSibling);
            goal('check_task', where);
            const payload = {
                channel: 'stable', mode: 'debug', edition: edition, crateType: 'bin',
                tests: true, backtrace: false,
                code: text + '\n#[cfg(test)]\nmod tests {\n' + tests.replace(/\s+$/, '') + '\n}\n'
            };
            fetch('https://play.rust-lang.org/execute', {
                method: 'POST',
                mode: 'cors',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(payload)
            }).then(response => response.json()).then(data => {
                const summary = result.firstChild;
                const stdout = String(data.stdout || '');
                const failed = /test result: FAILED\. (\d+) passed; (\d+) failed/.exec(stdout);
                if (data.success) {
                    result.classList.add('rc-ok');
                    const m = /test result: ok\. (\d+) passed/.exec(stdout);
                    summary.textContent = m ? 'Все тесты пройдены: ' + m[1] + ' из ' + m[1] + '.'
                        : 'Все тесты пройдены.';
                    goal('task_solved', where);
                } else {
                    result.classList.add('rc-fail');
                    summary.textContent = failed
                        ? 'Пройдено ' + failed[1] + ' из ' + (+failed[1] + +failed[2])
                            + ' тестов. Что не сошлось — в сообщениях ниже; исправьте код и проверьте снова.'
                        : 'Программа не компилируется. Сообщение компилятора — ниже.';
                }
                const output = (stdout + String(data.stderr || ''))
                    .replace(/^( {3}Compiling| {4}Finished| {5}Running).*\n?/gm, '').trim();
                result.appendChild(element('pre', 'rc-check-output', output || 'Нет вывода.'));
            }).catch(error => {
                result.classList.add('rc-fail');
                result.firstChild.textContent = 'Нет связи с Rust Playground: ' + error.message;
            });
        }

        // Кнопка запуска заменяется своей: у неё свой обработчик и своя подпись.
        function bind(button) {
            const own = button.cloneNode(true);
            own.title = 'Проверить';
            own.setAttribute('aria-label', 'Проверить');
            own.hidden = false;
            own.classList.remove('hidden');
            own.addEventListener('click', run);
            button.replaceWith(own);
        }

        const button = pre.querySelector('.buttons button');
        if (button) bind(button);
        else {
            const observer = new MutationObserver(() => {
                const created = pre.querySelector('.buttons button');
                if (created) { observer.disconnect(); bind(created); }
            });
            observer.observe(pre, { childList: true });
        }
        if (window.ace && code.classList.contains('editable')) {
            window.ace.edit(code).commands.addCommand({
                name: 'run', bindKey: { win: 'Ctrl-Enter', mac: 'Ctrl-Enter' }, exec: run
            });
        }
    }

    // ---------- Прогресс ----------

    // Уроки оглавления: номер и ссылка. mdBook повторяет ссылку текущей страницы
    // в оглавлении много раз — берётся первое вхождение каждого урока.
    function sidebarLessons() {
        const seen = new Set();
        const items = [];
        for (const link of document.querySelectorAll('mdbook-sidebar-scrollbox a[href]')) {
            let id = null;
            try { id = lessonIdOf(keyOf(link.getAttribute('href'))); } catch (e) { }
            if (id === null || seen.has(id)) continue;
            seen.add(id);
            items.push({ link: link, id: id });
        }
        return items;
    }

    function setLessonDone(value) {
        progress.done[lessonId] = value;
        store.set('progress', progress);
        paintProgress();
    }

    // Счётчик в оглавлении и отметки пройденных уроков; на главной — «Продолжить».
    function paintProgress() {
        const items = sidebarLessons();
        const box = document.querySelector('mdbook-sidebar-scrollbox');
        if (!box || !items.length) return;
        let panel = box.querySelector('.rc-progress');
        if (!panel) {
            panel = element('div', 'rc-progress');
            box.insertBefore(panel, box.firstChild);
        }
        panel.textContent = '';
        const done = items.filter(item => progress.done[item.id]).length;
        panel.appendChild(element('div', 'rc-progress-text', 'Пройдено ' + done + ' из ' + items.length + ' уроков'));
        const bar = element('div', 'rc-progress-bar');
        const fill = element('i');
        fill.style.width = Math.round(done * 100 / items.length) + '%';
        bar.appendChild(fill);
        panel.appendChild(bar);
        // Отметка ставится каждому повтору ссылки: видимый повтор зависит от страницы.
        for (const link of document.querySelectorAll('mdbook-sidebar-scrollbox a[href]')) {
            let id = null;
            try { id = lessonIdOf(keyOf(link.getAttribute('href'))); } catch (e) { }
            const row = link.closest('li');
            if (id !== null && row) row.classList.toggle('rc-done', !!progress.done[id]);
        }
        const resume = document.querySelector('#rc-continue');
        if (resume && !resume.firstChild && progress.last) {
            // Последний урок пройден — предлагаем следующий за ним.
            let next = false;
            let target = progress.last;
            const index = items.findIndex(item => item.id === progress.last.id);
            if (index !== -1 && progress.done[progress.last.id] && items[index + 1]) {
                next = true;
                target = { id: items[index + 1].id, title: items[index + 1].link.textContent.trim(),
                    href: items[index + 1].link.getAttribute('href') };
            }
            // В оглавлении урок назван с номером: «1.2. Простые типы».
            const title = target.title.replace(/^\d+(\.\d+)*\.?\s+/, '');
            const line = element('p');
            line.appendChild(document.createTextNode(next
                ? 'Урок ' + progress.last.id + ' пройден. Следующий — ' + target.id + '. «' + title + '». '
                : 'Вы остановились на уроке ' + target.id + '. «' + title + '». '));
            const go = element('a', 'rc-button', next ? 'Перейти к уроку' : 'Продолжить');
            try { go.href = new URL(target.href, location.href).href; } catch (e) { go.href = target.href; }
            line.appendChild(go);
            const box2 = element('div', 'rc-resume');
            box2.appendChild(line);
            resume.appendChild(box2);
        }
    }

    function initProgress() {
        if (onPrintPage) return;
        const sidebar = document.querySelector('mdbook-sidebar-scrollbox');
        if (sidebar) {
            paintProgress();
            // Оглавление появляется в боковой колонке позже остальной страницы.
            new MutationObserver(paintProgress).observe(sidebar, { childList: true });
        }
        if (lessonId !== null) {
            const title = document.querySelector('main h1');
            progress.last = { id: lessonId, href: location.pathname,
                title: title ? title.textContent.trim() : lessonId };
            store.set('progress', progress);
        }
        if (lessonId === null || !main) return;

        // Кнопка «Урок пройден» — после списка «Что вы теперь умеете».
        const skills = Array.from(main.querySelectorAll('h3')).find(h => h.textContent.trim() === 'Что вы теперь умеете');
        const anchor = skills ? skills.nextElementSibling : null;
        if (anchor) {
            const toggle = element('button', 'rc-button rc-lesson-done');
            toggle.type = 'button';
            const paint = () => {
                const done = !!progress.done[lessonId];
                toggle.textContent = done ? '✓ Урок пройден — отменить' : 'Отметить урок пройденным';
                toggle.classList.toggle('rc-is-done', done);
            };
            toggle.addEventListener('click', () => {
                setLessonDone(!progress.done[lessonId]);
                if (progress.done[lessonId]) goal('lesson_done', where);
                paint();
            });
            paint();
            anchor.parentNode.insertBefore(toggle, anchor.nextSibling);
        }
        // Галочки умений сохраняются в браузере.
        const skillsKey = 'skills:' + key;
        const saved = store.get(skillsKey, []);
        main.querySelectorAll('input[type="checkbox"]').forEach((box, index) => {
            box.disabled = false;
            box.checked = !!saved[index];
            box.addEventListener('change', () => {
                const state = store.get(skillsKey, []);
                state[index] = box.checked;
                store.set(skillsKey, state);
            });
        });
    }

    // ---------- Ссылка для вопросов и предложений ----------

    function initFeedback() {
        const buttons = document.querySelector('.right-buttons');
        if (!buttons || buttons.querySelector('.rc-feedback')) return;
        const link = element('a', 'rc-feedback');
        link.href = 'mailto:request@rust-course.ru?subject=' + encodeURIComponent('Курс Rust')
            + '&body=' + encodeURIComponent('Страница: ' + location.href + '\n\n');
        link.title = 'Вопросы и предложения';
        link.setAttribute('aria-label', 'Вопросы и предложения');
        link.innerHTML = '<span class="fa-svg"><svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><path d="M48 64C21.5 64 0 85.5 0 112c0 15.1 7.1 29.3 19.2 38.4L236.8 313.6c11.4 8.5 27 8.5 38.4 0L492.8 150.4c12.1-9.1 19.2-23.3 19.2-38.4c0-26.5-21.5-48-48-48H48zM0 176V384c0 35.3 28.7 64 64 64H448c35.3 0 64-28.7 64-64V176L294.4 339.2c-22.8 17.1-54 17.1-76.8 0L0 176z"/></svg></span>';
        buttons.appendChild(link);
    }

    // ---------- Поиск по сайту ----------
    // Индекс Pagefind собирается при сборке сайта и лежит в папке pagefind рядом
    // со страницами. Скрипт поиска подгружается, когда читатель впервые открывает окно.
    const searchStrings = {
        placeholder: 'Поиск по курсу',
        clear_search: 'Очистить',
        load_more: 'Показать ещё',
        search_label: 'Поиск по курсу',
        filters_label: 'Фильтры',
        zero_results: 'По запросу «[SEARCH_TERM]» ничего не найдено',
        many_results: 'Результатов по запросу «[SEARCH_TERM]»: [COUNT]',
        one_result: 'По запросу «[SEARCH_TERM]» — одна страница',
        total_zero_results: 'Ничего не найдено',
        total_one_result: 'Один результат',
        total_many_results: 'Результатов: [COUNT]',
        alt_search: 'По запросу «[SEARCH_TERM]» ничего не найдено. Показаны результаты по запросу «[DIFFERENT_TERM]»',
        search_suggestion: 'По запросу «[SEARCH_TERM]» ничего не найдено. Попробуйте один из вариантов:',
        searching: 'Ищем «[SEARCH_TERM]»…',
        results_label: 'Результаты поиска',
        keyboard_navigate: 'перемещение',
        keyboard_select: 'выбрать',
        keyboard_clear: 'очистить',
        keyboard_close: 'закрыть',
        keyboard_search: 'поиск',
        error_search: 'Поиск не выполнился',
        filter_selected_one: 'Выбрано: [COUNT]',
        filter_selected_many: 'Выбрано: [COUNT]',
        input_hint: 'Результаты появятся по мере ввода',
        loading: 'Загрузка'
    };

    function initSearch() {
        const buttons = document.querySelector('.right-buttons');
        if (!buttons || buttons.querySelector('.rc-search-button') || onPrintPage) return;
        const base = rootUrl();
        let overlay = null;
        let loading = null;
        const close = () => { if (overlay) overlay.hidden = true; };
        const focusInput = () => {
            const input = overlay ? overlay.querySelector('input') : null;
            if (input) input.focus();
        };
        const open = () => {
            if (!overlay) {
                overlay = element('div', 'rc-search');
                overlay.innerHTML = '<div class="rc-search-panel" role="dialog" aria-label="Поиск по курсу">' +
                    '<button type="button" class="rc-search-close" aria-label="Закрыть поиск">&times;</button>' +
                    '<div class="rc-search-box"></div></div>';
                overlay.addEventListener('click', event => { if (event.target === overlay) close(); });
                overlay.querySelector('.rc-search-close').addEventListener('click', close);
                document.body.appendChild(overlay);
            }
            overlay.hidden = false;
            if (!loading) {
                const box = overlay.querySelector('.rc-search-box');
                const bundle = new URL('pagefind/', base).href;
                // Стили интерфейса поиска лежат отдельным файлом — скрипт их сам не подключает.
                const load = (tag, props) => new Promise((done, fail) => {
                    const node = document.createElement(tag);
                    node.onload = () => done();
                    node.onerror = () => fail(new Error(props.href || props.src));
                    Object.assign(node, props);
                    document.head.appendChild(node);
                });
                box.textContent = 'Идёт загрузка поиска…';
                loading = Promise.all([
                    load('link', { rel: 'stylesheet', href: bundle + 'pagefind-ui.css' }),
                    load('script', { src: bundle + 'pagefind-ui.js' })
                ]).then(() => {
                    box.textContent = '';
                    new window.PagefindUI({ element: box, bundlePath: bundle, showSubResults: true, showImages: false, translations: searchStrings });
                }).catch(() => {
                    box.textContent = 'Поиск временно недоступен.';
                    loading = null;
                });
            }
            if (loading) loading.then(focusInput, focusInput);
        };
        const toggle = element('button', 'icon-button rc-search-button');
        toggle.type = 'button';
        toggle.title = 'Поиск по курсу (`/`)';
        toggle.setAttribute('aria-label', 'Поиск по курсу');
        toggle.innerHTML = '<span class="fa-svg"><svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><path d="M416 208c0 45.9-14.9 88.3-40 122.7L502.6 457.4c12.5 12.5 12.5 32.8 0 45.3s-32.8 12.5-45.3 0L330.7 376c-34.4 25.2-76.8 40-122.7 40C93.1 416 0 322.9 0 208S93.1 0 208 0S416 93.1 416 208zM208 352a144 144 0 1 0 0-288 144 144 0 1 0 0 288z"/></svg></span>';
        toggle.addEventListener('click', open);
        buttons.insertBefore(toggle, buttons.firstChild);
        document.addEventListener('keydown', event => {
            if (event.key === 'Escape' && overlay && !overlay.hidden) { close(); return; }
            const target = event.target;
            const typing = target && (/^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName) || target.isContentEditable);
            if (typing) return;
            if (event.key === '/' || ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k')) {
                event.preventDefault();
                open();
            }
        });
    }

    // ---------- Карта умений на главной ----------
    // Список умений всех уроков собирается при сборке сайта (skills.json). Отмеченное
    // читателем хранится в его браузере — те же записи, что у галочек на страницах уроков.
    function initSkills() {
        const box = document.getElementById('rc-skills');
        if (!box) return;
        fetch(new URL('skills.json', rootUrl()))
            .then(response => response.ok ? response.json() : null)
            .catch(() => null)
            .then(catalog => {
                if (!catalog || !catalog.length) return;
                let marked = 0;
                let total = 0;
                const rows = [];
                for (const module of catalog) {
                    const acquired = [];
                    let moduleMarked = 0;
                    let moduleTotal = 0;
                    for (const lesson of module.lessons || []) {
                        const state = store.get('skills:' + lesson.url.replace(/\.html?$/, ''), []);
                        (lesson.skills || []).forEach((skill, index) => {
                            total += 1;
                            moduleTotal += 1;
                            if (state[index]) { marked += 1; moduleMarked += 1; acquired.push(skill); }
                        });
                    }
                    if (moduleMarked > 0) rows.push({ title: module.title, marked: moduleMarked, total: moduleTotal, skills: acquired });
                }
                // Пока ничего не отмечено, на странице остаётся подсказка для нового читателя.
                if (!marked) return;
                box.textContent = '';
                box.appendChild(element('p', 'rc-skills-total', 'Отмечено умений: ' + marked + ' из ' + total));
                const list = element('div', 'rc-skills-list');
                for (const row of rows) {
                    const item = element('section', 'rc-skill-module');
                    const head = element('div', 'rc-skill-head');
                    head.appendChild(element('span', 'rc-skill-title', row.title));
                    head.appendChild(element('span', 'rc-skill-count', row.marked + ' из ' + row.total));
                    item.appendChild(head);
                    const chips = element('ul', 'rc-skill-items');
                    // Точка с запятой в конце пункта уместна в списке урока, а не в плашке.
                    for (const skill of row.skills) chips.appendChild(element('li', null, skill.replace(/;\s*$/, '')));
                    item.appendChild(chips);
                    list.appendChild(item);
                }
                box.appendChild(list);
            });
    }

    // ---------- «Был ли урок полезен» ----------
    // Ответ уходит событием в счётчик (цель lesson_feedback с параметрами lesson и useful)
    // и запоминается в браузере, чтобы не спрашивать заново.
    function initUseful() {
        if (lessonId === null || !main || onPrintPage) return;
        const feedbackKey = 'feedback:' + key;
        const box = element('div', 'rc-useful');
        const yes = element('button', 'rc-button rc-useful-yes', 'Да');
        const no = element('button', 'rc-button rc-useful-no', 'Нет');
        yes.type = 'button';
        no.type = 'button';
        const note = element('span', 'rc-useful-note');
        const paint = () => {
            const state = store.get(feedbackKey, null);
            yes.classList.toggle('rc-is-chosen', state === 'yes');
            no.classList.toggle('rc-is-chosen', state === 'no');
            note.textContent = '';
            if (state === 'yes') note.textContent = 'Спасибо!';
            if (state === 'no') {
                const mail = element('a', null, 'Спасибо. Если чего-то не хватило — напишите нам');
                mail.href = 'mailto:request@rust-course.ru?subject=' + encodeURIComponent('Курс Rust: урок ' + lessonId)
                    + '&body=' + encodeURIComponent('Страница: ' + location.href + '\n\n');
                note.appendChild(mail);
            }
        };
        const answer = value => {
            if (store.get(feedbackKey, null) !== value) goal('lesson_feedback', { useful: value, lesson: lessonId });
            store.set(feedbackKey, value);
            paint();
        };
        yes.addEventListener('click', () => answer('yes'));
        no.addEventListener('click', () => answer('no'));
        box.appendChild(element('span', 'rc-useful-question', 'Был ли урок полезен?'));
        box.appendChild(yes);
        box.appendChild(no);
        box.appendChild(note);
        main.appendChild(box);
        paint();
    }

    // ---------- Цели счётчика на обычных действиях ----------

    function initGoals() {
        document.addEventListener('click', event => {
            const zip = event.target.closest ? event.target.closest('a[href$=".zip"]') : null;
            if (zip) { goal('kit_download', { module: key.split('/')[0] }); return; }
            if (event.target.closest && event.target.closest('details.rc-solution > summary')) {
                goal('solution_open', where);
                return;
            }
            const button = event.target.closest ? event.target.closest('pre.playground .buttons button') : null;
            const pre = button ? button.closest('pre') : null;
            if (pre && !pre.querySelector('code.check')) goal('run_code', where);
        });
    }

    function start() {
        initQuiz();
        initPractice();
        initProgress();
        initFeedback();
        initGoals();
        initSearch();
        initSkills();
        initUseful();
    }

    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', start);
    } else {
        start();
    }
})();
