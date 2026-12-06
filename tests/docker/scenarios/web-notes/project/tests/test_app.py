import json
import unittest

from notesapp.app import app


def get(path, query=""):
    seen = {}

    def start(status, headers):
        seen["status"], seen["headers"] = status, dict(headers)

    body = b"".join(app({"PATH_INFO": path, "QUERY_STRING": query, "REQUEST_METHOD": "GET"}, start))
    return seen["status"], seen["headers"], body


class AppTest(unittest.TestCase):
    def test_page_lists_notes_newest_first(self):
        status, _, body = get("/")
        self.assertEqual(status, "200 OK")
        text = body.decode()
        self.assertLess(text.index("Book list"), text.index("Groceries"))

    def test_api_returns_json(self):
        status, headers, body = get("/api/notes")
        self.assertEqual(headers["Content-Type"], "application/json")
        self.assertEqual(len(json.loads(body)), 3)

    def test_unknown_path_is_404(self):
        self.assertEqual(get("/nope")[0], "404 Not Found")


if __name__ == "__main__":
    unittest.main()
