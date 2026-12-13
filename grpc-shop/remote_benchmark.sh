#!/usr/bin/env bash

set -euo pipefail

IP="100.89.125.30"
while [[ $# -gt 0 ]]; do
    case "$1" in
        --ipv4)
            [[ -n "${2:-}" ]] || {
                echo "Error: --IP requires an IP address"
                exit 1
            }
            IP="$2"
            shift 2
            ;;
        *)
            echo "Unknown argument: $1"
            echo "Usage: $0 [--IP <real-ip>]"
            exit 1
            ;;
    esac
done

URL="http://${IP}:8000/products?limit=3"
REQUESTS=100
TESTS=3

RAW="benchmark_raw.csv"
SUMMARY="benchmark_summary.csv"

# Raw results
echo "transport,test,request,http_code,time_total,time_connect,time_starttransfer" > "$RAW"

# Run benchmarks
for ((test = 1; test <= TESTS; test++)); do
    for transport in grpc json; do

        echo "[$transport] Test $test/$TESTS ($REQUESTS requests)"

        for ((i = 1; i <= REQUESTS; i++)); do
            result=$(curl -sS -o /dev/null \
                -H "x-transport: $transport" \
                -w "$transport,$test,$i,%{http_code},%{time_total},%{time_connect},%{time_starttransfer}\n" \
                "$URL" || true)

            echo "$result" >> "$RAW"

            if ((i % 100 == 0)); then
                echo "  Completed: $i/$REQUESTS"
            fi
        done
    done
done

echo
echo "Benchmark completed."
echo "Raw results: $RAW"

# Calculate statistics
python3 - "$RAW" "$SUMMARY" <<'PY'

import csv
import math
import statistics
import sys
from collections import defaultdict

raw_file, summary_file = sys.argv[1:3]

metrics = {
    "time_total": "Total latency",
    "time_connect": "TCP connect",
    "time_starttransfer": "TTFB",
}

groups = defaultdict(list)

with open(raw_file, newline="") as f:
    for row in csv.DictReader(f):
        groups[row["transport"]].append(row)


def percentile(values, p):
    ordered = sorted(values)
    return ordered[max(0, math.ceil(p * len(ordered)) - 1)]


def calculate(rows, metric):
    values = [
        float(row[metric]) * 1000
        for row in rows
        if row[metric]
    ]

    if not values:
        return {}

    return {
        "Mean": statistics.mean(values),
        "Median": statistics.median(values),
        "P50": percentile(values, 0.50),
        "P90": percentile(values, 0.90),
        "P95": percentile(values, 0.95),
        "P99": percentile(values, 0.99),
        "Min": min(values),
        "Max": max(values),
    }


columns = [
    "metric", "statistic",
    "grpc", "json", "difference", "change_percent",
]

with open(summary_file, "w", newline="") as f:
    writer = csv.DictWriter(f, fieldnames=columns)
    writer.writeheader()

    for metric, description in metrics.items():
        grpc = calculate(groups["grpc"], metric)
        json_data = calculate(groups["json"], metric)

        for stat in grpc:
            g = grpc[stat]
            j = json_data[stat]
            diff = j - g

            writer.writerow({
                "metric": metric,
                "statistic": stat,
                "grpc": round(g, 3),
                "json": round(j, 3),
                "difference": round(diff, 3),
                "change_percent": round(diff / g * 100, 2)
                    if g else "",
            })

print("\n========== BENCHMARK COMPARISON ==========")

for metric, description in metrics.items():
    grpc = calculate(groups["grpc"], metric)
    json_data = calculate(groups["json"], metric)

    print(f"\nMETRIC: {description} (ms)")
    print(
        f"{'Statistic':<12}"
        f"{'gRPC':>12}"
        f"{'JSON':>12}"
        f"{'Difference':>14}"
        f"{'Change':>12}"
    )
    print("-" * 62)

    for stat in grpc:
        g = grpc[stat]
        j = json_data[stat]
        diff = j - g
        change = diff / g * 100 if g else 0

        print(
            f"{stat:<12}"
            f"{g:>12.3f}"
            f"{j:>12.3f}"
            f"{diff:>+14.3f}"
            f"{change:>+11.2f}%"
        )

print(f"\nComparison saved to: {summary_file}")

PY

