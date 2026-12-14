import argparse
import ipaddress
import json
import os
import uuid
from contextlib import asynccontextmanager

import grpc
import httpx
import shop_pb2
import shop_pb2_grpc
import uvicorn
from fastapi import FastAPI, Query, Request
from fastapi.responses import JSONResponse, StreamingResponse
from pydantic import BaseModel, Field

DEADLINE = 0.5  # seconds, applied to every unary call
DEFAULT_TRANSPORT = os.getenv("TRANSPORT", "grpc")
HTTP_STATUS = {
    grpc.StatusCode.INVALID_ARGUMENT: 400,
    grpc.StatusCode.NOT_FOUND: 404,
    grpc.StatusCode.FAILED_PRECONDITION: 409,
    grpc.StatusCode.UNAVAILABLE: 503,
    grpc.StatusCode.DEADLINE_EXCEEDED: 504,
}


class UpstreamError(Exception):
    def __init__(self, status: int, body: dict):
        self.status, self.body = status, body


def product_dict(p):
    return {"id": p.id, "name": p.name, "price_cents": p.price_cents, "stock": p.stock}


def order_dict(o):
    return {
        "order_id": o.order_id,
        "product_id": o.product_id,
        "quantity": o.quantity,
        "total_cents": o.total_cents,
    }


def sse(data: dict) -> str:
    return f"data: {json.dumps(data, separators=(',', ':'))}\n\n"


class GrpcBackend:
    def __init__(self, inventory_channel, order_channel):
        self.inventory = shop_pb2_grpc.InventoryStub(inventory_channel)
        self.order = shop_pb2_grpc.OrderStub(order_channel)

    async def _unary(self, method, message, headers):
        return await method(message, timeout=DEADLINE, metadata=list(headers.items()))

    async def products(self, limit, headers):
        request = shop_pb2.ListProductsRequest(limit=limit)
        reply = await self._unary(self.inventory.ListProducts, request, headers)
        return [product_dict(p) for p in reply.products]

    async def catalog(self, limit, headers):
        request = shop_pb2.ListProductsRequest(limit=limit)
        reply = await self._unary(self.order.Catalog, request, headers)
        return [product_dict(p) for p in reply.products]

    async def create_order(self, body, headers):
        request = shop_pb2.CreateOrderRequest(**body)
        return order_dict(await self._unary(self.order.CreateOrder, request, headers))

    async def get_order(self, order_id, headers):
        request = shop_pb2.GetOrderRequest(order_id=order_id)
        return order_dict(await self._unary(self.order.GetOrder, request, headers))

    async def watch(self, product_id, headers):
        call = self.inventory.WatchStock(
            shop_pb2.WatchStockRequest(product_id=product_id),
            metadata=list(headers.items()),
        )
        # Read the first message early so errors still map to an HTTP status
        first = await call.read()

        async def events():
            message = first
            try:
                while message != grpc.aio.EOF:
                    yield sse(
                        {"product_id": message.product_id, "stock": message.stock}
                    )
                    message = await call.read()
            except grpc.aio.AioRpcError as error:
                yield f"event: error\ndata: {error.code().name}\n\n"
            finally:
                call.cancel()

        return events()


class JsonBackend:
    def __init__(self, inventory: httpx.AsyncClient, order: httpx.AsyncClient):
        self.inventory, self.order = inventory, order

    async def _call(self, client, method, url, headers, **kwargs):
        # The deadline has to be passed along by hand
        headers = headers | {"x-timeout-ms": str(int(DEADLINE * 1000))}
        response = await client.request(method, url, headers=headers, **kwargs)
        if response.is_error:
            raise UpstreamError(response.status_code, response.json())
        return response.json()

    async def products(self, limit, headers):
        url = f"/products?limit={limit}"
        return (await self._call(self.inventory, "GET", url, headers))["products"]

    async def catalog(self, limit, headers):
        url = f"/catalog?limit={limit}"
        return (await self._call(self.order, "GET", url, headers))["products"]

    async def create_order(self, body, headers):
        return await self._call(self.order, "POST", "/orders", headers, json=body)

    async def get_order(self, order_id, headers):
        return await self._call(self.order, "GET", f"/orders/{order_id}", headers)

    async def watch(self, product_id, headers):
        request = self.inventory.build_request(
            "GET", f"/products/{product_id}/watch", headers=headers, timeout=None
        )
        response = await self.inventory.send(request, stream=True)
        if response.is_error:
            await response.aread()
            raise UpstreamError(response.status_code, response.json())

        async def events():
            try:
                async for chunk in response.aiter_bytes():
                    yield chunk
            finally:
                await response.aclose()

        return events()


async def forward(method, request, context):
    """Forward a unary gRPC call to the service that owns it."""
    incoming = dict(context.invocation_metadata())
    headers = {"x-request-id": incoming.get("x-request-id") or str(uuid.uuid4())}
    if delay := incoming.get("x-demo-delay-ms"):
        headers["x-demo-delay-ms"] = delay
    try:
        return await method(request, timeout=DEADLINE, metadata=list(headers.items()))
    except grpc.aio.AioRpcError as error:
        await context.abort(error.code(), error.details())


