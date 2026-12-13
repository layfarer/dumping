# grpc-shop: a small gRPC teaching demo

Three services, three languages, one `.proto` contract.

| Service   | Language | Stack                    | Storage           | Port                        |
|-----------|----------|--------------------------|-------------------|-----------------------------|
| gateway   | Python   | FastAPI + grpcio         | none              | 8000 (HTTP)                 |
| order     | C++      | grpc++ + SQLite          | `order.db`        | 50052 (gRPC), 8082 (JSON)   |
| inventory | Rust     | tonic + axum + rusqlite  | `inventory.db`    | 50051 (gRPC), 8081 (JSON)   |

There is no frontend. Everything is driven with `curl`.

Install the tooling and start the services with [SETUP.md](SETUP.md) first.

## Architecture

```text
                 +------------------+
                 |       curl       |
                 +--------+---------+
                          | HTTP/1.1 + JSON
                          v
              +-----------+------------+
              |   gateway (Python)     |
              |         :8000          |
              +-----+------------+-----+
                    |            |
                    v            |
           +--------+-------+    |
           |  order (C++)   |    |
           | :50052 / :8082 |    |
           +---+--------+---+    |
               |        |        |
               |        v        v
               |   +----+--------+----+
               |   | inventory (Rust) |
               |   |  :50051 / :8081  |
               |   +--------+---------+
               v            v
         [ order.db ]  [ inventory.db ]

Internal arrows are either ALL gRPC or ALL JSON (per request).
```

Each service owns its database.

## Choosing the transport

The `x-transport` header picks the protocol for the whole call chain. The value is `grpc` or `json`. Without the header, the gateway uses the `TRANSPORT` environment variable, which defaults to `grpc`.

```bash
curl -s -H 'x-transport: json' localhost:8000/catalog?items=3
curl -s -H 'x-transport: grpc' localhost:8000/catalog?items=3
```

Both modes run the same business logic. In JSON mode you have to build by hand what gRPC gives you: the deadline header, the error mapping and the message parsing. The hand-made deadline here is a simplification and does not subtract elapsed time.

## What is gRPC?

gRPC is a Remote Procedure Call framework. You declare services and messages in a `.proto` file, generate code for each language, and call a remote method much like a local function. It uses Protocol Buffers for serialization and HTTP/2 for transport.

## Features shown in this demo

| Feature               | Where to see it                                          |
|-----------------------|----------------------------------------------------------|
| Polyglot code gen     | Python, C++ and Rust share `proto/shop.proto`             |
| Unary RPC             | `CreateOrder`, `GetOrder`, `ListProducts`, `Reserve`     |
| Server streaming      | `WatchStock`                                             |
| Deadline propagation  | gateway → order → inventory                              |
| Status codes          | `NOT_FOUND`, `FAILED_PRECONDITION`, `DEADLINE_EXCEEDED`  |
| Metadata              | `x-request-id` appears in the logs of all services       |
| Binary encoding       | `benchmark.py` compares gRPC and JSON                      |

## The contract

`proto/shop.proto`:

```proto
syntax = "proto3";

package shop.v1;

service Inventory {
  rpc ListProducts(ListProductsRequest) returns (ListProductsResponse);
  rpc Reserve(ReserveRequest) returns (ReserveResponse);
  // Server streaming: one message now, then one per stock change
  rpc WatchStock(WatchStockRequest) returns (stream StockUpdate);
}

service Order {
  rpc CreateOrder(CreateOrderRequest) returns (OrderReply);
  rpc GetOrder(GetOrderRequest) returns (OrderReply);
  // Read-only path through all three services, used by the benchmark
  rpc Catalog(ListProductsRequest) returns (ListProductsResponse);
}

message Product {
  uint32 id = 1;
  string name = 2;
  int64 price_cents = 3;
  uint32 stock = 4;
}

message ListProductsRequest {
  uint32 limit = 1;
}

message ListProductsResponse {
  repeated Product products = 1;
}

message ReserveRequest {
  uint32 product_id = 1;
  uint32 quantity = 2;
}

message ReserveResponse {
  uint32 remaining = 1;
  int64 unit_price_cents = 2;
}

message WatchStockRequest {
  uint32 product_id = 1;
}

message StockUpdate {
  uint32 product_id = 1;
  uint32 stock = 2;
}

message CreateOrderRequest {
  uint32 product_id = 1;
  uint32 quantity = 2;
}

message GetOrderRequest {
  uint64 order_id = 1;
}

message OrderReply {
  uint64 order_id = 1;
  uint32 product_id = 2;
  uint32 quantity = 3;
  int64 total_cents = 4;
}
```

