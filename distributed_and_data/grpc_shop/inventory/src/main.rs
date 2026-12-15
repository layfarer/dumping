use std::{
    error::Error,
    pin::Pin,
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::sse::{Event, Sse},
    response::{IntoResponse, Response as HttpResponse},
    routing::{get, post},
};
use rusqlite::{Connection, params};
use tokio::sync::broadcast;
use tokio_stream::{Stream, StreamExt, wrappers::BroadcastStream};
use tonic::{Request, Response, Status, transport::Server};

pub mod pb {
    tonic::include_proto!("shop.v1");
}
use pb::inventory_server::{Inventory, InventoryServer};
use pb::*;

struct Store {
    db: Connection,
    // Write-through cache, sorted by id
    products: Vec<Product>,
}

impl Store {
    fn open(path: &str) -> rusqlite::Result<Self> {
        let db = Connection::open(path)?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS products (
                id INTEGER PRIMARY KEY, name TEXT NOT NULL,
                price_cents INTEGER NOT NULL, stock INTEGER NOT NULL)",
        )?;
        let tx = db.unchecked_transaction()?;
        for id in 1..=1000u32 {
            tx.execute(
                "INSERT OR IGNORE INTO products VALUES (?1, ?2, ?3, 100)",
                params![id, format!("product-{id}"), 100 + i64::from(id)],
            )?;
        }
        tx.commit()?;

        let products = db
            .prepare("SELECT id, name, price_cents, stock FROM products ORDER BY id")?
            .query_map([], |row| {
                Ok(Product {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    price_cents: row.get(2)?,
                    stock: row.get(3)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Self { db, products })
    }

    fn index_of(&self, id: u32) -> Result<usize, Status> {
        self.products
            .binary_search_by_key(&id, |p| p.id)
            .map_err(|_| Status::not_found(format!("product {id} not found")))
    }

    // limit = 0 means "everything"
    fn list(&self, limit: u32) -> ListProductsResponse {
        let take = if limit == 0 { usize::MAX } else { limit as usize };
        ListProductsResponse {
            products: self.products.iter().take(take).cloned().collect(),
        }
    }
}

#[derive(Clone)]
struct App {
    store: Arc<Mutex<Store>>,
    updates: broadcast::Sender<StockUpdate>,
}

impl App {
    // SQLite calls here are tiny, so blocking briefly is acceptable for a demo
    fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().expect("store lock poisoned")
    }
}

impl App {
    fn reserve_stock(&self, request: ReserveRequest) -> Result<ReserveResponse, Status> {
        let ReserveRequest { product_id, quantity } = request;
        if quantity == 0 {
            return Err(Status::invalid_argument("quantity must be positive"));
        }
        let mut store = self.store();
        let index = store.index_of(product_id)?;
        let product = &store.products[index];
        let unit_price_cents = product.price_cents;
        let remaining = product
            .stock
            .checked_sub(quantity)
            .ok_or_else(|| Status::failed_precondition("not enough stock"))?;
        store
            .db
            .execute(
                "UPDATE products SET stock = ?1 WHERE id = ?2",
                params![remaining, product_id],
            )
            .map_err(|e| Status::internal(e.to_string()))?;
        store.products[index].stock = remaining;
        // Sending fails only when nobody is watching
        let _ = self.updates.send(StockUpdate { product_id, stock: remaining });
        Ok(ReserveResponse { remaining, unit_price_cents })
    }

    fn watch(
        &self,
        product_id: u32,
    ) -> Result<impl Stream<Item = StockUpdate> + Send + 'static + use<>, Status> {
        // Subscribe under the lock so no update can slip between snapshot and stream
        let store = self.store();
        let stock = store.products[store.index_of(product_id)?].stock;
        let rest = BroadcastStream::new(self.updates.subscribe())
            .filter_map(move |u| u.ok().filter(|u| u.product_id == product_id));
        Ok(tokio_stream::once(StockUpdate { product_id, stock }).chain(rest))
    }
}

fn log(method: &str, request_id: Option<&str>) {
    println!("{method} request_id={}", request_id.unwrap_or("-"));
}

fn grpc_id<T>(request: &Request<T>) -> Option<&str> {
    request.metadata().get("x-request-id")?.to_str().ok()
}

#[tonic::async_trait]
impl Inventory for App {
    type WatchStockStream = Pin<Box<dyn Stream<Item = Result<StockUpdate, Status>> + Send>>;

