// Tool về số liệu, monitoring và testing
// Compile: typst compile devops-metrics-tools.typ

#set document(title: "DevOps metrics tools")
#set page(paper: "a4", margin: (x: 2.2cm, y: 2.2cm), numbering: "1")
#set text(size: 10.5pt, lang: "vi")
#set par(justify: true, leading: 0.68em)
#set heading(numbering: "1.1")

// Header: chỉ black/gray, phân cấp bằng size, bold, indentation
#show heading.where(level: 1): it => {
  pagebreak(weak: true)
  block(below: 1.2em, text(size: 18pt, weight: "bold", it))
}
#show heading.where(level: 2): it => block(above: 1.4em, below: 0.8em, text(size: 13pt, weight: "bold", it))
#show heading.where(level: 3): it => block(above: 1.1em, below: 0.6em, inset: (left: 0.8em), text(size: 11pt, weight: "bold", fill: luma(50), it))

#show raw.where(block: true): it => block(width: 100%, fill: luma(246), inset: 8pt, radius: 2pt, it)

#let callout(title, body) = block(
  width: 100%, breakable: false, inset: (left: 10pt, y: 6pt, right: 6pt),
  stroke: (left: 2pt + luma(90)), fill: luma(244),
)[*#title* \ #body]
#let warn(body) = callout("Warning / Caveat", body)
#let key(body) = callout("Key idea", body)

#set table(stroke: 0.5pt + luma(150), inset: 6pt, fill: (_, y) => if y == 0 { luma(230) })
#show table: set par(justify: false)

// Figure helpers: color chỉ dùng trong figure
#let blue-f = rgb("#dbeafe")
#let green-f = rgb("#dcfce7")
#let orange-f = rgb("#ffedd5")
#let red-f = rgb("#fee2e2")
#let node(body, c: blue-f) = box(fill: c, stroke: 0.7pt + c.darken(45%), radius: 3pt, inset: 7pt, align(center, body))
#let arrow(label: none) = box(inset: (x: 3pt), align(center)[#if label != none [#text(size: 8pt, label) \ ]#sym.arrow.r])
#let flow(..items) = align(center, grid(columns: items.pos().len(), column-gutter: 2pt, align: horizon + center, ..items.pos()))

#block(width: 100%, inset: 16pt, fill: luma(240), stroke: (left: 4pt + black))[
  #text(size: 22pt, weight: "bold")[DevOps: Metrics, Analytics và Testing Tools]
  #v(2pt)
  #text(size: 12pt)[Thống kê nền tảng, column-oriented DB, Prometheus, Grafana, log, trace, Postman và k6.]
]

#v(6pt)
#outline(depth: 2, indent: auto)

= Bức tranh chung

== Mỗi tool trả lời câu hỏi nào
#table(columns: (auto, 1.4fr, 1fr),
  [*Loại*], [*Câu hỏi*], [*Tool*],
  [Metrics], [Hệ thống đang khỏe không, xu hướng ra sao.], [Prometheus.],
  [Logs], [Chuyện gì đã xảy ra.], [Loki, Elasticsearch, OpenSearch.],
  [Traces], [Request chậm ở đâu.], [Tempo, Jaeger.],
  [Analytics], [Phân tích hàng tỷ event.], [ClickHouse, BigQuery, DuckDB.],
  [Visualization], [Nhìn và alert.], [Grafana.],
  [API testing], [API có đúng contract không.], [Postman, Bruno, `curl`.],
  [Load testing], [Chịu được bao nhiêu load.], [k6, Locust, Gatling.],
)

#figure(grid(columns: 1, row-gutter: 8pt,
  flow(node[App], arrow(label: "OTel"), node(c: orange-f)[Collector], arrow(), node(c: green-f)[Metrics, Logs, Traces], arrow(), node[Grafana]),
  flow(node[App], arrow(label: "event"), node(c: orange-f)[Kafka], arrow(), node(c: green-f)[Column DB], arrow(), node[BI, dashboard]),
  flow(node(c: red-f)[Postman, k6], arrow(label: "request"), node[App])),
  caption: [Telemetry pipeline, analytics pipeline và testing.])

= Thống kê nền tảng

