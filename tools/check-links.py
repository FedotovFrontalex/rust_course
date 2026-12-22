#!/usr/bin/env python3
"""Проверяет внешние ссылки в Markdown-файлах курса.

Запуск из папки курса (нужен Python 3.8+):

    python tools/check-links.py                  все материалы курса
    python tools/check-links.py m02-ownership    одна папка
    python tools/check-links.py m02-ownership/04-slices.md

Ссылка считается исправной, если сервер отвечает кодом 200. Якоря после `#`
не проверяются. Сайт crates.io не отвечает сценариям — его ссылки помечаются
как требующие ручной проверки. Сайт docs.rs отвечает кодом 200 несуществующим
страницам и страницам-заглушкам с перенаправлением — они считаются ошибкой,
в сообщении указан конечный адрес. Код возврата: 0 — всё исправно, 1 — есть проблемы.
"""
import os
import re
import sys
import urllib.error
import urllib.request
from urllib.parse import urlparse
from concurrent.futures import ThreadPoolExecutor
from concurrent.futures import TimeoutError as FutureTimeout

HEADERS = {
    "User-Agent": ("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
                   "(KHTML, like Gecko) Chrome/126.0 Safari/537.36"),
}
MANUAL_HOSTS = ("https://crates.io/", "https://www.crates.io/")
SECONDS_PER_URL = 30

LINK = re.compile(r"\]\((https?://[^)\s]+)|<(https?://[^>\s]+)>|^(https?://\S+)$", re.M)


def markdown_files(paths):
    if not paths:
        paths = ["README.md", "PROGRESS.md", "AUTHORING.md"]
        paths += sorted(name for name in os.listdir(".") if re.fullmatch(r"m\d\d-.+", name))
    for path in paths:
        if os.path.isdir(path):
            for current, _, names in os.walk(path):
                for name in sorted(names):
                    if name.endswith(".md"):
                        yield os.path.join(current, name).replace("\\", "/")
        elif path.endswith(".md"):
            yield path.replace("\\", "/")


def collect(paths):
    found = {}
    for path in markdown_files(paths):
        with open(path, encoding="utf-8") as source:
            for line_number, line in enumerate(source, 1):
                for match in LINK.finditer(line):
                    url = next(group for group in match.groups() if group)
                    if "…" in url:  # образец адреса в руководстве автора
                        continue
                    found.setdefault(url.split("#")[0], (path, line_number))
    return found


def check(url):
    request = urllib.request.Request(url, headers=HEADERS)
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            status, final = str(response.status), response.geturl()
            # docs.rs отдаёт код 200 странице-заглушке: «страницы нет» или «перенаправляем».
            if urlparse(url).netloc == "docs.rs" and status == "200":
                text = re.sub(r"<[^>]+>", " ", response.read(20000).decode("utf-8", "replace"))
                text = re.sub(r"\s+", " ", text)
                if "This page does not exist" in text:
                    return "заглушка: страницы нет", final
                redirect = re.search(r"Redirecting to ([^ ]+)", text)
                if redirect:
                    return "заглушка: перенаправляет на " + redirect.group(1), final
            return status, final
    except urllib.error.HTTPError as error:
        return str(error.code), url
    except Exception as error:  # таймаут, DNS, SSL
        return type(error).__name__, url


def main():
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    found = collect(sys.argv[1:])
    manual = sorted(url for url in found if url.startswith(MANUAL_HOSTS))
    urls = sorted(url for url in found if url not in manual)
    problems = 0
    with ThreadPoolExecutor(8) as pool:
        futures = {url: pool.submit(check, url) for url in urls}
        for url in urls:
            path, line_number = found[url]
            try:
                status, final = futures[url].result(timeout=SECONDS_PER_URL)
            except FutureTimeout:
                status, final = "нет ответа", url
            if status != "200":
                problems += 1
                print("ОШИБКА {} {} ({}:{})".format(status, url, path, line_number))
            elif final.rstrip("/") != url.rstrip("/"):
                print("Переходит {} -> {}".format(url, final))
    for url in manual:
        path, line_number = found[url]
        print("Вручную {} ({}:{})".format(url, path, line_number))
    print("Проверено ссылок: {}. Ошибок: {}. Вручную: {}.".format(len(urls), problems, len(manual)))
    sys.stdout.flush()
    os._exit(1 if problems else 0)  # не ждём поток, который мог зависнуть на ответе


if __name__ == "__main__":
    main()
