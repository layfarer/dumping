#include <grpcpp/grpcpp.h>
#include <httplib.h>
#include <sqlite3.h>

#include <nlohmann/json.hpp>

#include <initializer_list>
#include <iostream>
#include <memory>
#include <mutex>
#include <stdexcept>
#include <string>
#include <thread>

#include "shop.grpc.pb.h"

namespace shopv1 = shop::v1;
using grpc::ServerContext;
using grpc::Status;
using grpc::StatusCode;
using nlohmann::json;

// RAII wrapper around a prepared statement
using Statement = std::unique_ptr<sqlite3_stmt, decltype(&sqlite3_finalize)>;

class OrderService final : public shopv1::Order::Service {
public:
  OrderService(sqlite3 *db, std::shared_ptr<grpc::Channel> channel)
      : db_(db), inventory_(shopv1::Inventory::NewStub(channel)) {}

  Status CreateOrder(ServerContext *context,
                     const shopv1::CreateOrderRequest *request,
                     shopv1::OrderReply *reply) override {
    Log("CreateOrder", *context);

    // Inherits the caller's deadline and cancellation
    auto client = grpc::ClientContext::FromServerContext(*context);
    // Custom metadata must be forwarded by hand
    for (const char *key : {"x-request-id", "x-demo-delay-ms"}) {
      auto it = context->client_metadata().find(key);
      if (it != context->client_metadata().end()) {
        client->AddMetadata(key,
                            std::string(it->second.data(), it->second.size()));
      }
    }

    shopv1::ReserveRequest reserve;
    reserve.set_product_id(request->product_id());
    reserve.set_quantity(request->quantity());
    shopv1::ReserveResponse reserved;
    Status status = inventory_->Reserve(client.get(), reserve, &reserved);
    if (!status.ok())
      return status;

    return SaveOrder(request->product_id(), request->quantity(),
                     reserved.unit_price_cents(), reply);
  }

  Status Catalog(ServerContext *context,
                 const shopv1::ListProductsRequest *request,
                 shopv1::ListProductsResponse *reply) override {
    auto client = grpc::ClientContext::FromServerContext(*context);
    return inventory_->ListProducts(client.get(), *request, reply);
  }

  Status GetOrder(ServerContext *context,
                  const shopv1::GetOrderRequest *request,
                  shopv1::OrderReply *reply) override {
    Log("GetOrder", *context);
    return LoadOrder(request->order_id(), reply);
  }

  Status SaveOrder(uint32_t product_id, uint32_t quantity, int64_t unit_price,
                   shopv1::OrderReply *reply) {
    const sqlite3_int64 total = unit_price * quantity;

    std::lock_guard lock(mutex_);
    Statement insert = Prepare("INSERT INTO orders (product_id, quantity, "
                               "total_cents) VALUES (?1, ?2, ?3)");
    if (!insert)
      return DbError();
    sqlite3_bind_int64(insert.get(), 1, product_id);
    sqlite3_bind_int64(insert.get(), 2, quantity);
    sqlite3_bind_int64(insert.get(), 3, total);
    if (sqlite3_step(insert.get()) != SQLITE_DONE)
      return DbError();

    reply->set_order_id(sqlite3_last_insert_rowid(db_));
    reply->set_product_id(product_id);
    reply->set_quantity(quantity);
    reply->set_total_cents(total);
    return Status::OK;
  }

  Status LoadOrder(uint64_t order_id, shopv1::OrderReply *reply) {
    std::lock_guard lock(mutex_);
    Statement select = Prepare(
        "SELECT product_id, quantity, total_cents FROM orders WHERE id = ?1");
    if (!select)
      return DbError();
    sqlite3_bind_int64(select.get(), 1, order_id);

    const int result = sqlite3_step(select.get());
    if (result == SQLITE_DONE)
      return {StatusCode::NOT_FOUND, "order not found"};
    if (result != SQLITE_ROW)
      return DbError();

    reply->set_order_id(order_id);
    reply->set_product_id(sqlite3_column_int64(select.get(), 0));
    reply->set_quantity(sqlite3_column_int64(select.get(), 1));
    reply->set_total_cents(sqlite3_column_int64(select.get(), 2));
    return Status::OK;
  }

private:
  static void Log(const char *method, const ServerContext &context) {
    auto it = context.client_metadata().find("x-request-id");
    std::string id = "-";
    if (it != context.client_metadata().end()) {
      id.assign(it->second.data(), it->second.size());
    }
    std::cout << method << " request_id=" << id << std::endl;
  }

  Statement Prepare(const char *sql) {
    sqlite3_stmt *raw = nullptr;
    sqlite3_prepare_v2(db_, sql, -1, &raw, nullptr);
    return {raw, &sqlite3_finalize};
  }

  Status DbError() { return {StatusCode::INTERNAL, sqlite3_errmsg(db_)}; }

  sqlite3 *db_;
  std::mutex mutex_;
  std::unique_ptr<shopv1::Inventory::Stub> inventory_;
};