== Loại số liệu
- *Counter*: chỉ tăng (reset khi restart), ví dụ tổng request. Quan tâm đến rate.
- *Gauge*: tăng giảm, ví dụ memory, queue depth.
- *Histogram*: phân bố theo bucket, ví dụ latency.

== Mean, percentile, variance
```python
def percentile(values, p):          # nearest-rank
    s = sorted(values)
    k = max(0, math.ceil(p / 100 * len(s)) - 1)
    return s[k]

lat = [20] * 98 + [900, 1200]       # ms
mean(lat)               # 40.6, không mô tả ai cả
percentile(lat, 50)     # 20
percentile(lat, 99)     # 900
```

#warn[Không average percentile giữa các instance. Số sample quá ít thì p99 rất nhiễu. Average che mất tail, max thì quá nhạy với một outlier.]

== Sampling và so sánh
- *Sampling*: giữ một phần data để giảm cost, phải nhân lại đúng tỷ lệ khi ước lượng.
- *Baseline*: so với cùng giờ tuần trước, vì traffic có chu kỳ.
- *Simpson’s paradox*: xu hướng tổng có thể ngược với từng nhóm, hãy tách theo route, region, version.
- Correlation không chứng minh causation.

= Column-oriented database

== Row và column
Thường gọi là *columnar* hay column-oriented (đôi khi là column-major). Giá trị của cùng một column được lưu liền nhau.

#figure(align(center, stack(dir: ltr, spacing: 30pt,
  stack(spacing: 3pt, text(size: 8pt)[Row-oriented], node[t1, api, 200], node[t2, api, 500], node[t3, web, 200]),
  stack(spacing: 3pt, text(size: 8pt)[Column-oriented], node(c: green-f)[t1, t2, t3], node(c: orange-f)[api, api, web], node(c: red-f)[200, 500, 200]))),
  caption: [Query chỉ cần status sẽ không phải đọc các column khác.])

#table(columns: (auto, 1fr, 1fr),
  [], [*Row store*], [*Column store*],
  [Hợp với], [OLTP, đọc ghi theo key.], [OLAP, aggregate nhiều row.],
  [Update], [Rẻ.], [Đắt.],
  [Compression], [Vừa.], [Rất tốt.],
  [Ví dụ], [PostgreSQL, MySQL.], [ClickHouse, BigQuery, Snowflake, DuckDB.],
)

#warn[Cassandra và HBase là *wide-column store*, không phải columnar analytics database. Tên giống nhau nhưng mục đích khác.]

== Vì sao nhanh
- *Projection*: chỉ đọc column cần dùng.
- *Encoding*: dictionary, run-length, delta.
- *Data skipping*: lưu min và max theo block.
- *Vectorized execution*: xử lý theo batch.

```python
def rle(column):                    # column đã sort thì rất hiệu quả
    out = []
    for v in column:
        if out and out[-1][0] == v:
            out[-1][1] += 1
        else:
            out.append([v, 1])
    return out

def scan(blocks, lo, hi):
    for b in blocks:
        if b.max < lo or b.min > hi:
            continue                # skip cả block, không đọc disk
        yield from (x for x in b.decode() if lo <= x <= hi)
```

== ClickHouse
```sql
CREATE TABLE http_events
(
    ts       DateTime64(3),
    service  LowCardinality(String),
    route    LowCardinality(String),
    status   UInt16,
    ms       Float32,
    user_id  UInt64
)
ENGINE = MergeTree
PARTITION BY toYYYYMM(ts)
ORDER BY (service, route, ts)
TTL toDateTime(ts) + INTERVAL 90 DAY;

SELECT toStartOfMinute(ts) AS minute,
       count() AS requests,
       countIf(status >= 500) / count() AS error_ratio,
       quantileTDigest(0.99)(ms) AS p99
FROM http_events
WHERE service = 'api' AND ts > now() - INTERVAL 1 HOUR
GROUP BY minute
ORDER BY minute;
```

- `ORDER BY` quyết định layout và *sparse primary index*. Chọn theo filter hay dùng. Primary key *không* đảm bảo unique.
- `PARTITION BY` chủ yếu để quản lý data (drop theo tháng), không chia quá nhỏ.
- *Materialized view* tính sẵn aggregate khi insert.

