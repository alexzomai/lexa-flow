import argparse
from wsgiref.simple_server import make_server

from notesapp.app import app

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=27300)
    args = parser.parse_args()
    print(f"notesapp on http://127.0.0.1:{args.port}/", flush=True)
    make_server("127.0.0.1", args.port, app).serve_forever()
