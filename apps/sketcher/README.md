# Sketch Guess over gRPC

Draw a picture in the browser and watch a vision model on a home server guess it, token by token. The project exists to showcase gRPC across a real network.

## Architecture

```
LAPTOP                                          HOME SERVER

Browser          HTTP + SSE     Rust gateway    gRPC over Tailscale    Python inference
localhost:3000  ------------>   axum + tonic   ====================>   :50051
                                                                           |
                                                                           | HTTP
                                                                           v
                                                                       Ollama :11434
```

| Component | Runs on | Responsibility |
|---|---|---|
| Web page | Laptop browser. | Draws on a `<canvas>` or loads an image onto it, sends a PNG, and renders the stream. |
| Gateway | Laptop. | Serves the page and translates HTTP to gRPC. |
| Inference service | Home server. | Implements the gRPC service with a `mock` or `ollama` backend. |
| Ollama | Home server. | Runs the vision model. |

## Why this layout

- The gRPC link is the part that crosses the internet, so the demo shows it under real latency.
- Browsers cannot speak native gRPC, which gives the gateway a clear job.
- Tailscale encrypts the link, so the service uses plaintext gRPC inside the tailnet.

## gRPC contract

The file `proto/recognize.proto` is the single source of truth.

```proto
syntax = "proto3";

package recognize.v1;

// Recognizes hand-drawn pictures.
service Recognizer {
  // Takes one PNG image and streams the guess back in chunks.
  rpc Recognize(RecognizeRequest) returns (stream RecognizeChunk);
}

message RecognizeRequest {
  // PNG bytes of the drawing.
  bytes png = 1;
}

message RecognizeChunk {
  // The next piece of generated text.
  string text = 1;
}
```

## HTTP API

| Method | Path | Description |
|---|---|---|
| `GET` | `/` | Returns `index.html`. |
| `POST` | `/recognize` | Accepts an `image/png` body and returns an SSE stream. |

The stream carries three event types.

```
event: token
data: {"text": "A cat"}

event: done
data: {}

event: error
data: {"code": "UNAVAILABLE", "message": "Ollama is not reachable."}
```

The page reads the stream with `res.body.getReader()` because `EventSource` only supports `GET`. It also fills the canvas with white before drawing, since a transparent background can turn into a black image.

## Demo scenarios

The page shows the chunk count, the first chunk latency, and the total time.

| Scenario | Action | Expected result |
|---|---|---|
| Server streaming. | Draw something and press **Recognize**. | Text appears piece by piece. |
| Attached image. | Press **Attach**, drag a picture onto the canvas, or paste one with Ctrl+V or Cmd+V. Then press **Recognize**. | The picture appears on the canvas and the guess streams back. |
| Cancellation. | Close the tab during a response. | The inference log shows that the call was cancelled. |
| Deadline. | Set `REQUEST_TIMEOUT_SECONDS=1` and restart the gateway. | The page shows `DEADLINE_EXCEEDED` if the model is not finished in time. |
| Backend failure. | Stop Ollama on the home server. | The page shows `UNAVAILABLE`. |

## Configuration

| Variable | Used by | Default | Description |
|---|---|---|---|
| `GRPC_ADDR` | Gateway. | None. | Address of the inference service, such as `http://<server-IP>:50051`. |
| `LISTEN_ADDR` | Gateway. | `0.0.0.0:3000` | HTTP listen address inside the container. |
| `REQUEST_TIMEOUT_SECONDS` | Gateway. | `120` | Deadline for one gRPC call. |
| `INFERENCE_BACKEND` | Inference. | `ollama` | Either `ollama` or `mock`. |
| `OLLAMA_URL` | Inference. | `http://ollama:11434` | Base URL of Ollama. |
| `MODEL` | Inference. | `qwen3.5:9b` | The vision model. This project always uses `qwen3.5:9b`. |
| `PROMPT` | Inference. | A sketch guessing prompt. | Instruction sent with the image. |
| `GRPC_PORT` | Inference. | `50051` | gRPC listen port. |

## Repository layout

```
.
├── proto/recognize.proto
├── gateway/          (Cargo.toml, build.rs, src/, static/, Dockerfile)
├── inference/        (server.py, pyproject.toml, Dockerfile)
├── compose.server.yml
├── compose.laptop.yml
├── README.md
└── SETUP.md
```

## Getting started

Follow [SETUP.md](SETUP.md).