```python
BATCH, MAX_WAIT = 10_000, 1.0

def sink(consumer):                       # Kafka to ClickHouse
    while True:
        msgs = consumer.consume(BATCH, timeout=MAX_WAIT)
        if not msgs:
            continue
        rows = [parse(m) for m in msgs]   # bản thật cần check error, DLQ
        ch.insert("http_events", rows)    # insert theo batch lớn
        consumer.commit()                 # at-least-once, có thể trùng
```

#warn[Insert từng row tạo quá nhiều part và lỗi "too many parts". Tránh `UPDATE` và `DELETE` thường xuyên. `ReplacingMergeTree` chỉ dedup khi merge ở background, không đảm bảo tại thời điểm query. Join bảng lớn cần cẩn thận về memory.]

== DuckDB, Parquet và warehouse
*DuckDB* là analytical database chạy trong process, rất tiện để phân tích file local. *Parquet* là file format columnar. *Warehouse* managed (BigQuery, Snowflake, Redshift) giảm vận hành, tính tiền theo compute hoặc data scan.

```python
import duckdb

duckdb.sql("""
    SELECT route, count(*) AS n, quantile_cont(ms, 0.99) AS p99
    FROM 'logs/*.parquet'
    WHERE status >= 500
    GROUP BY route ORDER BY n DESC LIMIT 10
""").show()
```

= Prometheus

== Model
Prometheus *pull* (scrape) metric qua HTTP theo chu kỳ, lưu vào time series database. Mỗi series được xác định bởi tên metric và tập label.

```text
# HELP http_requests_total Total requests.
# TYPE http_requests_total counter
http_requests_total{route="/users/{id}",status="200"} 10234
```

#figure(flow(node[Target: /metrics], arrow(label: "scrape"), node(c: orange-f)[Prometheus TSDB], arrow(label: "rule"), node(c: red-f)[Alertmanager], arrow(), node[Slack, pager]),
  caption: [Đường đi của metric và alert.])

Short-lived batch job có thể dùng Pushgateway. Không dùng Pushgateway để thay pull cho service bình thường.

== Cấu hình
```yaml
global:
  scrape_interval: 15s
rule_files: ["rules.yml"]
alerting:
  alertmanagers:
    - static_configs: [{ targets: ["alertmanager:9093"] }]
scrape_configs:
  - job_name: api
    static_configs: [{ targets: ["api:8000"] }]
  - job_name: node
    static_configs: [{ targets: ["node-exporter:9100"] }]
```

Trong Kubernetes dùng service discovery, thường qua Prometheus Operator. *Exporter* đưa metric của hệ khác ra (node, PostgreSQL, Redis, Kafka).

== Instrument
```python
from prometheus_client import Counter, Histogram, start_http_server

ORDERS = Counter("orders_total", "Orders", ["result"])
DURATION = Histogram("order_seconds", "Order latency",
                     buckets=(.01, .025, .05, .1, .25, .5, 1, 2.5, 5))

start_http_server(8000)                  # mở /metrics

def place(order):
    with DURATION.time():                # đo cả khi exception
        try:
            process(order)
            ORDERS.labels("ok").inc()
        except Exception:
            ORDERS.labels("error").inc()
            raise
```

Đặt bucket quanh ngưỡng SLO. *Native histogram* tự chia bucket, độ phân giải tốt hơn, cần kiểm tra library và config.

== PromQL
```text
# instant vector có filter
http_requests_total{job="api", status=~"5.."}

# rate mỗi giây trong 5 phút, xử lý được counter reset
sum by (route) (rate(http_requests_total[5m]))

# tổng số tăng trong 1 giờ
increase(orders_total[1h])

# p95 từ classic histogram
histogram_quantile(0.95,
  sum by (le) (rate(order_seconds_bucket[5m])))

# memory còn lại (%)
100 * node_memory_MemAvailable_bytes / node_memory_MemTotal_bytes
```

#warn[Dùng `rate` *trước* rồi mới `sum`. Range nên ít nhất khoảng 4 lần scrape interval. `irate` rất nhiễu, không hợp cho alert. Ratio khi không có traffic cho kết quả rỗng hoặc NaN.]

