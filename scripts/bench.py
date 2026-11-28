#!/usr/bin/env python3
"""Measure recent-level listing on a running RustDash server."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from http.client import HTTPConnection, HTTPSConnection
from math import ceil
from statistics import median
from time import perf_counter
from urllib.parse import urlsplit

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("url", nargs="?", default="http://127.0.0.1:8080")
parser.add_argument("--requests", type=int, default=1200)
parser.add_argument("--clients", type=int, default=8)
args = parser.parse_args()
if not 1 <= args.clients <= args.requests:
    parser.error("set clients between 1 and the number of requests")

url = urlsplit(args.url)
connection = HTTPSConnection if url.scheme == "https" else HTTPConnection
endpoint = url.path.rstrip("/") + "/database/getGJLevels21.php"
body = b"gameVersion=22&type=4&page=0"
headers = {"Content-Type": "application/x-www-form-urlencoded"}


def client(count):
    samples = []
    conn = connection(url.hostname, url.port, timeout=10)
    try:
        for _ in range(count):
            start = perf_counter()
            conn.request("POST", endpoint, body, headers)
            response = conn.getresponse()
            data = response.read()
            if response.status != 200 or b"#" not in data:
                raise RuntimeError(f"unexpected response {response.status}")
            samples.append((perf_counter() - start) * 1000)
    finally:
        conn.close()
    return samples


client(40)
batch, remainder = divmod(args.requests, args.clients)
start = perf_counter()
with ThreadPoolExecutor(max_workers=args.clients) as pool:
    samples = sorted(
        ms for result in pool.map(client, [batch + (i < remainder) for i in range(args.clients)])
        for ms in result
    )
duration = perf_counter() - start
p95 = samples[ceil(0.95 * len(samples)) - 1]
print(f"{len(samples) / duration:.0f} requests/s · p50 {median(samples):.2f} ms · p95 {p95:.2f} ms")
