# Shared benchmark logic. Sourced by local_benchmark.sh and remote_benchmark.sh.
# The caller sets HOST and LABEL before sourcing.

set -euo pipefail
export LC_ALL=C # EPOCHREALTIME must use '.' as the decimal separator

if ((BASH_VERSINFO[0] < 5)); then
    echo "bash 5+ is required (macOS: brew install bash)" >&2
    exit 1
fi

SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
PROTO_DIR=${PROTO_DIR:-$SCRIPT_DIR/../proto}

# Public gateway ports. The benchmark never calls order or inventory directly.
HTTP_PORT=${HTTP_PORT:-8000}
GRPC_PORT=${GRPC_PORT:-50050}

# Workload: 2 endpoints x 3 limits, picked by request index (deterministic)
ENDPOINTS=(catalog products)
LIMITS=(1 3 10)

TRANSPORT=both
SIZES="100 1000 3000"
TESTS=3
CONCURRENCY=1
TIMEOUT=10

usage() {
    cat <<USAGE
Usage: $0 [-t json|grpc|mix|both | --mix] [-n "100 1000 3000"] [-r tests] [-c concurrency]
  --mix  compare json with mix (HTTP from the client, gRPC between services)
USAGE
}

# getopts has no long options, so translate --mix first
args=()
for arg in "$@"; do
    if [[ $arg == --mix ]]; then args+=(-t json+mix); else args+=("$arg"); fi
done
set -- ${args[@]+"${args[@]}"}

while getopts "t:n:r:c:h" opt; do
    case $opt in
    t) TRANSPORT=$OPTARG ;;
    n) SIZES=$OPTARG ;;
    r) TESTS=$OPTARG ;;
    c) CONCURRENCY=$OPTARG ;;
    h) usage; exit 0 ;;
    *) usage >&2; exit 1 ;;
    esac
done

case $TRANSPORT in
json) TRANSPORTS=(json) ;;
grpc) TRANSPORTS=(grpc) ;;
mix) TRANSPORTS=(mix) ;;
json+mix) TRANSPORTS=(json mix); LABEL=${LABEL}_mix ;;
both) TRANSPORTS=(json grpc) ;;
*) usage >&2; exit 1 ;;
esac

TOOLS=(curl jq uv)
[[ " ${TRANSPORTS[*]} " == *" grpc "* ]] && TOOLS+=(grpcurl)
for tool in "${TOOLS[@]}"; do
    command -v "$tool" >/dev/null || { echo "missing tool: $tool" >&2; exit 1; }
done

# call <transport> <endpoint> <limit>: one request, response body on stdout
call() {
    case $1:$2 in
    json:catalog)
        curl -sSf --max-time "$TIMEOUT" --noproxy '*' -H 'x-transport: json' \
            "http://$HOST:$HTTP_PORT/catalog?items=$3" ;;
    json:products)
        curl -sSf --max-time "$TIMEOUT" --noproxy '*' -H 'x-transport: json' \
            "http://$HOST:$HTTP_PORT/products?limit=$3" ;;
    mix:catalog)
        curl -sSf --max-time "$TIMEOUT" --noproxy '*' -H 'x-transport: grpc' \
            "http://$HOST:$HTTP_PORT/catalog?items=$3" ;;
    mix:products)
        curl -sSf --max-time "$TIMEOUT" --noproxy '*' -H 'x-transport: grpc' \
            "http://$HOST:$HTTP_PORT/products?limit=$3" ;;
    grpc:catalog)
        grpcurl -plaintext -max-time "$TIMEOUT" \
            -import-path "$PROTO_DIR" -proto shop.proto \
            -d "{\"limit\":$3}" "$HOST:$GRPC_PORT" shop.v1.Order/Catalog ;;
    grpc:products)
        grpcurl -plaintext -max-time "$TIMEOUT" \
            -import-path "$PROTO_DIR" -proto shop.proto \
            -d "{\"limit\":$3}" "$HOST:$GRPC_PORT" shop.v1.Inventory/ListProducts ;;
    esac
}

# Fail early if a service is down or the two transports disagree
preflight() {
    local endpoint limit transport body count expected
    for endpoint in "${ENDPOINTS[@]}"; do
        for limit in "${LIMITS[@]}"; do
            expected=""
            for transport in "${TRANSPORTS[@]}"; do
                body=$(call "$transport" "$endpoint" "$limit") || {
                    echo "preflight failed: $transport $endpoint" >&2
                    exit 1
                }
                count=$(jq 'if type == "array" then length else (.products // []) | length end' <<<"$body")
                if ((count == 0 || count > limit)) || [[ -n $expected && $count != "$expected" ]]; then
                    echo "preflight failed: $transport $endpoint limit=$limit returned $count products" >&2
                    echo "check the seed data" >&2
                    exit 1
                fi
                expected=$count
            done
        done
    done
}

