# gRPC vs WebSocket

## 1. Tóm tắt

- **gRPC** là một **RPC framework**. Bạn khai báo contract bằng Protobuf, code client và server được generate, chạy trên HTTP/2.
- **WebSocket** là một **protocol** tạo kênh hai chiều, lâu dài giữa hai đầu. Nó chỉ chuyển message, còn ý nghĩa của message do bạn tự thiết kế.

Vì vậy hai thứ không nằm cùng một tầng:

```text
        gRPC                                  WebSocket
 ┌──────────────────────┐             ┌──────────────────────┐
 │ your service methods │             │ your app protocol    │ <- you design this
 ├──────────────────────┤             ├──────────────────────┤
 │ stubs + status codes │             │ (nothing built in)   │
 │ Protobuf             │             │ text / binary frames │
 ├──────────────────────┤             ├──────────────────────┤
 │ HTTP/2 streams       │             │ WebSocket framing    │
 ├──────────────────────┤             ├──────────────────────┤
 │ TLS (optional)       │             │ TLS (optional)       │
 │ TCP                  │             │ TCP                  │
 └──────────────────────┘             └──────────────────────┘
```

## 2. Connection hoạt động thế nào

```text
 gRPC: many calls multiplexed on one HTTP/2 connection

 client                                            server
   │════════════════ one TCP connection ═════════════│
   │── stream 1: HEADERS /chat.v1.Chat/Send, DATA ──▶│
   │── stream 3: HEADERS /chat.v1.Chat/Talk ────────▶│
   │◀─ stream 1: HEADERS, DATA, TRAILERS grpc-status │
   │◀─ stream 3: DATA ── DATA ── DATA ───────────────│
   │── stream 3: DATA ──────────────────────────────▶│


 WebSocket: HTTP upgrade, then one message channel

 client                                            server
   │── GET /ws  Upgrade: websocket ─────────────────▶│
   │◀─ 101 Switching Protocols ──────────────────────│
   │═════════ no more HTTP, only frames ═════════════│
   │── text ────────────────────────────────────────▶│
   │◀──────────────────────────────────────── text ──│
   │◀─────────────────────────────────── ping/pong ─▶│
   │── close ───────────────────────────────────────▶│
```

(Sơ đồ WebSocket là kiểu phổ biến trên HTTP/1.1. RFC 8441 cho phép chạy WebSocket trên HTTP/2.)

## 3. So sánh

| Tiêu chí | gRPC | WebSocket |
|---|---|---|
| Contract | `.proto`, có type, generate code | Tự định nghĩa |
| Payload | Thường là Protobuf (binary) | Text hoặc binary bất kỳ |
| Kiểu giao tiếp | Unary, 3 kiểu streaming | Full-duplex message |
| Ghép request với response | Có sẵn (mỗi call một stream) | Tự thêm `id` |
| Error | Status code chuẩn | Close code, lỗi nghiệp vụ tự định nghĩa |
| Deadline / cancellation | Có sẵn | Tự làm |
| Flow control | Theo từng HTTP/2 stream | Dựa vào TCP, app tự lo buffer |
| Multiplexing | Có | Không có sẵn |
| Browser | Cần gRPC-Web và proxy hoặc middleware | Hỗ trợ native |
| Debug | `grpcurl` | Browser DevTools, `websocat` |

## 4. gRPC snippets

Crate: `tonic` 0.14, `tonic-prost`, `prost` 0.14, `tokio`, `tokio-stream`. Build dependency là `tonic-prost-build`. Máy cần có `protoc`.

### Contract: `proto/chat.proto`

```protobuf
syntax = "proto3";
package chat.v1;

service Chat {
  rpc Send(ChatMessage) returns (SendReply);                  // unary
  rpc Join(JoinRequest) returns (stream ChatMessage);         // server streaming
  rpc Upload(stream ChatMessage) returns (SendReply);         // client streaming
  rpc Talk(stream ChatMessage) returns (stream ChatMessage);  // bidirectional
}

message ChatMessage {
  string user = 1;
  string text = 2;
}
message JoinRequest { string user = 1; }
message SendReply { uint32 delivered = 1; }
```