The numbers (`= 1`, `= 2`) are field numbers. They go on the wire instead of field names. Never reuse or renumber them. Adding a field with a new number keeps old clients working.

## Project layout

```text
grpc-shop/
├── proto/shop.proto
├── gateway/            # Python (uv)
│   ├── pyproject.toml
│   └── main.py
├── order/              # C++20
│   ├── CMakeLists.txt  # generates code with protoc
│   └── main.cpp
├── inventory/          # Rust (edition 2024)
│   ├── Cargo.toml
│   ├── build.rs        # generates code with tonic-prost-build
│   └── src/main.rs
├── README.md           # concepts and curl usage
├── benchmark.py        # JSON vs gRPC load test
└── SETUP.md            # tooling and startup
```

## HTTP API

| Method and path             | gRPC mode                | JSON mode                        |
|-----------------------------|--------------------------|----------------------------------|
| `GET /products`             | `Inventory.ListProducts` | `GET inventory/products`         |
| `GET /catalog?items=N`      | `Order.Catalog`          | `GET order/catalog`              |
| `POST /orders`              | `Order.CreateOrder`      | `POST order/orders`              |
| `GET /orders/{id}`          | `Order.GetOrder`         | `GET order/orders/{id}`          |
| `GET /products/{id}/watch`  | `Inventory.WatchStock`   | `GET inventory/.../watch` (SSE)  |

## Demo script

### 1. Unary calls across three languages

```bash
curl -s localhost:8000/products

curl -s -X POST localhost:8000/orders \
  -H 'content-type: application/json' \
  -H 'x-request-id: demo-1' \
  -d '{"product_id": 1, "quantity": 2}'

curl -s localhost:8000/orders/1
```

Look for `demo-1` in all three terminals.

### 2. Server streaming

```bash
# Terminal A: keeps the stream open
curl -N localhost:8000/products/1/watch

# Terminal B: change the stock
curl -s -X POST localhost:8000/orders \
  -H 'content-type: application/json' \
  -d '{"product_id": 1, "quantity": 1}'
```

The gateway turns the gRPC stream into Server-Sent Events.

### 3. Error mapping

```bash
# Not enough stock: FAILED_PRECONDITION -> HTTP 409
curl -i -X POST localhost:8000/orders \
  -H 'content-type: application/json' \
  -d '{"product_id": 1, "quantity": 100000}'

# Unknown order: NOT_FOUND -> HTTP 404
curl -i localhost:8000/orders/999999
```

Stop the inventory service and send an order again. The result is `UNAVAILABLE` -> HTTP 503.

### 4. Deadline propagation

The gateway gives every unary call a 500 ms deadline. The `x-demo-delay-ms` header makes inventory sleep before it touches the database.

```bash
# DEADLINE_EXCEEDED -> HTTP 504
curl -i -X POST localhost:8000/orders \
  -H 'content-type: application/json' \
  -H 'x-demo-delay-ms: 2000' \
  -d '{"product_id": 1, "quantity": 1}'
```

The order service builds its `ClientContext` with `grpc::ClientContext::FromServerContext` before calling `Reserve`, so the remaining time travels with the request. Custom metadata such as `x-request-id` and `x-demo-delay-ms` is not forwarded automatically in C++. The order service copies it explicitly.

## Benchmark: gRPC vs JSON

`benchmark.py` sends `GET /catalog` through gateway, order and inventory in both modes. It runs 1, 100, 10,000 and 1,000,000 requests. The path is read-only, so stock is not used up.

```bash
uv run --project gateway benchmark.py
uv run --project gateway benchmark.py --sizes 1 100 10000 --items 100
```

How to read the results:

- The 1,000,000 run can take a long time. Use `--sizes` to skip it while experimenting.
- A single request is noisy. Trust the larger runs.
- The single-process Python gateway and load generator are likely bottlenecks. The gap between modes can be small, and gRPC is not guaranteed to win.
- Try `--items 1000` to see how payload size changes the result.

## Trade-offs

- Binary messages are hard to read without tooling.
- Browsers cannot call native gRPC directly. They need gRPC-Web or a gateway like this one.
- Long-lived HTTP/2 connections need request-level load balancing.
- Code generation adds a build step.

## Known limitations

This is a teaching demo. It has no TLS, authentication or retries. `Reserve` and the order insert are not one transaction, so a failure between them leaves stock reserved without an order. A real system would need idempotency keys and a compensating action.