== Recording và alerting rule
```yaml
groups:
  - name: api
    rules:
      - record: job:http_error_ratio:rate5m
        expr: |
          sum by (job) (rate(http_requests_total{status=~"5.."}[5m]))
          / sum by (job) (rate(http_requests_total[5m]))
      - alert: HighErrorRatio
        expr: job:http_error_ratio:rate5m > 0.02
        for: 10m
        labels: { severity: page }
        annotations:
          summary: "Error ratio cao ở {{ $labels.job }}"
          runbook: https://wiki.example.com/runbooks/error-ratio
      - alert: TargetDown
        expr: up == 0
        for: 5m
```

Alertmanager lo *grouping*, *inhibition*, *silence* và routing.

== Giới hạn
- *Cardinality* là số series, bằng tích số giá trị của các label. 100 route, 10 status, 50 instance đã là tới 50.000 series.
- Local storage không phải long-term, replicated. Cần lâu dài hoặc global view thì dùng Thanos, Mimir hoặc tương tự.
- Không dùng cho billing cần chính xác tuyệt đối.
- Monitor chính Prometheus, và có *dead man’s switch* để biết khi alerting chết.

= Grafana, logs và traces

== Grafana
Grafana query nhiều data source và vẽ dashboard. Dashboard tốt đi từ trên xuống: SLO và triệu chứng, rồi service, rồi resource. Ghi đơn vị, đánh dấu deploy, dùng variable cho environment. Quản lý dashboard bằng code (provisioning).

#warn[Quá nhiều panel làm người xem không biết nhìn đâu. Axis bị cắt hoặc hai trục khác scale dễ gây hiểu sai. Average theo window lớn làm mất spike.]

== Logs
```python
log.info(json.dumps({
    "event": "payment_failed", "order_id": order.id,
    "reason": err.code, "trace_id": current_trace_id(),
}))   # không ghi token, password, PII không cần thiết
```

*Elasticsearch* và *OpenSearch* index nội dung, search mạnh nhưng tốn resource. *Loki* chủ yếu index label, rẻ hơn, query nội dung bằng cách scan.

```text
{app="api"} | json | event="payment_failed" | reason!="insufficient_funds"
```

== OpenTelemetry và tracing
*OpenTelemetry* là chuẩn vendor-neutral để tạo và gửi telemetry. *Trace* gồm nhiều *span* có quan hệ cha con.

```python
tracer = trace.get_tracer(__name__)

def checkout(order):
    with tracer.start_as_current_span("checkout") as span:
        span.set_attribute("order.items", len(order.items))
        reserve_stock(order)      # span con nếu được instrument
        charge(order)
```

*Head sampling* quyết định từ đầu, rẻ. *Tail sampling* quyết định sau khi thấy cả trace, giữ được request lỗi và chậm nhưng cần buffer.

= API testing

== curl
```bash
curl -sS -X POST https://api.example.com/orders \
  -H "Authorization: Bearer $TOKEN" \
  -H "Idempotency-Key: 7f1c" \
  -H "Content-Type: application/json" \
  -d '{"sku":"A1","qty":2}' -i

curl -o /dev/null -sS https://api.example.com/healthz \
  -w "dns=%{time_namelookup} tls=%{time_appconnect} total=%{time_total}\n"
```

== Postman
#table(columns: (auto, 1fr),
  [*Khái niệm*], [*Ý nghĩa*],
  [Collection], [Nhóm request có folder và script.],
  [Environment], [Biến theo môi trường, ví dụ base URL.],
  [Pre-request script], [Chạy trước request.],
  [Post-response script], [Assert kết quả.],
  [Runner, CLI], [Chạy cả collection, dùng trong CI.],
  [Mock server, monitor], [Giả lập API, chạy kiểm tra định kỳ.],
)

```javascript
// Script của Postman chạy bằng JavaScript
pm.test("status 201", () => pm.response.to.have.status(201));
const body = pm.response.json();
pm.test("có id", () => pm.expect(body.id).to.be.a("string"));
pm.environment.set("orderId", body.id);
```

```bash
postman collection run ./orders.collection.json -e staging.environment.json
newman run orders.collection.json -e staging.environment.json
```