# worker <size> <test> <transport> <first index>
worker() {
    local size=$1 test=$2 transport=$3 i endpoint limit start end ok
    for ((i = $4; i < size; i += CONCURRENCY)); do
        endpoint=${ENDPOINTS[i % 2]}
        limit=${LIMITS[(i / 2) % ${#LIMITS[@]}]}

        # Same timer for both transports, process startup included
        start=$EPOCHREALTIME
        if call "$transport" "$endpoint" "$limit" >/dev/null 2>&1; then ok=1; else ok=0; fi
        end=$EPOCHREALTIME

        echo "$size,$test,$transport,$endpoint,$limit,$i,$ok,$start,$end"
    done
}

preflight

RAW="$SCRIPT_DIR/${LABEL}_benchmark_raw.csv"
SUMMARY="$SCRIPT_DIR/${LABEL}_benchmark_summary.csv"
COMPARISON="$SCRIPT_DIR/${LABEL}_benchmark_comparison.csv"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

echo "size,test,transport,endpoint,limit,request,ok,start,end" >"$RAW"

for size in $SIZES; do
    for ((test = 1; test <= TESTS; test++)); do
        for transport in "${TRANSPORTS[@]}"; do
            echo "[$transport] $size requests, test $test/$TESTS"
            for ((w = 0; w < CONCURRENCY; w++)); do
                worker "$size" "$test" "$transport" "$w" >"$TMP/$w.csv" &
            done
            wait
            cat "$TMP"/*.csv >>"$RAW"
        done
    done
done

uv run --no-project python - "$RAW" "$SUMMARY" "$COMPARISON" <<'PY'
import csv
import math
import statistics
import sys
from collections import defaultdict

raw_file, summary_file, comparison_file = sys.argv[1:4]

with open(raw_file, newline="") as f:
    rows = list(csv.DictReader(f))


def percentile(ordered, p):
    return ordered[max(0, math.ceil(p * len(ordered)) - 1)]


# Wall time of each batch, used for throughput
batches = defaultdict(list)
for row in rows:
    batches[row["size"], row["test"], row["transport"]].append(row)
wall = defaultdict(float)
for (size, _, transport), batch in batches.items():
    wall[size, transport] += max(float(r["end"]) for r in batch) - min(
        float(r["start"]) for r in batch
    )

groups = defaultdict(list)
for row in rows:
    for endpoint in ("all", row["endpoint"]):
        groups[int(row["size"]), endpoint, row["transport"]].append(row)

columns = ["size", "endpoint", "transport", "requests", "errors", "req_s",
           "mean_ms", "p50_ms", "p90_ms", "p95_ms", "p99_ms", "min_ms", "max_ms"]
table = []
for (size, endpoint, transport), group in sorted(groups.items()):
    ms = sorted(
        (float(r["end"]) - float(r["start"])) * 1000 for r in group if r["ok"] == "1"
    )
    values = ["-"] * 7
    if ms:
        stats = [statistics.mean(ms), *(percentile(ms, p) for p in (0.5, 0.9, 0.95, 0.99)),
                 ms[0], ms[-1]]
        values = [f"{v:.2f}" for v in stats]
    # Throughput only makes sense for the whole mix
    req_s = f"{len(ms) / wall[str(size), transport]:.1f}" if endpoint == "all" else "-"
    table.append([size, endpoint, transport, len(group), len(group) - len(ms), req_s, *values])

with open(summary_file, "w", newline="") as f:
    csv.writer(f).writerows([columns, *table])

print()
for line in [columns, *table]:
    print(" ".join(f"{str(v):>9}" for v in line))

# Side-by-side comparison, only possible when both transports ran
results = {(row[0], row[1], row[2]): dict(zip(columns[5:], row[5:])) for row in table}
names = {"mean_ms": "Mean", "p50_ms": "P50", "p90_ms": "P90", "p95_ms": "P95",
         "p99_ms": "P99", "min_ms": "Min", "max_ms": "Max", "req_s": "Req/s"}
comparison = []
for size, endpoint in sorted({(row[0], row[1]) for row in table}):
    other = "mix" if (size, endpoint, "mix") in results else "grpc"
    label = "Mix" if other == "mix" else "gRPC"
    grpc = results.get((size, endpoint, other))
    json_data = results.get((size, endpoint, "json"))
    if not grpc or not json_data:
        continue
    lines = []
    for key, name in names.items():
        if "-" in (grpc[key], json_data[key]):
            continue
        g, j = float(grpc[key]), float(json_data[key])
        diff = j - g
        change = diff / g * 100 if g else 0.0
        lines.append((name, g, j, diff, change))
        comparison.append([size, endpoint, name, g, j, round(diff, 2), round(change, 2)])
    # Print the whole mix only, per-endpoint rows go to the CSV
    if endpoint == "all":
        print(f"\n========== {size} REQUESTS: latency in ms ==========")
        print(f"{'Statistic':<12}{label:>12}{'JSON':>12}{'Difference':>14}{'Change':>12}")
        print("-" * 62)
        for name, g, j, diff, change in lines:
            print(f"{name:<12}{g:>12.2f}{j:>12.2f}{diff:>+14.2f}{change:>+11.2f}%")

if comparison:
    print(f"\nDifference = JSON - {label}. Change is relative to {label}.")
    with open(comparison_file, "w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["size", "endpoint", "statistic", other, "json",
                         "difference", "change_percent"])
        writer.writerows(comparison)
    print(f"Comparison saved to: {comparison_file}")
else:
    print("\nNo side-by-side comparison: use -t both or --mix.")
PY

echo
echo "Raw results: $RAW"
echo "Summary: $SUMMARY"