class InventoryGateway(shop_pb2_grpc.InventoryServicer):
    def __init__(self, backend: GrpcBackend):
        self.backend = backend

    async def ListProducts(self, request, context):
        return await forward(self.backend.inventory.ListProducts, request, context)


class OrderGateway(shop_pb2_grpc.OrderServicer):
    def __init__(self, backend: GrpcBackend):
        self.backend = backend

    async def Catalog(self, request, context):
        return await forward(self.backend.order.Catalog, request, context)


def http_client(port: int) -> httpx.AsyncClient:
    return httpx.AsyncClient(
        base_url=f"http://127.0.0.1:{port}",
        timeout=DEADLINE,
        trust_env=False,
        limits=httpx.Limits(max_connections=100, max_keepalive_connections=100),
    )


@asynccontextmanager
async def lifespan(app: FastAPI):
    # Channels and HTTP connections are reused across requests
    async with (
        grpc.aio.insecure_channel("127.0.0.1:50051") as inventory_channel,
        grpc.aio.insecure_channel("127.0.0.1:50052") as order_channel,
        http_client(8081) as inventory_http,
        http_client(8082) as order_http,
    ):
        app.state.backends = {
            "grpc": GrpcBackend(inventory_channel, order_channel),
            "json": JsonBackend(inventory_http, order_http),
        }
        # Public gRPC entry point, next to the HTTP one
        server = grpc.aio.server()
        backend = app.state.backends["grpc"]
        shop_pb2_grpc.add_InventoryServicer_to_server(InventoryGateway(backend), server)
        shop_pb2_grpc.add_OrderServicer_to_server(OrderGateway(backend), server)
        address = getattr(app.state, "grpc_address", "127.0.0.1:50050")
        server.add_insecure_port(address)
        await server.start()
        try:
            yield
        finally:
            await server.stop(grace=1)


app = FastAPI(lifespan=lifespan)


@app.exception_handler(grpc.aio.AioRpcError)
async def rpc_error(_: Request, error: grpc.aio.AioRpcError):
    return JSONResponse(
        status_code=HTTP_STATUS.get(error.code(), 500),
        content={"code": error.code().name, "detail": error.details()},
    )


@app.exception_handler(UpstreamError)
async def upstream_error(_: Request, error: UpstreamError):
    return JSONResponse(status_code=error.status, content=error.body)


@app.exception_handler(httpx.TransportError)
async def transport_error(_: Request, error: httpx.TransportError):
    timed_out = isinstance(error, httpx.TimeoutException)
    code = "DEADLINE_EXCEEDED" if timed_out else "UNAVAILABLE"
    return JSONResponse(status_code=504 if timed_out else 503, content={"code": code})


def context(request: Request):
    """Pick the backend for this request and collect the headers to forward."""
    transport = request.headers.get("x-transport", DEFAULT_TRANSPORT)
    backend = request.app.state.backends.get(transport)
    if backend is None:
        raise UpstreamError(
            400, {"code": "INVALID_ARGUMENT", "detail": "unknown transport"}
        )
    headers = {"x-request-id": request.headers.get("x-request-id") or str(uuid.uuid4())}
    if delay := request.headers.get("x-demo-delay-ms"):
        headers["x-demo-delay-ms"] = delay
    return backend, headers


class NewOrder(BaseModel):
    product_id: int = Field(ge=0, lt=2**32)
    quantity: int = Field(ge=0, lt=2**32)


@app.get("/products")
async def products(request: Request, limit: int = Query(10, ge=1, le=1000)):
    backend, headers = context(request)
    return await backend.products(limit, headers)


@app.get("/catalog")
async def catalog(request: Request, items: int = Query(10, ge=1, le=1000)):
    backend, headers = context(request)
    return await backend.catalog(items, headers)


@app.post("/orders", status_code=201)
async def create_order(body: NewOrder, request: Request):
    backend, headers = context(request)
    return await backend.create_order(body.model_dump(), headers)


@app.get("/orders/{order_id}")
async def get_order(order_id: int, request: Request):
    backend, headers = context(request)
    return await backend.get_order(order_id, headers)


@app.get("/products/{product_id}/watch")
async def watch(product_id: int, request: Request):
    backend, headers = context(request)
    events = await backend.watch(product_id, headers)
    return StreamingResponse(events, media_type="text/event-stream")


def main():
    parser = argparse.ArgumentParser(description="Run the gateway (HTTP and gRPC).")
    parser.add_argument(
        "--ip",
        type=ipaddress.ip_address,
        default=ipaddress.ip_address("127.0.0.1"),
        help="address to listen on",
    )
    parser.add_argument("--port", type=int, default=8000, help="HTTP port")
    parser.add_argument("--grpc-port", type=int, default=50050, help="gRPC port")
    args = parser.parse_args()

    ip = str(args.ip)
    # gRPC needs brackets around an IPv6 address
    host = f"[{ip}]" if args.ip.version == 6 else ip
    app.state.grpc_address = f"{host}:{args.grpc_port}"
    uvicorn.run(app, host=ip, port=args.port, access_log=False)


if __name__ == "__main__":
    main()
