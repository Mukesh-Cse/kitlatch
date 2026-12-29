"""Check the real release binary over loopback. Python standard library only."""

import argparse
import http.client
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / "target" / "release" / ("kitlatch.exe" if os.name == "nt" else "kitlatch")
HOST = "127.0.0.1"
CASES = {
    "swapped": (200, "hold"),
    "corrected": (200, "matched"),
    "unreadable": (200, "hold"),
    "unstable": (200, "hold"),
    "invalid-duplicate": (422, "duplicate_frame_slot"),
}


def request(port, path, body=None):
    connection = http.client.HTTPConnection(HOST, port, timeout=3)
    try:
        if body is None:
            connection.request("GET", path)
        else:
            connection.request("POST", path, body, {"Content-Type": "application/json"})
        response = connection.getresponse()
        return response.status, response.read()
    finally:
        connection.close()


def wait_until_listening(process, port):
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError("The server exited before the health check")
        try:
            if request(port, "/healthz") == (204, b""):
                return
        except ConnectionRefusedError:
            pass
        time.sleep(0.05)
    raise RuntimeError("The server did not become healthy")


def check_cases(port, record):
    for name, expected in CASES.items():
        data = (ROOT / "fixtures" / f"{name}.json").read_bytes()
        status, content = request(port, "/v1/assessments", data)
        result = json.loads(content)
        actual = (status, result.get("outcome", result.get("code")))
        if actual != expected:
            raise AssertionError(f"{name} returned {actual}, expected {expected}")
        example = ROOT / "docs" / "responses" / f"{name}.json"
        if record:
            example.parent.mkdir(exist_ok=True)
            example.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
        elif result != json.loads(example.read_text(encoding="utf-8")):
            raise AssertionError(f"{example.name} has drifted from the API")
        print(name, *actual)


def time_previews(port):
    """Measure a serial loopback baseline. Never take a remote target."""
    samples = []
    requests = []
    for name in ("corrected", "swapped", "unreadable", "unstable"):
        payload = (ROOT / "fixtures" / f"{name}.json").read_bytes()
        expected = json.loads((ROOT / "docs" / "responses" / f"{name}.json").read_bytes())
        requests.append((payload, expected))

    connection = http.client.HTTPConnection(HOST, port, timeout=3)
    try:
        # Keep a single connection warm. Exclude file I/O and client JSON parsing.
        for i in range(4100):
            body, expected = requests[i % len(requests)]
            start = time.perf_counter_ns()
            connection.request("POST", "/v1/assessments", body, {"Content-Type": "application/json"})
            response = connection.getresponse()
            raw = response.read()
            elapsed = time.perf_counter_ns() - start
            if response.status != 200 or json.loads(raw) != expected or response.will_close:
                raise RuntimeError(f"Unexpected response or connection close at request {i + 1}")
            if i >= 100:
                samples.append(elapsed)
    finally:
        connection.close()
    samples.sort()
    print(f"4000 serial previews | p50 {samples[1999] / 1e6:.3f} ms | p95 {samples[3799] / 1e6:.3f} ms")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--timings", action="store_true", help="time 4000 local HTTP previews")
    mode.add_argument("--record", action="store_true", help="rewrite the example responses")
    args = parser.parse_args()
    if not BINARY.is_file():
        parser.error("Build with cargo build --release --locked first")
    with socket.socket() as probe:
        probe.bind((HOST, 0))
        port = probe.getsockname()[1]
    with subprocess.Popen([BINARY], env={**os.environ, "KITLATCH_PORT": str(port)}) as server:
        try:
            wait_until_listening(server, port)
            check_cases(port, args.record)
            if args.timings:
                time_previews(port)
        finally:
            if server.poll() is None:
                if os.name == "nt":
                    server.terminate()
                else:
                    server.send_signal(signal.SIGINT)
                try:
                    server.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    server.kill()
                    raise
        if os.name != "nt" and server.returncode != 0:
            raise RuntimeError(f"Unclean shutdown ({server.returncode})")


if __name__ == "__main__":
    main()
