#!/usr/bin/env python3
"""Проверяет практику курса и говорит сайту, что можно показывать читателю.

Запуск из папки курса (нужны Python 3.8+ и установленный Rust):

    python tools/practice-check.py

Результат — файл site/practice-check.txt, его читает tools/build-site.ps1.
Запускайте после каждого изменения файлов в папках practice.

Для каждого урока и экзамена выполняются две проверки.

1. Браузерная. Файл задач и файл тестов собираются в одну программу и компилируются
   обычным rustc, без сторонних крейтов, — именно такую программу сайт отправляет
   на Rust Playground кнопкой «Проверить». Урок помечается `check`, если решение
   проходит все тесты, а заготовка либо компилируется, либо не компилируется по той
   же причине, что и в крейте практики: тогда читатель видит те же ошибки, что и у себя.

2. Крейт практики. Для уроков, не прошедших браузерную проверку, собирается копия
   крейта только с этим уроком: решение с функцией `solutions` должно проходить все
   тесты. Решение показывается на сайте только при успехе.

Отдельно для модуля: собирается ли крейт практики с одними заготовками. Если нет,
архив задач модулю не выдаётся.

Строки файла: урок, браузерная проверка, решение, заготовка, контрольные суммы трёх
файлов (текста без перевода строк CRLF), заметка; для модуля — строка «module»:
папка, сборка заготовок, контрольная сумма архива, заметка.

Прошлые результаты лежат во временной папке: повторный запуск после правки нескольких
уроков проверяет только их.
"""
import glob
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor

MANIFEST = "site/practice-check.txt"
PROBE = os.path.join(tempfile.gettempdir(), "rc-practice-probe")
TAIL_PATH = re.compile(r'^\s*#\[path\s*=\s*"[^"]*\.rs"\]\s*;?\s*$')
TAIL_CFG = re.compile(r"^\s*#\[cfg\(.*\)\]\s*$")
TAIL_MOD = re.compile(r"^\s*(pub(\([a-z]+\))? )?mod \w+;\s*$")
MODULE = re.compile(r"(?m)^\s*(pub(\([a-z]+\))? )?mod (exam|lesson_\d\d);\s*$")
SKIP = {("m14-macros", "lesson_06"): "lesson_06_error_messages"}
# Решения не попадают в архив задач: папка src/solutions или файл solutions.rs в папке src
# (так лежат решения крейта процедурных макросов Модуля 14). Папка target — сборка,
# wip — сообщения компилятора, которые оставляет trybuild после запуска тестов урока
# (в git они не попадают, поэтому на машине, где собирается сайт, их нет).
EXCLUDED = re.compile(r"(^|[\\/])(target|\.git|wip)([\\/]|$)|(^|[\\/])src[\\/]solutions([\\/]|\.rs$)")
# Модуль, где заготовки разных уроков мешают друг другу: весь крейт с заготовками не собирается,
# пока не решены некоторые уроки (задача которых — дописать то, чего не хватает). Архив такого
# модуля состоит из папок по уроку.
SPLIT_MODULES = {"m00-start", "m14-macros", "m09-advanced-traits", "m10-testing-quality", "m11-concurrency",
                 "m13-unsafe-c"}
# Урок, чья заготовка или решение лежат не в стандартных файлах, а в другом файле практики
# (крейт процедурных макросов): путь от practice/, признак элементов «/// Задача N …» этого урока.
# Пустой путь — своего файла нет.
EXTRA = {}
for _lesson, _number in (("lesson_03", "14.3"), ("lesson_04", "14.4"), ("lesson_05", "14.5"), ("lesson_06", "14.6")):
    EXTRA["m14-macros/" + _lesson] = ("derive/src/tasks.rs", "урока " + _number,
                                      "derive/src/solutions.rs", "урока " + _number)
EXTRA["m14-macros/exam"] = ("derive/src/tasks.rs", "экзамена", "derive/src/solutions.rs", "экзамена")


def read(path):
    with open(path, encoding="utf-8", newline="") as f:
        return f.read().replace("\r\n", "\n")