Cú pháp CLI và format collection thay đổi theo version, hãy kiểm tra `--help`. *Newman* chạy collection format cũ (v2), hãy xác nhận nó hỗ trợ format bạn đang dùng.

#warn[Từ tháng 3/2026, Free plan của Postman chỉ cho một user, cộng tác team cần plan trả phí. Không lưu secret trong collection hoặc biến được sync, hãy dùng vault hoặc secret của CI.]

Alternative: *Bruno* (lưu file trong Git), *Insomnia*, *Hoppscotch*, file `.http` trong IDE, `grpcurl` cho gRPC.

== Test tự động trong code
```python
def test_create_order_is_idempotent(client):
    headers = {"Idempotency-Key": "k-1"}
    a = client.post("/orders", json={"sku": "A1", "qty": 1}, headers=headers)
    b = client.post("/orders", json={"sku": "A1", "qty": 1}, headers=headers)
    assert a.status_code == 201
    assert b.json()["id"] == a.json()["id"]     # không tạo order thứ hai
```

*Contract testing* (OpenAPI với Schemathesis, hoặc Pact) kiểm tra client và server khớp nhau mà không cần dựng toàn bộ hệ thống.

= Load testing

== Loại test
#table(columns: (auto, 1fr),
  [*Loại*], [*Mục đích*],
  [Smoke], [Script và hệ thống chạy được với load nhỏ.],
  [Load], [Đạt SLO ở traffic dự kiến.],
  [Stress], [Tìm điểm gãy và cách gãy.],
  [Spike], [Phản ứng khi load tăng đột ngột.],
  [Soak], [Leak và suy giảm khi chạy lâu.],
)

== k6
```javascript
// k6 dùng JavaScript hoặc TypeScript
import http from "k6/http";
import { check } from "k6";

export const options = {
  scenarios: {
    api: {
      executor: "constant-arrival-rate",   // open model
      rate: 200, timeUnit: "1s", duration: "10m",
      preAllocatedVUs: 100, maxVUs: 500,
    },
  },
  thresholds: {
    http_req_failed: ["rate<0.01"],
    http_req_duration: ["p(95)<300", "p(99)<800"],
  },
};

export default function () {
  const res = http.get("https://staging.example.com/orders");
  check(res, { "status 200": (r) => r.status === 200 });
}
```

== Locust
```python
from locust import HttpUser, task, between

class Shopper(HttpUser):
    wait_time = between(1, 3)        # closed model: user chờ rồi mới gửi

    @task(10)
    def browse(self):
        self.client.get("/products")

    @task(1)
    def buy(self):
        self.client.post("/orders", json={"sku": "A1", "qty": 1})
```

*wrk2*, *vegeta* (HTTP), *ghz* (gRPC), *pgbench* (PostgreSQL) hợp cho test hẹp.

#warn[Kiểm tra `dropped_iterations` và CPU của load generator, nếu không bạn đang đo chính máy test. Chỉ load test hệ thống bạn được phép. Stub API bên thứ ba và payment.]

= Profiling
Metric cho biết *có* chậm, profiler cho biết *code nào*. *Flame graph* vẽ độ rộng theo số sample.

```bash
py-spy record -o flame.svg --pid 1234        # Python, không cần restart
```

Database: `EXPLAIN (ANALYZE, BUFFERS)` trong PostgreSQL chạy query thật, cẩn thận với câu ghi.

= Chọn tool và checklist

== Bảng chọn nhanh
#table(columns: (1.3fr, 1fr),
  [*Nhu cầu*], [*Bắt đầu với*],
  [Monitor service và infrastructure.], [Prometheus, Grafana.],
  [Phân tích event high-cardinality.], [ClickHouse.],
  [Phân tích file local.], [DuckDB.],
  [Full-text search trên log.], [OpenSearch.],
  [Khám phá và chia sẻ API.], [Postman hoặc Bruno.],
  [Load test trong CI.], [k6.],
)

== Checklist
+ Mỗi service có golden signals và SLO.
+ Label không có cardinality không giới hạn.
+ Mỗi page alert có runbook và cần hành động.
+ Retention và cost được tính trước.
+ PII và secret không lọt vào telemetry.
+ API test chạy trong CI, load test có threshold.