    async fn list_products(
        &self,
        request: Request<ListProductsRequest>,
    ) -> Result<Response<ListProductsResponse>, Status> {
        // Not logged: the benchmark calls this thousands of times
        Ok(Response::new(self.store().list(request.into_inner().limit)))
    }

    async fn reserve(
        &self,
        request: Request<ReserveRequest>,
    ) -> Result<Response<ReserveResponse>, Status> {
        log("gRPC Reserve", grpc_id(&request));
        let delay = request
            .metadata()
            .get("x-demo-delay-ms")
            .and_then(|v| v.to_str().ok()?.parse::<u64>().ok());
        if let Some(ms) = delay {
            // tonic drops this future when the caller's deadline expires
            tokio::time::sleep(Duration::from_millis(ms.min(10_000))).await;
        }
        self.reserve_stock(request.into_inner()).map(Response::new)
    }

    async fn watch_stock(
        &self,
        request: Request<WatchStockRequest>,
    ) -> Result<Response<Self::WatchStockStream>, Status> {
        log("gRPC WatchStock", grpc_id(&request));
        let stream = self.watch(request.into_inner().product_id)?;
        Ok(Response::new(Box::pin(stream.map(Ok))))
    }
}

fn header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name)?.to_str().ok()
}

fn http_error(status: Status) -> HttpResponse {
    let (http, code) = match status.code() {
        tonic::Code::InvalidArgument => (StatusCode::BAD_REQUEST, "INVALID_ARGUMENT"),
        tonic::Code::NotFound => (StatusCode::NOT_FOUND, "NOT_FOUND"),
        tonic::Code::FailedPrecondition => (StatusCode::CONFLICT, "FAILED_PRECONDITION"),
        tonic::Code::DeadlineExceeded => (StatusCode::GATEWAY_TIMEOUT, "DEADLINE_EXCEEDED"),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL"),
    };
    let body = serde_json::json!({ "code": code, "detail": status.message() });
    (http, Json(body)).into_response()
}

async fn reserve_json(
    State(app): State<App>,
    headers: HeaderMap,
    Json(request): Json<ReserveRequest>,
) -> HttpResponse {
    log("JSON Reserve", header(&headers, "x-request-id"));
    let number = |name| header(&headers, name).and_then(|v| v.parse::<u64>().ok());
    // JSON has no built-in deadline, so the budget travels in a custom header
    let delay = number("x-demo-delay-ms").unwrap_or(0).min(10_000);
    let budget = number("x-timeout-ms").unwrap_or(u64::MAX);
    tokio::time::sleep(Duration::from_millis(delay.min(budget))).await;
    if delay >= budget {
        return http_error(Status::deadline_exceeded("deadline exceeded"));
    }
    match app.reserve_stock(request) {
        Ok(reply) => Json(reply).into_response(),
        Err(status) => http_error(status),
    }
}

async fn watch_json(
    State(app): State<App>,
    Path(product_id): Path<u32>,
    headers: HeaderMap,
) -> HttpResponse {
    log("JSON WatchStock", header(&headers, "x-request-id"));
    match app.watch(product_id) {
        Ok(stream) => {
            Sse::new(stream.map(|u| Event::default().json_data(u))).into_response()
        }
        Err(status) => http_error(status),
    }
}

#[derive(serde::Deserialize)]
struct ListQuery {
    #[serde(default)]
    limit: u32,
}

// JSON twin of ListProducts
async fn list_json(
    State(app): State<App>,
    Query(query): Query<ListQuery>,
) -> Json<ListProductsResponse> {
    Json(app.store().list(query.limit))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let app = App {
        store: Arc::new(Mutex::new(Store::open("inventory.db")?)),
        updates: broadcast::channel(64).0,
    };

    let router = Router::new()
        .route("/products", get(list_json))
        .route("/products/{id}/watch", get(watch_json))
        .route("/reserve", post(reserve_json))
        .with_state(app.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8081").await?;
    let address = "127.0.0.1:50051".parse()?;
    println!("inventory: gRPC on :50051, JSON on :8081");

    let grpc = async {
        Server::builder()
            .add_service(InventoryServer::new(app))
            .serve(address)
            .await
            .map_err(Box::<dyn Error>::from)
    };
    let json = async { axum::serve(listener, router).await.map_err(Box::<dyn Error>::from) };
    tokio::try_join!(grpc, json)?;
    Ok(())
}