def text_hash(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()[:16]


def digest(path):
    if not os.path.isfile(path):
        return "-"
    return text_hash(read(path))


def kit_files(mod_dir):
    """Файлы архива задач: папка practice без решений и служебных папок."""
    base = os.path.join(mod_dir, "practice")
    files = []
    for folder, dirs, names in os.walk(base):
        dirs[:] = [d for d in dirs if d not in ("target", ".git")]
        files += [os.path.join(folder, name) for name in names
                  if not EXCLUDED.search(os.path.relpath(os.path.join(folder, name), base))]
    return sorted(files)


def kit_digest(mod_dir):
    # Порядок не зависит от локали: сортируются контрольные суммы, а не пути.
    parts = sorted(text_hash(os.path.relpath(path, mod_dir).replace(os.sep, "/") + "\0" + read(path))
                   for path in kit_files(mod_dir))
    return text_hash("\n".join(parts))


def strip_tail(text):
    """Убирает хвост — подключения тестов `#[cfg(..)] #[path = ".._tests.rs"] mod tests;`,
    одно или несколько подряд (тесты урока и тесты со звёздочкой)."""
    lines = text.rstrip("\n").split("\n")
    while lines:
        i = len(lines) - 1
        while i >= 0 and not lines[i].strip():
            i -= 1
        if i < 0 or not TAIL_MOD.match(lines[i]):
            break
        i -= 1
        if i < 0 or not TAIL_PATH.match(lines[i]):
            break
        i -= 1
        while i >= 0 and TAIL_CFG.match(lines[i]):
            i -= 1
        lines = lines[: i + 1]
    return "\n".join(lines).rstrip("\n") + "\n"


def strip_header(text):
    """Убирает шапку файла — строки `//!` в начале: в них сказано, как запускать
    тесты из папки курса. Той же обработке сайт подвергает код перед показом."""
    lines = text.split("\n")
    i = 0
    while i < len(lines) and lines[i].startswith("//!"):
        i += 1
    return "\n".join(lines[i:]).lstrip("\n")


def assemble(code, tests, name):
    """Одна программа для Rust Playground: заготовка и её тесты в одном файле.

    Модуль урока становится корнем крейта, поэтому пути `crate::lesson_NN::`
    превращаются в `crate::`."""
    code = strip_tail(strip_header(code)).replace("crate::" + name + "::", "crate::")
    return code + "\n#[cfg(test)]\nmod tests {\n" + tests.rstrip("\n") + "\n}\n"


def errors_of(text):
    """Первые строки ошибок — без сводки `aborting due to …` и без пути модуля урока:
    в браузерной сборке модуль урока становится корнем крейта, и `lesson_03::Counter`
    там называется просто `Counter`."""
    errors = set()
    for line in text.split("\n"):
        if line.startswith("error: aborting due to"):
            continue
        if line.startswith("error[") or (line.startswith("error:") and "could not compile" not in line):
            errors.add(re.sub(r"\b(lesson_\d\d|exam)::", "", line))
    return sorted(errors)


# Крейты, которые есть на Rust Playground: для браузерной проверки они берутся
# откомпилированными в папке сборки модуля — как их собирает `cargo test`.
PLAYGROUND_CRATES = ("libc",)


def extern_flags(mod_dir, code):
    """Аргументы rustc `--extern` для крейтов из PLAYGROUND_CRATES, если код их использует."""
    flags = []
    for crate in PLAYGROUND_CRATES:
        if not re.search(r"(^|\W)" + crate + r"\s*::", code):
            continue
        # Cargo 1.100 раскладывает единицы сборки по папкам debug/build/<пакет>/<сумма>/out,
        # поэтому библиотека ищется рекурсивно по всей папке отладочной сборки.
        debug = os.path.join(PROBE, "target", os.path.basename(mod_dir), "debug")
        libs = glob.glob(os.path.join(debug, "**", "lib" + crate + "-*.rlib"), recursive=True)
        if not libs:
            run(["cargo", "build", "--quiet"], copy_practice(mod_dir, ""), cargo_env(mod_dir), 1800)
            libs = glob.glob(os.path.join(debug, "**", "lib" + crate + "-*.rlib"), recursive=True)
        if libs:
            newest = max(libs, key=os.path.getmtime)
            flags += ["--extern", crate + "=" + newest, "-L", "dependency=" + os.path.dirname(newest)]
    return flags


def run(cmd, cwd, env, timeout):
    try:
        r = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True,
                           encoding="utf-8", errors="replace", timeout=timeout)
    except subprocess.TimeoutExpired:
        return 999, "error: timeout"
    return r.returncode, r.stdout + r.stderr


