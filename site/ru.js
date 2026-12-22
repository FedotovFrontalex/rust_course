// Русские подписи вместо английских в служебных элементах сайта:
// кнопки у кода, поиск, темы, навигация. Сам mdBook их не переводит.
(function () {
    'use strict';

    const labels = {
        'Previous chapter': 'Предыдущая страница',
        'Next chapter': 'Следующая страница',
        'Page navigation': 'Навигация по страницам',
        'Toggle Table of Contents': 'Показать или скрыть оглавление',
        'Toggle Searchbar': 'Поиск',
        'Search (`/`)': 'Поиск (`/`)',
        'Print this book': 'Печать курса',
        'Change theme': 'Сменить тему',
        'Themes': 'Темы',
        'Table of contents': 'Оглавление',
        'Search this book ...': 'Поиск по курсу…',
        'Run this code': 'Запустить код',
        'Copy to clipboard': 'Копировать код',
        'Undo changes': 'Вернуть исходный код',
        'Show hidden lines': 'Показать скрытые строки',
        'Hide lines': 'Скрыть строки',
        'Running...': 'Выполняется…',
        'No output': 'Нет вывода'
    };

    // Названия тем: заменяются только внутри меню тем.
    const themes = {
        'Auto': 'Авто',
        'Light': 'Светлая',
        'Coal': 'Уголь',
        'Navy': 'Синяя'
    };

    function results(count) {
        const n10 = count % 10;
        const n100 = count % 100;
        let word = 'результатов';
        if (n10 === 1 && n100 !== 11) {
            word = 'результат';
        } else if (n10 >= 2 && n10 <= 4 && n100 !== 12 && n100 !== 13 && n100 !== 14) {
            word = 'результата';
        }
        return 'Найдено: ' + count + ' ' + word;
    }

    function translateNode(node) {
        if (node.nodeType === Node.TEXT_NODE) {
            const parent = node.parentElement;
            if (!parent) return;
            const text = node.nodeValue;
            let replaced = null;

            if (parent.closest('#mdbook-searchresults-header')) {
                const found = text.match(/^(\d+) search results for '(.*)':$/);
                const none = text.match(/^No search results for '(.*)'\.$/);
                if (found) {
                    replaced = results(Number(found[1])) + ' по запросу «' + found[2] + '»:';
                } else if (none) {
                    replaced = 'Ничего не найдено по запросу «' + none[1] + '».';
                }
            }
            if (replaced === null && text.startsWith('Playground Communication: ')) {
                replaced = 'Нет связи с Rust Playground: ' + text.slice('Playground Communication: '.length);
            }

            const key = text.trim();
            if (replaced === null && Object.prototype.hasOwnProperty.call(labels, key)) {
                replaced = text.replace(key, labels[key]);
            }
            if (replaced === null && parent.closest('#mdbook-theme-list') &&
                Object.prototype.hasOwnProperty.call(themes, key)) {
                replaced = text.replace(key, themes[key]);
            }
            if (replaced !== null) node.nodeValue = replaced;
            return;
        }

        if (node.nodeType !== Node.ELEMENT_NODE) return;
        for (const attr of ['title', 'aria-label', 'placeholder']) {
            const value = node.getAttribute(attr);
            if (value !== null && Object.prototype.hasOwnProperty.call(labels, value)) {
                node.setAttribute(attr, labels[value]);
            }
        }
    }

    function walk(root) {
        if (root.nodeType === Node.ELEMENT_NODE || root.nodeType === Node.DOCUMENT_NODE) {
            const iterator = document.createNodeIterator(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
            for (let node = iterator.nextNode(); node !== null; node = iterator.nextNode()) {
                if (node !== root) translateNode(node);
            }
        }
        translateNode(root);
    }

    function start() {
        walk(document.body);
        // Кнопки у блоков кода и сообщения поиска появляются позже — ловим их при добавлении.
        const observer = new MutationObserver(records => {
            for (const record of records) {
                for (const node of record.addedNodes) {
                    if (node.nodeType === Node.ELEMENT_NODE || node.nodeType === Node.TEXT_NODE) walk(node);
                }
            }
        });
        observer.observe(document.documentElement, { childList: true, subtree: true });
    }

    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', start);
    } else {
        start();
    }
})();