### `build.rs`

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::compile_protos("proto/chat.proto")?;
    Ok(())
}
```

### Server

```rust
use std::pin::Pin;

use tokio::sync::broadcast;
use tokio_stream::{Stream, StreamExt, wrappers::BroadcastStream};
use tonic::{Request, Response, Status, Streaming, transport::Server};

pub mod pb {
    tonic::include_proto!("chat.v1");
}
use pb::{
    ChatMessage, JoinRequest, SendReply,
    chat_server::{Chat, ChatServer},
};

struct ChatService {
    room: broadcast::Sender<ChatMessage>,
}

type MessageStream = Pin<Box<dyn Stream<Item = Result<ChatMessage, Status>> + Send>>;

impl ChatService {
    fn subscribe(&self) -> MessageStream {
        // A slow subscriber that lags just skips the missed messages
        Box::pin(BroadcastStream::new(self.room.subscribe()).filter_map(|m| m.ok().map(Ok)))
    }

    fn publish(&self, message: ChatMessage) -> u32 {
        self.room.send(message).map_or(0, |n| n as u32)
    }
}

#[tonic::async_trait]
impl Chat for ChatService {
    async fn send(&self, req: Request<ChatMessage>) -> Result<Response<SendReply>, Status> {
        let message = req.into_inner();
        if message.text.is_empty() {
            return Err(Status::invalid_argument("text must not be empty"));
        }
        let delivered = self.publish(message);
        Ok(Response::new(SendReply { delivered }))
    }

    type JoinStream = MessageStream;

    async fn join(&self, _: Request<JoinRequest>) -> Result<Response<Self::JoinStream>, Status> {
        Ok(Response::new(self.subscribe()))
    }

    async fn upload(
        &self,
        req: Request<Streaming<ChatMessage>>,
    ) -> Result<Response<SendReply>, Status> {
        let mut inbound = req.into_inner();
        let mut delivered = 0;
        while let Some(message) = inbound.message().await? {
            delivered += self.publish(message);
        }
        Ok(Response::new(SendReply { delivered }))
    }

    type TalkStream = MessageStream;

