use std::{env, time::Duration};

use axum::{
    Router,
    body::Bytes,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode, header},
    response::{
        Html, IntoResponse, Response,
        sse::{Event, KeepAlive, Sse},
    },
    routing::{get, post},
};
use serde_json::json;
use tokio::time::{Instant, timeout_at};
use tonic::{
    Code, Request, Status,
    transport::{Channel, Endpoint},
};
use tracing::{info, warn};

pub mod pb {
    tonic::include_proto!("recognize.v1");
}
use pb::{RecognizeRequest, recognizer_client::RecognizerClient};

#[derive(Clone)]
struct App {
    channel: Channel,
    timeout: Duration,
}

/// Logs a cancellation if the stream is dropped before it finishes.
struct Guard {
    id: String,
    finished: bool,
}

impl Drop for Guard {
    fn drop(&mut self) {
        if !self.finished {
            warn!(
                "[{}] browser disconnected, cancelling the gRPC call.",
                self.id
            );
        }
    }
}

fn code_name(code: Code) -> &'static str {
    match code {
        Code::Unavailable => "UNAVAILABLE",
        Code::DeadlineExceeded => "DEADLINE_EXCEEDED",
        Code::InvalidArgument => "INVALID_ARGUMENT",
        Code::FailedPrecondition => "FAILED_PRECONDITION",
        Code::Cancelled => "CANCELLED",
        _ => "INTERNAL",
    }
}

fn error_event(id: &str, deadline: Instant, status: Status) -> Event {
    // A local timeout can surface as another code, so check the clock too.
    let code = if Instant::now() >= deadline {
        Code::DeadlineExceeded
    } else {
        status.code()
    };
    warn!(
        "[{id}] failed with {}: {}",
        code_name(code),
        status.message()
    );
    let data = json!({ "code": code_name(code), "message": status.message() });
    Event::default().event("error").data(data.to_string())
}

async fn recognize(State(app): State<App>, headers: HeaderMap, body: Bytes) -> Response {
    let is_png = headers
        .get(header::CONTENT_TYPE)
        .is_some_and(|v| v == "image/png");
    if !is_png {
        return (
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Send an image/png body.",
        )
            .into_response();
    }

    let id = uuid::Uuid::new_v4().to_string()[..8].to_string();
    info!("[{id}] received {} bytes.", body.len());

    let stream = async_stream::stream! {
        let started = Instant::now();
        let deadline = started + app.timeout;
        let mut guard = Guard { id: id.clone(), finished: false };
        let mut chunks = 0u32;

        let mut request = Request::new(RecognizeRequest { png: body.to_vec() });
        request.set_timeout(app.timeout);
        request.metadata_mut().insert("x-request-id", id.parse().expect("The ID is ASCII."));

        let mut client = RecognizerClient::new(app.channel);
        let result: Result<(), Status> = 'call: {
            let mut inbound = match timeout_at(deadline, client.recognize(request)).await {
                Ok(Ok(response)) => response.into_inner(),
                Ok(Err(status)) => break 'call Err(status),
                Err(_) => break 'call Err(Status::deadline_exceeded("The deadline passed.")),
            };
            loop {
                match timeout_at(deadline, inbound.message()).await {
                    Ok(Ok(Some(chunk))) => {
                        chunks += 1;
                        let data = json!({ "text": chunk.text });
                        yield Ok::<_, !>(Event::default().event("token").data(data.to_string()));
                    }
                    Ok(Ok(None)) => break 'call Ok(()),
                    Ok(Err(status)) => break 'call Err(status),
                    Err(_) => break 'call Err(Status::deadline_exceeded("The deadline passed.")),
                }
            }
        };

        guard.finished = true;
        match result {
            Ok(()) => {
                info!("[{id}] done, {chunks} chunks in {} ms.", started.elapsed().as_millis());
                yield Ok(Event::default().event("done").data("{}"));
            }
            Err(status) => yield Ok(error_event(&id, deadline, status)),
        }
    };

    Sse::new(stream)
        .keep_alive(KeepAlive::default())
        .into_response()
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().init();

    let grpc_addr = env::var("GRPC_ADDR")?;
    let listen = env::var("LISTEN_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".into());
    let seconds = env::var("REQUEST_TIMEOUT_SECONDS")
        .unwrap_or_else(|_| "120".into())
        .parse()?;

    // Connect lazily so the gateway starts even if the home server is down.
    let channel = Endpoint::from_shared(grpc_addr.clone())?
        .connect_timeout(Duration::from_secs(5))
        .connect_lazy();

    let router = Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../static/index.html")) }),
        )
        .route("/recognize", post(recognize))
        .layer(DefaultBodyLimit::max(3 * 1024 * 1024))
        .with_state(App {
            channel,
            timeout: Duration::from_secs(seconds),
        });

    let listener = tokio::net::TcpListener::bind(&listen).await?;
    info!("Listening on {listen}, gRPC target is {grpc_addr}.");
    axum::serve(listener, router).await?;
    Ok(())
}
