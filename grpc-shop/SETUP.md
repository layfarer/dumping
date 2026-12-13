# Setup and run

This guide installs the tooling and starts the three services. For concepts and `curl` usage, see [README.md](README.md).

Commands assume macOS with Homebrew. Every code block starts from the project root.

## 1. Install tooling

```bash
brew install protobuf grpc cmake rustup uv cpp-httplib nlohmann-json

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
# Terminal 3: HTTP on :8000
cd gateway && uv run uvicorn main:app --port 8000 --no-access-log
```

Run each command from the folder shown, because the SQLite files are created in the current directory.

## 4. Verify

```bash
curl -s 'localhost:8000/products?limit=3'
```

A JSON list with three products means the gateway can reach inventory. Continue with the demo script in [README.md](README.md).

To default to JSON mode, start the gateway with `TRANSPORT=json` in front of the command.

Run the benchmark from the project root while all three services are up.

```bash
uv run --project gateway benchmark.py
```

## 5. Stop and reset

Press `Ctrl+C` in each terminal. To reset stock and orders, stop the services and delete the databases.

```bash
rm -f inventory/inventory.db order/order.db
```

## After changing `shop.proto`

Run the Python `protoc` command again, then rebuild `inventory` and `order`. Restart all three services.
