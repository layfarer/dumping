# Setup and run

This guide installs the tooling and starts the three services. For concepts and `curl` usage, see [README.md](README.md).

Commands assume macOS with Homebrew. Every code block starts from the project root.

## 1. Install tooling

```bash
brew install protobuf grpc cmake rustup uv cpp-httplib nlohmann-json \
  bash grpcurl jq  # needed by the benchmark scripts

# Homebrew does not put rustup on PATH by default
export PATH="$(brew --prefix rustup)/bin:$PATH"
rustup default stable
```

## 2. Prepare each service

### gateway (Python)

```bash
cd gateway
uv sync
uv run python -m grpc_tools.protoc -I ../proto \
  --python_out=. --pyi_out=. --grpc_python_out=. ../proto/shop.proto
```

### inventory (Rust)

`build.rs` generates the stubs during the build.

```bash
cd inventory
cargo build --release
```

### order (C++)

CMake generates the stubs during the build.

```bash
cd order
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build
```

## 3. Start the services

Use three terminals and start them in this order.

```bash
# Terminal 1: gRPC on :50051, JSON on :8081
cd inventory && cargo run --release
```

```bash
# Terminal 2: gRPC on :50052, JSON on :8082
cd order && ./build/order
```

```bash
# Terminal 3: HTTP on :8000, gRPC on :50050
cd gateway && uv run main.py --ip 127.0.0.1 --port 8000
```

For the remote benchmark, start the gateway on the remote machine with `--ip 0.0.0.0` instead. This exposes ports 8000 and 50050 on every network interface without authentication, so use it on a trusted network only. The other two services can stay on `127.0.0.1` of that machine.

Run each command from the folder shown, because the SQLite files are created in the current directory.

## 4. Verify

```bash
curl -s 'localhost:8000/products?limit=3'
```

A JSON list with three products means the gateway can reach inventory. Continue with the demo script in [README.md](README.md).

To default to JSON mode, start the gateway with `TRANSPORT=json` in front of the command.

## 5. Run the benchmark

Keep all three services running. Run these commands from the project root.

```bash
chmod +x benchmark/*.sh
```

```bash
# Services on this machine
./benchmark/local_benchmark.sh

# Services on the remote host (default 100.89.125.30)
./benchmark/remote_benchmark.sh
HOST=192.168.1.10 ./benchmark/remote_benchmark.sh

# Browser-like: HTTP to the gateway, gRPC vs JSON inside (no grpcurl)
./benchmark/local_benchmark.sh --mix
./benchmark/remote_benchmark.sh --mix

# One transport only, smaller run
./benchmark/local_benchmark.sh -t grpc -n "100" -r 1
```

| Option | Meaning                  | Default         |
|--------|--------------------------|-----------------|
| `-t`   | `json`, `grpc`, `mix` or `both` | `both`   |
| `--mix` | compare `json` with `mix` | off |
| `-n`   | request counts           | `100 1000 3000` |
| `-r`   | repetitions of each size | `3`             |
| `-c`   | concurrent workers       | `1`             |

Each run writes `<local|remote>_benchmark_raw.csv` and `<local|remote>_benchmark_summary.csv` into `benchmark/`. With `--mix` the file names start with `local_mix` or `remote_mix`. With `-t both` it also prints a side-by-side comparison and saves it to `<local|remote>_benchmark_comparison.csv`.

## 6. Stop and reset

Press `Ctrl+C` in each terminal. To reset stock and orders, stop the services and delete the databases.

```bash
rm -f inventory/inventory.db order/order.db
```

## After changing `shop.proto`

Run the Python `protoc` command again, then rebuild `inventory` and `order`. Restart all three services.
