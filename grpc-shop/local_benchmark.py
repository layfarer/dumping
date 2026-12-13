"""Compare JSON and gRPC across gateway -> order -> inventory.

Run: uv run --project gateway benchmark.py
"""

import argparse
import asyncio
import json
import sys
import time
from array import array
from pathlib import Path

import httpx

sys.path.insert(0, str(Path(__file__).parent / "gateway"))
import shop_pb2  # noqa: E402


async def run(client, transport, total, concurrency, items):
    latencies = array("d")
    errors = 0
    remaining = iter(range(total))  # shared by all workers

    async def worker():
        nonlocal errors
        for _ in remaining:
            start = time.perf_counter()
            try:
                response = await client.get(
                    "/catalog",
                    params={"items": items},
                    headers={"x-transport": transport},
                )
                response.raise_for_status()
            except httpx.HTTPError:
                errors += 1
                continue
            latencies.append((time.perf_counter() - start) * 1000)

    started = time.perf_counter()
    async with asyncio.TaskGroup() as group:
        for _ in range(min(concurrency, total)):
            group.create_task(worker())
    return time.perf_counter() - started, sorted(latencies), errors


def percentile(samples, p):
    return samples[int(p * (len(samples) - 1))] if samples else float("nan")


async def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--sizes", type=int, nargs="+", default=[1, 100, 10_000, 1_000_000]
    )
    parser.add_argument("--concurrency", type=int, default=32)
    parser.add_argument("--items", type=int, default=10, help="products per response")
    args = parser.parse_args()

    limits = httpx.Limits(max_connections=args.concurrency)
    async with httpx.AsyncClient(
        base_url="http://127.0.0.1:8000", timeout=10, limits=limits, trust_env=False
    ) as client:
        # Payload size of one response in each encoding
        response = await client.get("/catalog", params={"items": args.items})
        response.raise_for_status()
        products = response.json()
        message = shop_pb2.ListProductsResponse(
            products=[shop_pb2.Product(**p) for p in products]
        )
        text = json.dumps({"products": products}, separators=(",", ":"))
        print(
            f"payload: protobuf={message.ByteSize()} B, json={len(text.encode())} B\n"
        )

        # Warm up connections in both modes before measuring
        for transport in ("json", "grpc"):
            await run(client, transport, 200, args.concurrency, args.items)

        print(
            f"{'requests':>9} {'mode':>5} {'total s':>9} {'req/s':>8} "
            f"{'p50 ms':>8} {'p99 ms':>8} {'errors':>6}"
        )
        for size in args.sizes:
            for transport in ("json", "grpc"):
                elapsed, latencies, errors = await run(
                    client, transport, size, args.concurrency, args.items
                )
                print(
                    f"{size:>9} {transport:>5} {elapsed:>9.3f} "
                    f"{len(latencies) / elapsed:>8.0f} "
                    f"{percentile(latencies, 0.50):>8.2f} "
                    f"{percentile(latencies, 0.99):>8.2f} {errors:>6}",
                    flush=True,
                )


if __name__ == "__main__":
    asyncio.run(main())