// ---- JSON mode: same logic, HTTP/1.1 + JSON instead of gRPC ----

// One keep-alive connection to inventory per server thread
httplib::Client &Inventory() {
  thread_local httplib::Client client("127.0.0.1", 8081);
  thread_local const bool ready = [] {
    client.set_keep_alive(true);
    client.set_tcp_nodelay(true);
    client.set_read_timeout(1, 0);
    return true;
  }();
  (void)ready;
  return client;
}

httplib::Headers Forward(const httplib::Request &request) {
  httplib::Headers headers;
  for (const char *key : {"x-request-id", "x-demo-delay-ms", "x-timeout-ms"}) {
    if (request.has_header(key))
      headers.emplace(key, request.get_header_value(key));
  }
  return headers;
}

void Send(httplib::Response &response, const json &body, int status = 200) {
  response.status = status;
  response.set_content(body.dump(), "application/json");
}

// Relays an inventory failure to the gateway
bool Failed(const httplib::Result &result, httplib::Response &response) {
  if (!result) {
    Send(response,
         {{"code", "UNAVAILABLE"}, {"detail", "inventory unreachable"}}, 503);
    return true;
  }
  if (result->status != 200) {
    response.status = result->status;
    response.set_content(result->body, "application/json");
    return true;
  }
  return false;
}

void SendOrder(httplib::Response &response, const Status &status,
               const shopv1::OrderReply &order) {
  if (!status.ok()) {
    const bool missing = status.error_code() == StatusCode::NOT_FOUND;
    Send(response,
         {{"code", missing ? "NOT_FOUND" : "INTERNAL"},
          {"detail", status.error_message()}},
         missing ? 404 : 500);
    return;
  }
  Send(response, {{"order_id", order.order_id()},
                  {"product_id", order.product_id()},
                  {"quantity", order.quantity()},
                  {"total_cents", order.total_cents()}});
}

void RegisterJson(httplib::Server &server, OrderService &service) {
  server.Post("/orders", [&](const httplib::Request &request,
                             httplib::Response &response) {
    std::cout << "JSON CreateOrder request_id="
              << request.get_header_value("x-request-id") << std::endl;
    const json body = json::parse(request.body);
    auto result = Inventory().Post("/reserve", Forward(request), request.body,
                                   "application/json");
    if (Failed(result, response))
      return;
    shopv1::OrderReply order;
    const Status status = service.SaveOrder(
        body.at("product_id"), body.at("quantity"),
        json::parse(result->body).at("unit_price_cents"), &order);
    SendOrder(response, status, order);
  });
  server.Get(R"(/orders/(\d+))", [&](const httplib::Request &request,
                                     httplib::Response &response) {
    shopv1::OrderReply order;
    const Status status =
        service.LoadOrder(std::stoull(request.matches[1].str()), &order);
    SendOrder(response, status, order);
  });
  server.Get("/catalog", [](const httplib::Request &request,
                            httplib::Response &response) {
    auto result =
        Inventory().Get("/products?limit=" + request.get_param_value("limit"),
                        Forward(request));
    if (Failed(result, response))
      return;
    // Decode and encode again, just like the gRPC hop does
    Send(response, json::parse(result->body));
  });
}

int main() {
  sqlite3 *raw = nullptr;
  const int opened = sqlite3_open("order.db", &raw);
  std::unique_ptr<sqlite3, decltype(&sqlite3_close)> db(raw, &sqlite3_close);
  const char *schema =
      "CREATE TABLE IF NOT EXISTS orders (id INTEGER PRIMARY KEY,"
      " product_id INTEGER, quantity INTEGER, total_cents INTEGER)";
  if (opened != SQLITE_OK ||
      sqlite3_exec(db.get(), schema, nullptr, nullptr, nullptr) != SQLITE_OK) {
    std::cerr << "cannot open order.db" << std::endl;
    return 1;
  }

  OrderService service(db.get(),
                       grpc::CreateChannel("127.0.0.1:50051",
                                           grpc::InsecureChannelCredentials()));
  grpc::ServerBuilder builder;
  builder.AddListeningPort("127.0.0.1:50052",
                           grpc::InsecureServerCredentials());
  builder.RegisterService(&service);
  auto server = builder.BuildAndStart();
  if (!server)
    return 1;
  httplib::Server http;
  // Each keep-alive connection occupies one worker thread
  http.new_task_queue = [] { return new httplib::ThreadPool(128); };
  http.set_tcp_nodelay(true);
  http.set_keep_alive_max_count(10'000'000);
  http.set_keep_alive_timeout(30);
  RegisterJson(http, service);
  if (!http.bind_to_port("127.0.0.1", 8082))
    return 1;
  std::thread json_thread([&] { http.listen_after_bind(); });

  std::cout << "order: gRPC on :50052, JSON on :8082" << std::endl;
  server->Wait();
  http.stop();
  json_thread.join();
}