def copy_practice(mod_dir, name):
    """Копия крейта практики без папки сборки; возвращает её путь.

    Время изменения всех файлов ставится текущим. copytree переносит прежние метки
    времени, и Cargo в общей папке сборки считал копию свежей, не пересобирал её
    и сообщал успех, даже когда заготовки уже не компилировались (так были выпущены
    нерабочие архивы модулей 10 и 11)."""
    dst = os.path.join(PROBE, "crate", os.path.basename(mod_dir) + ("_" + name if name else ""))
    if os.path.isdir(dst):
        shutil.rmtree(dst)
    shutil.copytree(os.path.join(mod_dir, "practice"), dst, ignore=shutil.ignore_patterns("target", ".git"))
    now = time.time()
    for folder, dirs, files in os.walk(dst):
        for file in files:
            os.utime(os.path.join(folder, file), (now, now))
    return dst


def cargo_env(mod_dir):
    return dict(os.environ, CARGO_TARGET_DIR=os.path.join(PROBE, "target", os.path.basename(mod_dir)))


def split_copy(mod_dir, name):
    """Копия крейта практики, где оставлен один урок: так раскладывается архив модуля
    из SPLIT_MODULES. Остаётся общее для всех уроков (манифест, крейт процедурных
    макросов, папки benches, examples и src/bin — их цели объявлены в манифесте) и файлы,
    чьё имя начинается с имени урока."""
    dst = copy_practice(mod_dir, "split_" + name)
    for folder, dirs, names in os.walk(dst):
        dirs[:] = [d for d in dirs if d not in ("target", ".git")]
        for file in names:
            path = os.path.join(folder, file)
            parts = os.path.relpath(path, dst).replace(os.sep, "/").split("/")
            stem = parts[-1].split(".")[0]
            shared = (parts[0] in ("Cargo.toml", "Cargo.lock", "derive", "benches", "examples")
                      or parts[:2] == ["src", "bin"])
            own = (parts[0] == "src" and parts[-1] == "lib.rs" or stem.startswith(name)
                   or parts[0] == "tests" and len(parts) > 2)
            if EXCLUDED.search("/".join(parts)) or not (shared or own):
                os.remove(path)
    for folder, dirs, _ in os.walk(dst, topdown=False):
        for d in dirs:
            full = os.path.join(folder, d)
            if not os.listdir(full):
                os.rmdir(full)
    lib = os.path.join(dst, "src", "lib.rs")
    text = keep_modules(read(lib), {name})
    with open(lib, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    return dst


def browser_check(mod_dir, name, work):
    stub = os.path.join(mod_dir, "practice", "src", name + ".rs")
    tests = os.path.join(mod_dir, "practice", "src", name + "_tests.rs")
    sol = os.path.join(mod_dir, "practice", "src", "solutions", name + ".rs")
    if not (os.path.isfile(stub) and os.path.isfile(tests) and os.path.isfile(sol)):
        return None
    result = {}
    for label, code in (("stub", read(stub)), ("sol", read(sol))):
        if "crate::solutions" in code or "crate::solutions" in read(tests):
            result[label] = ("skip", [])
            continue
        src = os.path.join(work, f"{os.path.basename(mod_dir)}_{name}_{label}.rs")
        assembled = assemble(code, read(tests), name)
        with open(src, "w", encoding="utf-8", newline="\n") as f:
            f.write(assembled)
        rc, out = run(["rustc", "--test", "--edition", "2024", "--crate-name", "rc_check",
                       src, "-o", src + ".exe"] + extern_flags(mod_dir, assembled), work, os.environ.copy(), 240)
        if rc != 0 or label == "stub":
            # Заготовке достаточно компилироваться: её тесты падают на `todo!()`.
            result[label] = ("ok" if rc == 0 else "error", errors_of(out))
            continue
        rc, out = run([src + ".exe"], work, os.environ.copy(), 120)
        m = re.search(r"test result: (\w+)\. (\d+) passed; (\d+) failed", out)
        result[label] = ("pass" if rc == 0 and m and m.group(3) == "0" else "fail",
                         [m.group(0)] if m else out[-300:])
    return result


def keep_modules(text, keep):
    """Оставляет в файле объявления `mod …;` только перечисленных модулей.
    Атрибуты `#[...]` над удалённым объявлением удаляются вместе с ним: иначе они
    прилипают к следующему объявлению (так подключается заготовка урока 0.4)."""
    out, pending = [], []
    for line in text.split("\n"):
        if re.match(r"^#\[[^\]]*\]\s*$", line.strip()):
            pending.append(line)
            continue
        m = MODULE.match(line)
        if m:
            if m.group(3) in keep:
                out += pending
                out.append(line)
            pending = []
            continue
        out += pending
        pending = []
        out.append(line)
    return "\n".join(out)


def probe(mod_dir, name, work, with_solution):
    """Копия крейта практики, где собраны модули одного урока (и модули, к которым
    написаны интеграционные тесты в папке tests)."""
    dst = copy_practice(mod_dir, name + ("_sol" if with_solution else "_stub"))
    keep_names = {name}
    tests_dir = os.path.join(dst, "tests")
    if os.path.isdir(tests_dir):
        keep_names.update(f[:-3] for f in os.listdir(tests_dir) if f.endswith(".rs"))
    absent = []
    for rel in (("src", "lib.rs"), ("src", "solutions", "mod.rs")) if with_solution else (("src", "lib.rs"),):
        path = os.path.join(dst, *rel)
        if not os.path.isfile(path):
            absent.append("/".join(rel))
            continue
        text = keep_modules(read(path), keep_names)
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
    if absent:
        return "missing " + ",".join(absent), []
    cmd = ["cargo", "test", "--quiet"]
    cmd += ["--features", "solutions", name] if with_solution else ["--no-run"]
    # Тест, который читатель настраивает сам (задача со звёздочкой урока 14.6:
    # файлы .stderr для trybuild создаёт тот, кто решает), в проверку не входит.
    skipped = SKIP.get((os.path.basename(mod_dir), name))
    if with_solution and skipped:
        cmd += ["--", "--skip", skipped]
    rc, out = run(cmd, dst, cargo_env(mod_dir), 1800)
    if with_solution:
        results = re.findall(r"test result: (\w+)\. (\d+) passed; (\d+) failed", out)
        good = (rc == 0 and results and all(r[2] == "0" for r in results)
                and any(int(r[1]) > 0 for r in results))
        return ("pass" if good else "fail"), results or errors_of(out)[:3]
    return ("ok" if rc == 0 else "error"), errors_of(out)


def check_item(mod_dir, name, work):
    src = os.path.join(mod_dir, "practice", "src")
    stub, tests, sol = (os.path.join(src, name + ".rs"), os.path.join(src, name + "_tests.rs"),
                        os.path.join(src, "solutions", name + ".rs"))
    if not (os.path.isfile(stub) and os.path.isfile(tests) and os.path.isfile(sol)):
        return ("no", "none", "none", "нет файлов задач")
    b = browser_check(mod_dir, name, work)
    sol_state = "none"
    stub_state = "none"
    note = ""
    if b and b["sol"][0] == "pass":
        sol_state = "pass"
        if b["stub"][0] == "ok":
            browser = "check"
        elif b["stub"][0] == "error":
            stub_state, real_errors = probe(mod_dir, name, work, False)
            if stub_state == "error" and real_errors == b["stub"][1]:
                browser = "check"
                note = "заготовка не компилируется до решения"
            else:
                browser = "no"
                note = "в браузере другие ошибки, чем в крейте"
        else:
            browser = "no"
    else:
        browser = "no"
        sol_state, info = probe(mod_dir, name, work, True)
        if sol_state != "pass":
            note = (info if isinstance(info, str) else "; ".join(str(x) for x in info))[:120]
    if stub_state == "none" and sol_state == "pass":
        stub_state, _ = probe(mod_dir, name, work, False)
    return (browser, sol_state, stub_state, note)


def check_crate(mod_dir, items=()):
    """Крейт модуля с одними заготовками должен собираться: иначе архив задач бесполезен.
    Для модуля из SPLIT_MODULES проверяется каждая папка урока по отдельности."""
    if not os.path.isfile(os.path.join(mod_dir, "practice", "Cargo.toml")):
        return "error", "нет Cargo.toml"
    if os.path.basename(mod_dir) in SPLIT_MODULES:
        broken = []
        for name in items:
            rc, _ = run(["cargo", "test", "--quiet", "--no-run"], split_copy(mod_dir, name), cargo_env(mod_dir), 1800)
            if rc != 0:
                broken.append("экзамен" if name == "exam"
                              else f"{int(os.path.basename(mod_dir)[1:3])}.{int(name[8:10])}")
        return "split", ("не собираются до решения: " + ", ".join(broken) if broken else "")
    rc, out = run(["cargo", "test", "--quiet", "--no-run"], copy_practice(mod_dir, ""), cargo_env(mod_dir), 1800)
    return ("ok", "") if rc == 0 else ("error", "; ".join(errors_of(out)[:2])[:120])


CACHE = os.path.join(PROBE, "cache.json")
# Сумма самого инструмента входит в подпись: после правки его логики старые результаты
# не используются, даже если файлы практики не менялись.
TOOL = text_hash(read(os.path.abspath(__file__)))


def load_cache():
    """Прошлые результаты: повторный запуск после правки пары уроков быстрый."""
    try:
        with open(CACHE, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return {}


def check_module(mod_dir, cache):
    """Возвращает строки модуля и новые записи кэша."""
    work = os.path.join(PROBE, "single")
    os.makedirs(work, exist_ok=True)
    fresh = {}
    rows = []
    kit = kit_digest(mod_dir)
    items = ["lesson_" + f[:2] for f in sorted(os.listdir(mod_dir)) if re.match(r"\d\d-.*\.md$", f)]
    if os.path.isfile(os.path.join(mod_dir, "exam.md")):
        items.append("exam")
    for name in items:
        src = os.path.join(mod_dir, "practice", "src")
        key = os.path.basename(mod_dir) + "/" + name
        # Другие файлы урока (крейт процедурных макросов) тоже входят в подпись кэша.
        sig = [TOOL, digest(os.path.join(src, name + ".rs")), digest(os.path.join(src, name + "_tests.rs")),
               digest(os.path.join(src, "solutions", name + ".rs")), kit]
        sig += [digest(os.path.join(mod_dir, "practice", rel)) for rel in EXTRA.get(key, ("", "", "", ""))[::2] if rel]
        known = cache.get(key)
        if known and known[0] == sig:
            row = known[1]
        else:
            row = list(check_item(mod_dir, name, work))
            fresh[key] = [sig, row]
        rows.append([key] + row)
    name = "module:" + os.path.basename(mod_dir)
    known = cache.get(name)
    if known and known[0] == [TOOL, kit]:
        crate, note = known[1]
    else:
        crate, note = check_crate(mod_dir, items)
        fresh[name] = [[TOOL, kit], [crate, note]]
    rows.append(["module", os.path.basename(mod_dir), crate, kit, note])
    return rows, fresh


def main():
    if not os.path.isdir("tools") or not os.path.isdir("site"):
        sys.exit("Запускайте из папки курса.")
    sys.stdout.reconfigure(encoding="utf-8")
    modules = sorted(d for d in os.listdir(".") if re.match(r"m\d\d-", d) and os.path.isdir(os.path.join(d, "practice")))
    cache = load_cache()
    with ThreadPoolExecutor(max_workers=3) as pool:
        results = list(pool.map(lambda m: check_module(m, cache), modules))
    tables = [rows for rows, fresh in results]
    for _, fresh in results:
        cache.update(fresh)
    os.makedirs(PROBE, exist_ok=True)
    with open(CACHE, "w", encoding="utf-8") as f:
        json.dump(cache, f)
    out = []
    bad = []
    no_kit = []
    print_split = []
    browser = 0
    solved = 0
    for mod_dir, rows in zip(modules, tables):
        for row in rows:
            if row[0] == "module":
                _, name, crate, kit_hash, note = row
                out.append("\t".join(["module", name, crate, kit_hash, note]))
                if crate == "split":
                    print_split.append(f"{name}: {note}")
                elif crate != "ok":
                    no_kit.append(f"{name}: {note}")
                continue
            key, state, second, third, note = row
            src = os.path.join(mod_dir, "practice", "src")
            name = key.split("/")[1]
            fields = [key, state, second, third,
                      digest(os.path.join(src, name + ".rs")), digest(os.path.join(src, name + "_tests.rs")),
                      digest(os.path.join(src, "solutions", name + ".rs")), note]
            # Другие файлы урока: путь, признак элементов и суммы — по ним сайт показывает код.
            stub_rel, stub_marker, sol_rel, sol_marker = EXTRA.get(key, ("", "", "", ""))
            for rel, marker in ((stub_rel, stub_marker), (sol_rel, sol_marker)):
                fields += [rel, marker, digest(os.path.join(mod_dir, "practice", rel)) if rel else "-"]
            out.append("\t".join(fields))
            browser += state == "check"
            solved += second == "pass"
            if second != "pass":
                bad.append(f"{key}: решение={second} {note}")
    with open(MANIFEST, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out) + "\n")
    print(f"Материалов: {len(out) - len(modules)}")
    print(f"Проверка в браузере: {browser}")
    print(f"Решения проверены: {solved}")
    print(f"Крейт с заготовками собирается: {len(modules) - len(no_kit)} из {len(modules)}")
    print(f"Решения не проверены: {len(bad)}")
    for line in bad:
        print("  ", line)
    print("Архив не выдаётся:")
    for line in no_kit:
        print("  ", line)
    if print_split:
        print("Архив по папкам уроков:")
        for line in print_split:
            print("  ", line)
    print("Файл:", MANIFEST)


main()
