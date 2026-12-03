"""Run the unmodified Healthchecks WSGI app against a temporary SQLite database."""

import argparse
import base64
import http.client
import json
import logging
import os
import sys
import tempfile
import threading
from pathlib import Path
from wsgiref.simple_server import WSGIRequestHandler, make_server


class QuietHandler(WSGIRequestHandler):
    def log_message(self, *_args):
        pass


def application(repository, database):
    sys.path.insert(0, str(repository))
    os.environ["DJANGO_SETTINGS_MODULE"] = "hc.settings"
    from django.conf import settings

    settings.DATABASES["default"] = {
        "ENGINE": "django.db.backends.sqlite3",
        "NAME": database,
    }
    settings.DEBUG = False
    import django

    django.setup()
    from django.core.management import call_command
    from django.core.wsgi import get_wsgi_application

    call_command("migrate", verbosity=0, interactive=False)
    return get_wsgi_application()


def probe(server):
    paths = [
        "/api/v1/status/",
        "/api/v1/checks/",
        "/api/v1/channels/",
        "/ping/00000000-0000-0000-0000-000000000001",
        "/api/v1/badges/",
    ]
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    results = []
    try:
        for path in paths:
            connection = http.client.HTTPConnection("127.0.0.1", server.server_port, timeout=10)
            connection.request("GET", path, headers={"Host": "localhost"})
            response = connection.getresponse()
            results.append({
                "path": path,
                "status": response.status,
                "content_type": response.getheader("Content-Type"),
                "body_base64": base64.b64encode(response.read()).decode("ascii"),
            })
            connection.close()
    finally:
        server.shutdown()
        thread.join()
    print(json.dumps({"schema": "upgrade-anything/application-http@1", "responses": results}, sort_keys=True))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("repository", type=Path)
    parser.add_argument("port", type=int)
    parser.add_argument("--probe", action="store_true")
    args = parser.parse_args()
    logging.disable(logging.CRITICAL)
    with tempfile.TemporaryDirectory(prefix="healthchecks-field-") as directory:
        app = application(args.repository.resolve(), str(Path(directory) / "db.sqlite3"))
        with make_server("127.0.0.1", args.port, app, handler_class=QuietHandler) as server:
            if args.probe:
                probe(server)
            else:
                server.serve_forever()


if __name__ == "__main__":
    main()
