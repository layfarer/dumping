import asyncio
import base64
import json
import logging
import os
import signal
import struct
import time

import grpc
import httpx
import recognize_pb2 as pb2
import recognize_pb2_grpc as pb2_grpc
from grpc_health.v1 import health, health_pb2, health_pb2_grpc
from grpc_reflection.v1alpha import reflection

BACKEND = os.getenv("INFERENCE_BACKEND", "ollama")
OLLAMA_URL = os.getenv("OLLAMA_URL", "http://ollama:11434")
MODEL = os.getenv("MODEL", "qwen3.5:9b")
PORT = os.getenv("GRPC_PORT", "50051")
# Maximum number of generated tokens in one answer. Use -1 for no limit.
MAX_TOKENS = int(os.getenv("MAX_TOKENS") or "40")
PROMPT = (
    os.getenv("PROMPT")
    or "Guess what this hand-drawn sketch shows. Answer in English with one short sentence."
)

log = logging.getLogger("inference")


def get_mock(png):
    """Builds the mock reply from the received PNG."""
    size = f"{len(png)} bytes"
    if png[12:16] == b"IHDR" and len(png) >= 24:
        width, height = struct.unpack(">II", png[16:24])
        size = f"{width}x{height}, {len(png)} bytes"
    return f"Mock guess: a cat. Received a PNG ({size})."


async def mock_tokens(png):
    for char in get_mock(png):
        await asyncio.sleep(0.03)
        yield char


async def ollama_tokens(png):
    body = {
        "model": MODEL,
        "stream": True,
        "think": False,
        "keep_alive": "30m",
        "options": {"num_predict": MAX_TOKENS},
        "messages": [
            {
                "role": "user",
                "content": PROMPT,
                "images": [base64.b64encode(png).decode()],
            }
        ],
    }
    # Leaving this block closes the connection, which stops generation in Ollama.
    async with httpx.AsyncClient(timeout=httpx.Timeout(None, connect=5)) as client:
        async with client.stream("POST", f"{OLLAMA_URL}/api/chat", json=body) as res:
            res.raise_for_status()
            async for line in res.aiter_lines():
                if not line:
                    continue
                item = json.loads(line)
                if "error" in item:
                    raise RuntimeError(item["error"])
                text = item.get("message", {}).get("content", "")
                if text:
                    yield text


class Recognizer(pb2_grpc.RecognizerServicer):
    async def Recognize(self, request, context):
        rid = dict(context.invocation_metadata()).get("x-request-id", "-")
        started = time.monotonic()
        chunks = 0
        log.info("[%s] received %d bytes, backend=%s.", rid, len(request.png), BACKEND)

        if not request.png.startswith(b"\x89PNG"):
            log.warning("[%s] rejected a non-PNG payload.", rid)
            await context.abort(
                grpc.StatusCode.INVALID_ARGUMENT, "The payload is not a PNG."
            )

        tokens = mock_tokens if BACKEND == "mock" else ollama_tokens
        try:
            async for text in tokens(request.png):
                chunks += 1
                if chunks == 1:
                    log.info(
                        "[%s] first chunk after %.2f s.",
                        rid,
                        time.monotonic() - started,
                    )
                yield pb2.RecognizeChunk(text=text)
            log.info(
                "[%s] done, %d chunks in %.2f s.",
                rid,
                chunks,
                time.monotonic() - started,
            )
        except asyncio.CancelledError:
            log.warning(
                "[%s] cancelled by the client or the deadline after %d chunks.",
                rid,
                chunks,
            )
            raise
        except httpx.HTTPStatusError as err:
            log.error("[%s] Ollama returned %s.", rid, err.response.status_code)
            await context.abort(
                grpc.StatusCode.FAILED_PRECONDITION,
                f"Ollama returned {err.response.status_code}. Check the model name.",
            )
        except httpx.HTTPError as err:
            log.error("[%s] Ollama is not reachable: %r.", rid, err)
            await context.abort(grpc.StatusCode.UNAVAILABLE, "Ollama is not reachable.")
        except (RuntimeError, ValueError) as err:
            log.error("[%s] inference failed: %s.", rid, err)
            await context.abort(grpc.StatusCode.INTERNAL, "Inference failed.")


async def main():
    logging.basicConfig(
        level=logging.INFO, format="%(asctime)s %(levelname)s %(message)s"
    )
    server = grpc.aio.server()
    pb2_grpc.add_RecognizerServicer_to_server(Recognizer(), server)

    name = pb2.DESCRIPTOR.services_by_name["Recognizer"].full_name
    checker = health.aio.HealthServicer()
    health_pb2_grpc.add_HealthServicer_to_server(checker, server)
    await checker.set(name, health_pb2.HealthCheckResponse.SERVING)
    reflection.enable_server_reflection(
        (name, health.SERVICE_NAME, reflection.SERVICE_NAME), server
    )

    server.add_insecure_port(f"0.0.0.0:{PORT}")
    await server.start()
    log.info("gRPC server listening on port %s.", PORT)

    stop = asyncio.Event()
    for sig in (signal.SIGINT, signal.SIGTERM):
        asyncio.get_running_loop().add_signal_handler(sig, stop.set)
    await stop.wait()
    await server.stop(grace=5)


if __name__ == "__main__":
    asyncio.run(main())