    async fn talk(
        &self,
        req: Request<Streaming<ChatMessage>>,
    ) -> Result<Response<Self::TalkStream>, Status> {
        let mut inbound = req.into_inner();
        let outbound = self.subscribe();
        let room = self.room.clone();
        tokio::spawn(async move {
            while let Ok(Some(message)) = inbound.message().await {
                let _ = room.send(message);
            }
        });
        Ok(Response::new(outbound))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let service = ChatService {
        room: broadcast::channel(64).0,
    };
    Server::builder()
        .add_service(ChatServer::new(service))
        .serve("127.0.0.1:50051".parse()?)
        .await?;
    Ok(())
}
```

### Client

```rust
use std::time::Duration;

use tonic::Request;

pub mod pb {
    tonic::include_proto!("chat.v1");
}
use pb::{ChatMessage, chat_client::ChatClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = ChatClient::connect("http://127.0.0.1:50051").await?;

    // Unary call with a deadline that is propagated to the server
    let mut request = Request::new(ChatMessage {
        user: "an".into(),
        text: "hello".into(),
    });
    request.set_timeout(Duration::from_secs(2));
    let reply = client.send(request).await?.into_inner();
    println!("delivered to {}", reply.delivered);

    // Bidirectional streaming
    let outbound = tokio_stream::iter(["one", "two"].map(|text| ChatMessage {
        user: "an".into(),
        text: text.into(),
    }));
    let mut inbound = client.talk(outbound).await?.into_inner();
    while let Some(message) = inbound.message().await? {
        println!("{}: {}", message.user, message.text);
    }
    Ok(())
}
```

Stream của `talk` không tự kết thúc vì room vẫn mở, nên client tiếp tục nghe cho đến khi bạn bấm `Ctrl-C`.

## 5. WebSocket snippets

Crate: `axum` 0.8 (feature `ws`), `tokio`, `serde`, `serde_json`. Client dùng `tokio-tungstenite` và `futures-util`.

### Server

```rust
use axum::{
    Router,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
    routing::any,
};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast::{self, error::RecvError};

/// The protocol is yours to design: WebSocket only carries frames.
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ClientEvent {
    Send { user: String, text: String },
}

async fn upgrade(ws: WebSocketUpgrade, State(room): State<broadcast::Sender<String>>) -> Response {
    ws.max_message_size(64 * 1024)
        .on_upgrade(move |socket| handle(socket, room))
}

async fn handle(mut socket: WebSocket, room: broadcast::Sender<String>) {
    let mut inbox = room.subscribe();
    loop {
        tokio::select! {
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Text(raw))) => match serde_json::from_str(&raw) {
                    Ok(ClientEvent::Send { user, text }) => {
                        let _ = room.send(format!("{user}: {text}"));
                    }
                    Err(e) => {
                        let error = format!("bad request: {e}");
                        if socket.send(Message::text(error)).await.is_err() {
                            break;
                        }
                    }
                },
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                Some(Ok(_)) => {} // ping/pong are handled by the library
            },
            outgoing = inbox.recv() => match outgoing {
                Ok(line) => {
                    if socket.send(Message::text(line)).await.is_err() {
                        break;
                    }
                }
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => break,
            },
        }
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new()
        .route("/ws", any(upgrade))
        .with_state(broadcast::channel::<String>(64).0);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await
}
```

### Rust client

```rust
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::Message};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (mut socket, _) = connect_async("ws://127.0.0.1:3000/ws").await?;
    let event = serde_json::json!({ "type": "send", "user": "an", "text": "hello" });
    socket.send(Message::text(event.to_string())).await?;

    if let Some(message) = socket.next().await {
        println!("{}", message?.to_text()?);
    }
    socket.close(None).await?;
    Ok(())
}
```

### Browser client

```js
const socket = new WebSocket("ws://127.0.0.1:3000/ws");
socket.onopen = () =>
  socket.send(JSON.stringify({ type: "send", user: "an", text: "hello" }));
socket.onmessage = (event) => console.log(event.data);
```

## 6. Caveat khi chạy production

**gRPC**

- Load balancer L4 chỉ chia **connection**, không chia từng call. Client giữ một connection lâu dài có thể dồn hết vào một backend. Cần L7 proxy hoặc client-side load balancing.
- Luôn đặt deadline. Mặc định call có thể chờ vô hạn.
- Đổi schema phải giữ field number cũ. Field đã xóa thì đánh dấu `reserved`.
- `tonic` giới hạn message nhận vào là 4 MB theo mặc định. Dữ liệu lớn nên chia thành stream.

**WebSocket**

- Cần heartbeat để phát hiện connection chết, vì proxy và NAT thường cắt connection idle.
- Client phải tự reconnect (nên có exponential backoff) và đồng bộ lại message bị lỡ.
- Server phải kiểm tra header `Origin` để chống Cross-Site WebSocket Hijacking khi auth bằng cookie.
- Browser `WebSocket` API không cho set header `Authorization`. Thường dùng cookie hoặc token gửi ở message đầu tiên.
- Scale nhiều server cần pub/sub chung (Redis, NATS...), vì mỗi connection nằm trên một instance.

Các snippet trên bỏ qua TLS và auth để dễ đọc.

## 7. Chọn cái nào

```text
 Is the peer a browser?
 ├── yes ── need two-way realtime? ── yes ──▶ WebSocket
 │                                 └─ server push only ──▶ SSE
 │                                    plain request/response ──▶ REST (or gRPC-Web)
 └── no  ── service-to-service with a typed contract? ── yes ──▶ gRPC
                                                      └─ no ───▶ WebSocket / REST
```

- **gRPC** hợp với microservices, polyglot, internal API.
- **WebSocket** hợp với chat, game, collaborative editing, dashboard realtime.
- Kết hợp cả hai cũng phổ biến: browser nói WebSocket với gateway, gateway nói gRPC với các service phía sau.
