import html
import json
from pathlib import Path

from . import store

STATIC = Path(__file__).resolve().parent.parent / "static"


def page(notes, title):
    items = "".join(
        f'<li class="note"><h2>{html.escape(n["title"])}</h2><p>{html.escape(n["text"])}</p></li>' for n in notes
    )
    return (
        "<!doctype html><html><head><meta charset=utf-8>"
        '<meta name=viewport content="width=device-width, initial-scale=1">'
        f"<title>{html.escape(title)}</title><link rel=stylesheet href=/static/style.css></head>"
        f"<body><h1>{html.escape(title)}</h1><ul class=notes>{items}</ul></body></html>"
    )


def app(environ, start_response):
    path = environ.get("PATH_INFO", "/")
    if path == "/":
        body, kind = page(store.load(), store.title()).encode(), "text/html; charset=utf-8"
    elif path == "/api/notes":
        body, kind = json.dumps(store.load()).encode(), "application/json"
    elif path == "/static/style.css":
        body, kind = (STATIC / "style.css").read_bytes(), "text/css"
    else:
        start_response("404 Not Found", [("Content-Type", "text/plain")])
        return [b"not found"]
    start_response("200 OK", [("Content-Type", kind), ("Content-Length", str(len(body)))])
    return [body]
