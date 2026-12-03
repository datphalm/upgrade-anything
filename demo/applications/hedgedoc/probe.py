"""Compare the same small HTTP surface used by the M31 supplementary audit."""

import base64
import http.client
import json
import socket
import subprocess
import sys
import time
from pathlib import Path


def request(port, method, path):
    connection = http.client.HTTPConnection('127.0.0.1', port, timeout=10)
    try:
        connection.request(method, path)
        response = connection.getresponse()
        return {
            'method': method, 'path': path, 'status': response.status,
            'content_type': response.getheader('Content-Type'),
            'body_base64': base64.b64encode(response.read()).decode('ascii'),
        }
    finally:
        connection.close()


def probe(repository):
    with socket.socket() as listener:
        listener.bind(('127.0.0.1', 0))
        port = listener.getsockname()[1]
    child = subprocess.Popen([
        'node', str(Path(__file__).with_name('server.cjs')), str(repository), str(port),
    ], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        for _ in range(300):
            if child.poll() is not None:
                raise RuntimeError('HedgeDoc exited before becoming ready')
            try:
                health = request(port, 'GET', '/_health')
                if health['status'] == 200 and json.loads(base64.b64decode(health['body_base64'])) == {'ready': True}:
                    break
            except (OSError, http.client.HTTPException):
                pass
            time.sleep(0.1)
        else:
            raise RuntimeError('HedgeDoc did not become ready in 30 seconds')
        return [request(port, method, path) for method, path in [
            ('GET', '/_health'), ('GET', '/default.md'), ('HEAD', '/default.md'),
        ]]
    finally:
        child.terminate()
        try:
            child.wait(timeout=5)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait()


if __name__ == '__main__':
    print(json.dumps({
        'schema': 'upgrade-anything/application-http@1',
        'responses': probe(Path(sys.argv[1]).resolve()),
    }, sort_keys=True))
