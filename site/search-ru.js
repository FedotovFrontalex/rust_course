// Поиск по-русски.
//
// mdBook собирает индекс поиска английскими правилами: из него выбрасываются
// все слова не из латинских букв, поэтому для русского текста поиск оказывался
// пустым. Сами тексты страниц в индексе сохраняются. Здесь индекс перестраивается
// в браузере при первой загрузке — с учётом букв любого алфавита.
(function () {
    'use strict';
    if (typeof elasticlunr === 'undefined' || !elasticlunr.Index) return;

    // Слово очищается от знаков препинания и других небукв по краям.
    const edges = /^[\p{P}\p{S}\p{Z}\p{C}]+|[\p{P}\p{S}\p{Z}\p{C}]+$/gu;
    const trim = token => token.replace(edges, '');
    elasticlunr.Pipeline.registerFunction(trim, 'unicodeTrimmer');

    elasticlunr.Index.load = function (config) {
        const docs = config.documentStore && config.documentStore.docs ? config.documentStore.docs : {};
        const index = elasticlunr(function () {
            this.setRef('id');
            this.addField('title');
            this.addField('body');
            this.addField('breadcrumbs');
        });
        index.pipeline.reset();
        index.pipeline.add(trim);
        for (const ref of Object.keys(docs)) {
            index.addDoc(docs[ref]);
        }
        return index;
    };
})();
