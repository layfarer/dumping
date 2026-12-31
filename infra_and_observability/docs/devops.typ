// DevOps từ nền tảng đến production
// Compile: typst compile devops.typ

#set document(title: "DevOps")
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
  #text(size: 22pt, weight: "bold")[DevOps]
  #v(2pt)
  #text(size: 12pt)[Linux, Docker, Kubernetes, Nginx, Redis, Kafka, CI/CD, IaC, observability, security và incident response.]
]

#v(6pt)
Thông tin version được ghi theo thời điểm cuối 2026: Kubernetes 1.38 và Kafka 4.4 là các minor release mới.

#outline(depth: 2, indent: auto)

= Nền tảng

== DevOps là gì
DevOps là cách làm việc giúp đưa thay đổi ra production *nhanh và an toàn*, trong đó team phát triển và vận hành cùng chịu trách nhiệm. Tool chỉ là phương tiện.

#table(columns: (auto, 1fr),
  [*DORA metric*], [*Ý nghĩa*],
  [Deployment frequency], [Deploy thường xuyên đến đâu.],
  [Lead time for changes], [Từ commit đến production mất bao lâu.],
  [Change failure rate], [Tỷ lệ deploy gây sự cố.],
  [Time to restore], [Khôi phục mất bao lâu.],
)

#figure(flow(node[Code], arrow(), node[Build, test], arrow(), node(c: orange-f)[Artifact], arrow(), node(c: green-f)[Deploy], arrow(), node(c: green-f)[Observe]),
  caption: [Vòng delivery. Kết quả observe quay lại thành thay đổi code.])

== Linux cần biết
- *Process* có PID, user, file descriptor, environment. Dừng bằng signal: `SIGTERM` (xin dừng, bắt được), `SIGKILL` (ép dừng, không bắt được).
- *Port* và *socket*: mỗi service listen trên một địa chỉ. `127.0.0.1` chỉ nhận từ local, `0.0.0.0` nhận mọi interface.
- *Permission*: user, group, other. Chạy service bằng non-root.
- *Exit code*: 0 là thành công. 137 thường là bị `SIGKILL` (hay gặp khi OOM), 143 là `SIGTERM`.

```bash
ps aux --sort=-%mem | head          # process tốn memory
ss -lntp                            # port đang listen
df -h && df -i                      # disk và inode
free -h                             # memory
journalctl -u nginx --since "1h ago"
dig api.example.com                 # DNS
curl -v https://api.example.com/healthz
```

== Network tối thiểu
DNS đổi tên thành IP (record `A`, `AAAA`, `CNAME`, TTL). *CIDR* mô tả dải địa chỉ, ví dụ `10.0.0.0/16`. *NAT* đổi địa chỉ khi đi ra ngoài. *Firewall* lọc theo port và nguồn. *Load balancer* chia traffic ở L4 hoặc L7.

= Docker và Container

== Container là gì
Container là process được cô lập, dùng chung kernel với host. *Namespace* giới hạn những gì process nhìn thấy (PID, network, mount, user). *cgroup* giới hạn tài nguyên được dùng.

#table(columns: (auto, 1fr, 1fr),
  [], [*Virtual machine*], [*Container*],
  [Kernel], [Riêng cho mỗi VM.], [Chung với host.],
  [Khởi động], [Chậm hơn.], [Rất nhanh.],
  [Isolation], [Mạnh.], [Yếu hơn.],
)

#warn[Container không phải security boundary tuyệt đối. Code không tin cậy cần sandbox mạnh hơn, ví dụ VM hoặc gVisor.]

== Image, layer, registry
*Image* là template read-only gồm nhiều *layer*. *Container* là image đang chạy, có thêm một writable layer. *Registry* lưu image. Tag như `latest` có thể trỏ sang image khác, *digest* (`sha256:...`) thì bất biến.

== Dockerfile production
```dockerfile
# Stage build: có compiler và cache
FROM python:3.13-slim AS build
WORKDIR /app
COPY requirements.txt .                 # copy trước để tận dụng layer cache
RUN pip wheel --no-cache-dir -r requirements.txt -w /wheels

# Stage runtime: chỉ giữ thứ cần để chạy
FROM python:3.13-slim
RUN useradd --system --uid 10001 app
WORKDIR /app
COPY --from=build /wheels /wheels
RUN pip install --no-cache-dir /wheels/* && rm -rf /wheels
COPY --chown=app:app src/ ./src/
USER 10001
EXPOSE 8000
ENTRYPOINT ["python", "-m", "src.main"]  # exec form: nhận được SIGTERM
```

```text
# .dockerignore
.git
.env
__pycache__
node_modules
```

- Thứ ít đổi đặt trên, thứ hay đổi đặt dưới.
- `ENTRYPOINT` là executable chính, `CMD` là argument mặc định.
- *Multi-stage build* giảm size và attack surface. Production nên pin base image bằng digest và cập nhật định kỳ.

#warn[Secret đã vào layer thì xóa ở layer sau vẫn còn trong image. Dùng build secret: `RUN --mount=type=secret,id=token ...`.]

== PID 1 và graceful shutdown
```python
stop = asyncio.Event()

async def main():
    loop = asyncio.get_running_loop()
    loop.add_signal_handler(signal.SIGTERM, stop.set)
    server = await start_server()
    await stop.wait()
    server.stop_accepting()                  # ngừng nhận request mới
    await server.drain(timeout=25)           # chờ request đang chạy
    await close_db_and_brokers()
```

#warn[Shell form (`CMD python app.py`) chạy qua `/bin/sh -c`, shell có thể không chuyển signal, và container bị `SIGKILL` sau thời gian chờ.]

== Volume và network
- *Named volume* do Docker quản lý, dùng cho data. *Bind mount* map thư mục của host, hợp cho dev. *tmpfs* nằm trong RAM.
- Writable layer mất khi xóa container.
- Trên user-defined bridge network, container gọi nhau bằng tên. `localhost` trong container là chính container đó.
- `-p 8080:8000` map port host 8080 vào port 8000 của container. Muốn chỉ mở local thì dùng `127.0.0.1:8080:8000`.

== Docker Compose
```yaml
services:
  api:
    build: .
    ports: ["127.0.0.1:8000:8000"]
    environment:
      DATABASE_URL: postgresql://app@db/app
      PGPASSWORD: ${DB_PASSWORD}
    depends_on:
      db: { condition: service_healthy }   # chờ healthy, không chỉ started
    restart: unless-stopped
  db:
    image: postgres:18
    environment:
      POSTGRES_USER: app
      POSTGRES_PASSWORD: ${DB_PASSWORD}
    volumes: ["pgdata:/var/lib/postgresql"]
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U app"]
      interval: 5s
      retries: 10
volumes:
  pgdata:
```

== Lệnh và debug
```bash
docker build -t api:1.4.2 .
docker run -d --name api --memory 512m --cpus 1 --read-only api:1.4.2
docker logs -f api
docker exec -it api sh
docker inspect api                 # exit code, OOMKilled, mount, network
docker stats
docker system df                   # xem disk trước khi prune
```

#warn[Không mount `/var/run/docker.sock` vào container tùy tiện, ai điều khiển được socket thì gần như có root trên host. Tránh `--privileged`. `docker system prune --volumes` có thể xóa data.]

= Kubernetes

== Declarative và reconciliation
Kubernetes là hệ orchestration. Bạn khai báo *desired state*, các *controller* liên tục so với *actual state* rồi sửa cho khớp.

```python
def reconcile(deployment):
    # level-triggered: luôn tính từ state hiện tại, không dựa vào event đã lỡ
    while True:
        want = deployment.spec.replicas
        have = list_pods(deployment.selector)
        if len(have) < want:
            create_pods(want - len(have))
        elif len(have) > want:
            delete_pods(len(have) - want)
        wait_for_change_or_resync()
```

== Architecture
#figure(grid(columns: 1, row-gutter: 8pt,
  flow(node[kubectl], arrow(), node(c: orange-f)[API server], arrow(), node(c: red-f)[etcd]),
  flow(node(c: orange-f)[Scheduler], node(c: orange-f)[Controller manager]),
  flow(node(c: green-f)[Node: kubelet], arrow(), node(c: green-f)[container runtime], arrow(), node[Pods])),
  caption: [Control plane và worker node. Mọi thành phần nói chuyện qua API server.])

- *etcd* là source of truth, dùng Raft, phải backup.
- *Scheduler* chọn node cho Pod. *kubelet* chạy Pod trên node.
- *CNI* lo Pod network, *CSI* lo storage, *CoreDNS* lo DNS.

== Object chính
#table(columns: (auto, 1fr),
  [*Object*], [*Vai trò*],
  [Pod], [Đơn vị nhỏ nhất, một hoặc vài container chung network và volume.],
  [ReplicaSet], [Giữ đủ số Pod. Thường do Deployment quản.],
  [Deployment], [App stateless, rolling update, rollback.],
  [StatefulSet], [Identity và volume ổn định cho từng Pod.],
  [DaemonSet], [Một Pod trên mỗi node (log agent).],
  [Job, CronJob], [Task chạy đến khi xong, theo lịch.],
  [Service], [Địa chỉ ổn định cho một nhóm Pod.],
  [ConfigMap, Secret], [Cấu hình và data nhạy cảm.],
  [Namespace], [Phạm vi tên, quota, RBAC. Không tự cô lập network.],
  [PV, PVC, StorageClass], [Storage bền và cách cấp phát.],
)

== Manifest production
```yaml
apiVersion: apps/v1
kind: Deployment
metadata: { name: api, namespace: shop }
spec:
  replicas: 3
  selector: { matchLabels: { app: api } }
  strategy:
    rollingUpdate: { maxSurge: 1, maxUnavailable: 0 }
  template:
    metadata: { labels: { app: api } }
    spec:
      terminationGracePeriodSeconds: 40
      securityContext:
        runAsNonRoot: true
        seccompProfile: { type: RuntimeDefault }
      topologySpreadConstraints:
        - maxSkew: 1
          topologyKey: topology.kubernetes.io/zone
          whenUnsatisfiable: ScheduleAnyway
          labelSelector: { matchLabels: { app: api } }
      containers:
        - name: api
          image: registry.example.com/api:1.4.2
          ports: [{ containerPort: 8000 }]
          envFrom: [{ configMapRef: { name: api-config } }]
          resources:
            requests: { cpu: 200m, memory: 256Mi }
            limits: { memory: 512Mi }
          startupProbe:
            httpGet: { path: /livez, port: 8000 }
            failureThreshold: 30
            periodSeconds: 2
          readinessProbe:
            httpGet: { path: /readyz, port: 8000 }
          livenessProbe:
            httpGet: { path: /livez, port: 8000 }
          lifecycle:
            preStop: { sleep: { seconds: 5 } }   # chờ endpoint được gỡ
          securityContext:
            allowPrivilegeEscalation: false
            readOnlyRootFilesystem: true
            capabilities: { drop: ["ALL"] }
---
apiVersion: v1
kind: Service
metadata: { name: api, namespace: shop }
spec:
  selector: { app: api }
  ports: [{ port: 80, targetPort: 8000 }]
---
apiVersion: policy/v1
kind: PodDisruptionBudget
metadata: { name: api, namespace: shop }
spec:
  minAvailable: 2
  selector: { matchLabels: { app: api } }
```

== Probe
#table(columns: (auto, 1fr, 1fr),
  [*Probe*], [*Câu hỏi*], [*Khi fail*],
  [Startup], [App khởi động xong chưa.], [Restart sau khi quá ngưỡng.],
  [Readiness], [Nhận traffic được chưa.], [Gỡ khỏi Service endpoint.],
  [Liveness], [Process có bị kẹt không.], [Restart container.],
)

#warn[Liveness *không* được phụ thuộc database. Database chậm sẽ khiến mọi Pod restart cùng lúc và biến sự cố nhỏ thành sự cố lớn.]

== Resource, QoS, scheduling
- *Request* dùng để scheduling. *Limit* là trần khi chạy.
- Vượt CPU limit thì bị *throttle*. Vượt memory limit thì bị *OOMKilled*.
- QoS: *Guaranteed* (request bằng limit cho mọi resource), *Burstable*, *BestEffort* (bị evict trước).
- Điều khiển vị trí bằng `nodeSelector`, affinity, *taint* và *toleration*, topology spread.
- Kubernetes mới cho phép resize resource in-place, pod-level resources và in-place resize đã stable ở 1.38.

== Autoscaling
- *HPA* đổi số replica theo metric: $"desired" = ceil("current" times "value" / "target")$. Cần resource request khi scale theo utilization.
- *VPA* chỉnh request. *Cluster autoscaler* hoặc Karpenter thêm node.
- *KEDA* scale theo event, ví dụ Kafka lag.

#warn[HPA không cứu được spike tức thời vì cần thời gian lấy metric, schedule, pull image. Scale API mà không xét connection limit của database sẽ làm database sập.]

== Networking: Service, Ingress, Gateway API
Service `ClusterIP` (nội bộ), `NodePort`, `LoadBalancer`, *headless* (DNS trả thẳng IP của Pod). DNS có dạng `api.shop.svc.cluster.local`.

*Ingress* route HTTP từ ngoài vào. *Gateway API* là bộ API mới hơn, tách vai trò qua `GatewayClass`, `Gateway`, `HTTPRoute`.

#warn[Project *ingress-nginx* (community Ingress controller) đã retire từ tháng 3/2026, không còn security fix. Nên chuyển sang Gateway API hoặc controller khác. Nginx web server là project khác và không bị ảnh hưởng.]

```yaml
apiVersion: gateway.networking.k8s.io/v1
kind: HTTPRoute
metadata: { name: api, namespace: shop }
spec:
  parentRefs: [{ name: public-gw, namespace: infra }]
  hostnames: ["api.example.com"]
  rules:
    - backendRefs:
        - { name: api, port: 80, weight: 90 }
        - { name: api-canary, port: 80, weight: 10 }   # canary 10%
```

Gateway `infra/public-gw` phải cho phép route từ namespace `shop`.

*NetworkPolicy* giới hạn traffic giữa Pod, chỉ có tác dụng khi CNI hỗ trợ.

```yaml
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata: { name: default-deny, namespace: shop }
spec:
  podSelector: {}
  policyTypes: ["Ingress", "Egress"]   # nhớ mở lại DNS
```

== Config, secret, storage
#warn[Secret mặc định chỉ *base64*, không phải encryption. Bật encryption at rest, giới hạn RBAC, hoặc dùng external secret manager. Env var từ ConfigMap không tự cập nhật khi ConfigMap đổi.]

StatefulSet không tự làm database replication hay backup. Chạy database trên Kubernetes cần operator trưởng thành, nếu không hãy cân nhắc managed service. Kiểm tra `reclaimPolicy` để không mất volume.

== RBAC
`Role` và `RoleBinding` trong namespace, `ClusterRole` và `ClusterRoleBinding` cho toàn cluster. Mỗi workload một ServiceAccount, cấp quyền tối thiểu, tắt automount token nếu không cần.

== Helm và Kustomize
*Helm* đóng gói chart có template và release history. *Kustomize* patch YAML theo overlay. Luôn render và xem diff trước khi apply.

```bash
helm upgrade --install api ./chart -f values-prod.yaml --atomic
kubectl diff -k overlays/prod
kubectl apply -k overlays/prod
```

Flag của Helm thay đổi giữa major version, hãy kiểm tra `helm upgrade --help`.

== Debug
```bash
kubectl get pods -n shop -o wide
kubectl describe pod api-xxx -n shop        # đọc Events trước
kubectl logs api-xxx -n shop --previous     # log của lần crash trước
kubectl get events -n shop --sort-by=.lastTimestamp
kubectl get endpointslices -n shop
kubectl debug -it api-xxx -n shop --image=busybox --target=api
kubectl rollout undo deployment/api -n shop
```

#table(columns: (auto, 1fr),
  [*Triệu chứng*], [*Nguyên nhân thường gặp*],
  [`Pending`], [Thiếu resource, taint, PVC chưa bound.],
  [`ImagePullBackOff`], [Sai tên, tag, thiếu quyền registry.],
  [`CrashLoopBackOff`], [App thoát liên tục: config, dependency, liveness.],
  [`OOMKilled`], [Memory limit thấp hoặc leak.],
  [503 qua Service], [Selector sai hoặc không có Pod ready.],
)

= Nginx

== Vai trò và architecture
Nginx là web server, reverse proxy, load balancer và TLS terminator. Một *master process* quản lý nhiều *worker*, mỗi worker dùng event loop nên giữ được nhiều connection với ít memory.

#figure(flow(node[Client], arrow(label: "HTTPS"), node(c: orange-f)[Nginx], arrow(label: "HTTP"), node(c: green-f)[Upstream app]),
  caption: [Nginx làm reverse proxy.])

== Cấu hình reverse proxy
```nginx
worker_processes auto;
events { worker_connections 4096; }

http {
  limit_req_zone $binary_remote_addr zone=api:10m rate=20r/s;
  map $http_upgrade $connection_upgrade { default upgrade; "" ""; }

  upstream app {
    least_conn;
    server app1:8000 max_fails=3 fail_timeout=10s;
    server app2:8000 max_fails=3 fail_timeout=10s;
    keepalive 64;                       # connection pool tới upstream
  }

  server { listen 80; return 301 https://$host$request_uri; }

  server {
    listen 443 ssl;
    http2 on;
    server_name api.example.com;
    ssl_certificate     /etc/nginx/tls/fullchain.pem;
    ssl_certificate_key /etc/nginx/tls/privkey.pem;
    ssl_protocols TLSv1.2 TLSv1.3;
    client_max_body_size 10m;

    location /api/ {
      limit_req zone=api burst=40 nodelay;
      limit_req_status 429;
      proxy_pass http://app;
      proxy_http_version 1.1;
      proxy_set_header Host $host;
      proxy_set_header X-Real-IP $remote_addr;
      proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
      proxy_set_header X-Forwarded-Proto $scheme;
      proxy_set_header Upgrade $http_upgrade;
      proxy_set_header Connection $connection_upgrade;
      proxy_connect_timeout 2s;
      proxy_read_timeout 60s;
    }

    location /static/ {
      root /var/www;
      expires 30d;
    }
  }
}
```

== `location` và `proxy_pass`
Thứ tự ưu tiên: exact `=`, rồi prefix `^~`, rồi regex theo thứ tự trong file, cuối cùng là prefix dài nhất.

#warn[`proxy_pass http://app;` giữ nguyên URI. `proxy_pass http://app/;` *thay* phần prefix đã match bằng `/`. Một dấu gạch chéo có thể làm hỏng routing. `add_header` ở level con thay toàn bộ header kế thừa từ level cha.]

== Load balancing, cache, timeout
- Thuật toán: round robin (mặc định), `least_conn`, `ip_hash`, `hash $key consistent`.
- Cache: `proxy_cache_path` và `proxy_cache`. Bật `proxy_cache_lock` để chống thundering herd.
- `502` là upstream trả response lỗi hoặc không nối được. `504` là upstream quá chậm.
- Mặc định có thể retry sang upstream khác (`proxy_next_upstream`). Cẩn thận với request không idempotent.
- `X-Forwarded-For` do client gửi có thể giả. Chỉ tin IP từ proxy đã biết qua `set_real_ip_from`.
- SSE cần `proxy_buffering off`. gRPC dùng `grpc_pass`.

```bash
nginx -t            # kiểm tra config trước
nginx -s reload     # reload không ngắt request đang chạy
nginx -T            # in config đầy đủ
```

#warn[Open source Nginx resolve hostname trong `upstream` lúc load config, trừ khi dùng `resolve` cùng `resolver` (cần version đủ mới). Backend đổi IP có thể gây 502.]

= Redis

== Redis là gì
Redis là in-memory data structure store, dùng làm cache, session, rate limit, queue, leaderboard. Command được thực thi trên một main thread nên mỗi command là atomic. I/O có thể dùng thêm thread. Redis 8 có lựa chọn license AGPLv3. *Valkey* là fork open source tương thích phần lớn.

== Data type
#table(columns: (auto, 1fr, 1fr),
  [*Type*], [*Use case*], [*Command*],
  [String], [Cache, counter.], [`SET`, `GET`, `INCR`],
  [Hash], [Object nhiều field.], [`HSET`, `HGET`],
  [List], [Queue đơn giản.], [`LPUSH`, `BRPOP`],
  [Set], [Tập unique.], [`SADD`, `SINTER`],
  [Sorted set], [Ranking, timeline, delay queue.], [`ZADD`, `ZRANGE`],
  [Stream], [Log có consumer group.], [`XADD`, `XREADGROUP`],
  [HyperLogLog], [Đếm unique gần đúng.], [`PFADD`, `PFCOUNT`],
  [Bitmap], [Cờ theo ID.], [`SETBIT`, `BITCOUNT`],
)

#warn[Command $O(N)$ như `KEYS *`, `SMEMBERS` trên set lớn sẽ block mọi client. Dùng `SCAN`. Tránh *big key*, và xóa key lớn bằng `UNLINK`.]

== Caching pattern
- *Cache-aside*: đọc cache, miss thì đọc DB rồi ghi cache. Phổ biến nhất.
- *Write-through*: ghi cache và DB trong cùng path. *Write-behind*: ghi cache trước, flush sau, có thể mất data.

```python
def get_user(uid):
    key = f"user:{uid}"
    if (raw := r.get(key)) is not None:
        return None if raw == b"NULL" else loads(raw)
    if not r.set(f"lock:{key}", "1", nx=True, ex=5):  # chống stampede
        sleep(0.05)
        return get_user(uid)          # bản thật cần giới hạn số lần
    user = db.find_user(uid)
    if user is None:
        r.set(key, "NULL", ex=30)     # negative caching
    else:
        r.set(key, dumps(user), ex=300 + random.randint(0, 60))  # jitter
    r.delete(f"lock:{key}")
    return user

def update_user(uid, data):
    db.update_user(uid, data)         # DB trước
    r.delete(f"user:{uid}")           # rồi invalidate
```

#warn[Cache-aside vẫn có race: reader đọc data cũ rồi ghi cache *sau* khi writer đã xóa. Luôn đặt TTL, và dùng CDC hoặc version nếu cần chặt hơn. Ba sự cố điển hình: *stampede* (hot key hết hạn), *penetration* (query key không tồn tại), *avalanche* (nhiều key hết hạn cùng lúc).]

== Atomicity, rate limit, lock
`MULTI/EXEC` chạy một nhóm command liên tục nhưng không rollback khi một command lỗi lúc runtime. `WATCH` cho optimistic lock. Lua script hoặc Functions chạy atomic.

```python
LUA = """
local n = redis.call('INCR', KEYS[1])
if n == 1 then redis.call('EXPIRE', KEYS[1], ARGV[1]) end
return n
"""

def allow(user, limit=100, window=60):
    # fixed window: đơn giản, cho phép burst ở ranh giới window
    key = f"rl:{user}:{int(time.time()) // window}"
    return r.eval(LUA, 1, key, window) <= limit
```

```python
RELEASE = """
if redis.call('GET', KEYS[1]) == ARGV[1] then
  return redis.call('DEL', KEYS[1])
end
return 0
"""

def with_lock(name, job, ttl=10):
    token = uuid4().hex
    if not r.set(name, token, nx=True, px=ttl * 1000):
        return False
    try:
        job()                          # job phải ngắn hơn ttl
    finally:
        r.eval(RELEASE, 1, name, token)  # chỉ xóa lock của chính mình
    return True
```

#warn[Lock này chỉ phù hợp để tránh làm trùng việc. Process pause hoặc failover có thể làm hai bên cùng giữ lock. Khi cần correctness, dùng fencing token hoặc constraint trong database.]

== Persistence, replication, cluster
#table(columns: (auto, 1fr),
  [*Cơ chế*], [*Đặc điểm*],
  [RDB], [Snapshot định kỳ. File gọn, mất data từ snapshot cuối.],
  [AOF], [Log từng write. `appendfsync everysec` có thể mất khoảng 1 giây.],
  [Replication], [Async. Failover có thể mất write đã ack.],
  [Sentinel], [Monitor và auto failover, không shard.],
  [Cluster], [Shard theo 16384 hash slot, có failover.],
)

Trong Cluster, multi-key operation cần cùng slot, dùng hash tag như `{user:1}:cart`.

== Memory và eviction
Đặt `maxmemory` và policy: `noeviction`, `allkeys-lru`, `allkeys-lfu`, `volatile-ttl`, ... Cache thuần thường dùng `allkeys-lfu` hoặc `allkeys-lru`. Data không được mất dùng `noeviction`.

#warn[Fork để snapshot có thể làm tăng memory do copy-on-write, nên chừa headroom. Không bao giờ expose Redis ra Internet. Bật ACL và TLS.]

```bash
redis-cli INFO memory
redis-cli --latency
redis-cli --bigkeys
redis-cli SLOWLOG GET 10
```

Metric: memory, hit rate, evicted keys, connected clients, latency, replication lag.

= Kafka

== Khái niệm
Kafka là distributed, replicated, append-only log. Kafka 4.x chỉ chạy *KRaft* (controller quorum dùng Raft), ZooKeeper đã bị bỏ từ 4.0.

#table(columns: (auto, 1fr),
  [*Khái niệm*], [*Ý nghĩa*],
  [Topic], [Nhóm record theo chủ đề.],
  [Partition], [Log có thứ tự, đơn vị parallelism.],
  [Offset], [Vị trí của record trong partition.],
  [Broker], [Server lưu partition.],
  [Leader, follower], [Replica nhận request và replica sao chép.],
  [ISR], [Tập replica đang bắt kịp leader.],
  [Consumer group], [Các consumer chia nhau partition.],
  [Retention, compaction], [Giữ theo thời gian, hoặc giữ bản mới nhất của mỗi key.],
)

#figure(flow(node[Producer], arrow(label: "hash(key)"), node(c: orange-f)[Partition 0, 1, 2], arrow(), node(c: green-f)[Consumer group]),
  caption: [Record cùng key vào cùng partition khi số partition không đổi.])

== Partition
Order chỉ được đảm bảo *trong một partition*. Chọn key theo entity cần order (ví dụ `order_id`). Số partition quyết định parallelism tối đa của classic consumer group.

$"partitions" >= max(T / P, T / C)$, với $T$ là throughput mục tiêu, $P$ và $C$ là throughput đo được trên một partition của producer và consumer.

#warn[Tăng partition làm đổi mapping key, phá order theo key. Không giảm được số partition. Key lệch gây hot partition.]

== Producer và durability
```properties
# topic
replication.factor=3
min.insync.replicas=2
# producer
acks=all
enable.idempotence=true
compression.type=zstd
linger.ms=10
delivery.timeout.ms=120000
```

Với cấu hình này, write được xác nhận khi ISR hiện tại đã nhận và có ít nhất 2 replica in sync.

```python
def publish(order):
    producer.produce("orders", key=order.id, value=encode(order),
                     on_delivery=check)     # luôn xử lý lỗi delivery
    producer.poll(0)                        # chạy callback

def shutdown():
    producer.flush(10)                      # nếu không, mất message trong buffer
```

#warn[`min.insync.replicas=2` chỉ có ý nghĩa cùng `acks=all`. Giữ `unclean.leader.election.enable=false` nếu không chấp nhận mất data. Idempotent producer chỉ chống trùng do retry trong producer session, không chống application gửi lại.]

== Consumer
```python
consumer = Consumer({"group.id": "billing",
                     "enable.auto.commit": False,
                     "auto.offset.reset": "earliest", **common})
consumer.subscribe(["orders"])

while running:
    msg = consumer.poll(1.0)
    if msg is None:
        continue
    if msg.error():
        log_error(msg.error())
        continue
    try:
        handle_idempotently(msg)     # dedup theo event ID
    except PermanentError:
        send_to_dlq_and_wait(msg)    # DLQ thành công rồi mới commit
    except TransientError:
        rewind_and_backoff(consumer, msg)   # không commit
        continue
    consumer.commit(message=msg, asynchronous=False)  # sau khi xử lý
consumer.close()
```

- Commit trước khi xử lý là *at-most-once*, commit sau là *at-least-once*.
- *Rebalance* chia lại partition khi consumer vào hoặc ra. Xử lý quá `max.poll.interval.ms` sẽ bị loại khỏi group.
- DLQ làm đổi order, cân nhắc nếu các event của cùng key phụ thuộc nhau.

== Exactly-once và share group
Transaction cho phép ghi nhiều partition và commit offset atomically, consumer đặt `isolation.level=read_committed`. Phạm vi là Kafka-to-Kafka. Database hoặc API bên ngoài vẫn cần idempotency.

*Share group* (production-ready từ 4.2) cho nhiều consumer cùng đọc một partition và ack từng record, hợp với job queue. Đổi lại không có strict ordering. Kiểm tra client library có support.

== Schema, Connect, Streams
Dùng Avro hoặc Protobuf với *schema registry* và compatibility rule (registry là component ngoài Apache Kafka). *Kafka Connect* chạy connector, ví dụ Debezium cho CDC. *Kafka Streams* và Flink xử lý stream có state.

== Vận hành
```bash
kafka-topics.sh --bootstrap-server b:9092 --create --topic orders \
  --partitions 12 --replication-factor 3
kafka-topics.sh --bootstrap-server b:9092 --describe --topic orders
kafka-consumer-groups.sh --bootstrap-server b:9092 \
  --describe --group billing          # xem lag
```

#table(columns: (auto, 1fr),
  [*Alert*], [*Ý nghĩa*],
  [Consumer lag tăng], [Consumer không theo kịp.],
  [Under-replicated partitions], [Replica chậm hoặc broker lỗi.],
  [Under min ISR], [Write với `acks=all` bị từ chối.],
  [Offline partitions], [Không có leader, sự cố nghiêm trọng.],
  [Disk usage], [Disk đầy làm broker dừng.],
)

#warn[Lag tính theo số record không nói trễ bao lâu, hãy đo cả age của record. Retention ngắn hơn thời gian consumer bị down là mất data.]

== Chọn Redis, Kafka hay queue
#table(columns: (1fr, 1fr),
  [*Nhu cầu*], [*Lựa chọn thường hợp*],
  [Cache, data ngắn hạn, latency thấp.], [Redis.],
  [Event log, replay, nhiều consumer, throughput lớn.], [Kafka.],
  [Task queue, routing linh hoạt, ack từng job.], [RabbitMQ, SQS, Kafka share group.],
  [Source of truth quan hệ.], [PostgreSQL hoặc database tương tự.],
)

= CI/CD

== Pipeline
*CI* merge thường xuyên và kiểm tra tự động. *Continuous delivery* giữ artifact luôn deploy được. *Continuous deployment* tự deploy lên production.

```yaml
# GitHub Actions, rút gọn
name: ci
on:
  push: { branches: [main] }
  pull_request:
permissions: { contents: read }        # least privilege
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4      # production nên pin theo commit SHA
      - uses: actions/setup-python@v5
        with: { python-version: "3.13", cache: pip }
      - run: pip install -r requirements.txt -r requirements-dev.txt
      - run: ruff check . && pytest
  image:
    needs: test
    if: github.ref == 'refs/heads/main'
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: docker build -t registry.example.com/api:${{ github.sha }} .
      # tiếp theo: scan, sign, push bằng credential ngắn hạn (OIDC)
```

Nguyên tắc: *build một lần, promote nhiều nơi*. Cùng một digest đi qua staging rồi production.

== Deployment strategy
#table(columns: (auto, 1fr, 1fr),
  [*Strategy*], [*Cách làm*], [*Trade-off*],
  [Recreate], [Tắt cũ, bật mới.], [Có downtime.],
  [Rolling], [Thay dần.], [Hai version chạy song song.],
  [Blue-green], [Chuyển traffic giữa hai môi trường.], [Tốn gấp đôi tài nguyên.],
  [Canary], [Cho một phần nhỏ traffic.], [Cần metric tốt.],
  [Feature flag], [Tách deploy và release.], [Phải dọn flag.],
)

```python
def judge_canary(canary, baseline):
    if canary.requests < 1000:
        return "wait"                      # chưa đủ mẫu
    if canary.error_rate > baseline.error_rate + 0.005:
        return "rollback"
    if canary.p99 > baseline.p99 * 1.2:
        return "rollback"
    return "promote"                       # ngưỡng trên chỉ là ví dụ
```

== Database migration
Dùng *expand and contract* để code cũ và mới cùng chạy được.

+ Expand: thêm column hoặc table mới, không phá cái cũ.
+ Deploy code ghi cả hai.
+ Backfill theo batch.
+ Chuyển read sang cái mới.
+ Contract: xóa cái cũ sau khi chắc chắn không còn ai dùng.

```python
def backfill(last_id=0):
    while rows := db.fetch_after(last_id, limit=1000):
        with db.transaction():           # transaction ngắn
            db.fill_new_column(rows)     # idempotent
        last_id = rows[-1].id
        throttle_if(replica_lag() > 5)
```

#warn[Rollback app không rollback data. Một số DDL lock table. Đặt lock timeout và thử trên data có kích thước giống production.]

= Infrastructure as Code và GitOps

== Terraform / OpenTofu
Khai báo infrastructure bằng code. *State* map resource trong code với resource thật.

```hcl
terraform {
  backend "s3" {
    bucket       = "acme-tfstate"
    key          = "prod/network.tfstate"
    region       = "ap-southeast-1"
    encrypt      = true
    use_lockfile = true
  }
}

resource "aws_s3_bucket" "assets" {
  bucket = "acme-prod-assets"
  lifecycle { prevent_destroy = true }
}
```

```bash
terraform init
terraform plan -out=tfplan     # review, chú ý destroy và replace
terraform apply tfplan
```

#warn[State và plan file có thể chứa secret. Dùng remote backend có lock, encryption, versioning. Không sửa state bằng tay. Tách state theo môi trường để giảm blast radius.]

== GitOps
Git là source of truth, một agent trong cluster (Argo CD, Flux) kéo và reconcile. Có audit, rollback bằng revert, phát hiện *drift*. Secret không commit plaintext, dùng SOPS, Sealed Secrets hoặc External Secrets.

Ansible và các tool tương tự hợp cho cấu hình máy. *Immutable infrastructure* thay máy mới thay vì sửa máy đang chạy.

= Observability và SRE

== Ba tín hiệu chính
- *Metrics*: số theo thời gian, rẻ, dùng để alert.
- *Logs*: event chi tiết, nên có cấu trúc (JSON) và `trace_id`.
- *Traces*: đường đi của request qua nhiều service.

Stack hay gặp: OpenTelemetry để instrument, Prometheus cho metric, Grafana cho dashboard, Loki hoặc Elasticsearch cho log, Tempo hoặc Jaeger cho trace.

== Metric
*Golden signals*: latency, traffic, errors, saturation. *RED* cho service (rate, errors, duration). *USE* cho resource (utilization, saturation, errors).

```python
REQUESTS = Counter("http_requests_total", "Requests", ["route", "status"])
LATENCY = Histogram("http_request_seconds", "Latency", ["route"])

async def metrics_middleware(request, call_next):
    start, status = time.perf_counter(), 500
    try:
        response = await call_next(request)
        status = response.status_code
        return response
    finally:
        route = route_template(request)   # "/users/{id}", KHÔNG dùng raw path
        REQUESTS.labels(route, str(status)).inc()
        LATENCY.labels(route).observe(time.perf_counter() - start)
```

```text
# error ratio 5 phút
sum(rate(http_requests_total{status=~"5.."}[5m]))
  / sum(rate(http_requests_total[5m]))

# p99 từ histogram
histogram_quantile(0.99,
  sum by (le) (rate(http_request_seconds_bucket[5m])))
```

#warn[*High cardinality* (label là user ID, request ID) làm Prometheus hết memory.]

== SLI, SLO, error budget
*SLI* là số đo, *SLO* là mục tiêu, *error budget* bằng $100% - "SLO"$. SLO 99,9% trong 30 ngày cho khoảng 43 phút downtime tương đương. 99,99% chỉ khoảng 4,3 phút.

Hết budget thì ưu tiên reliability hơn feature. Alert theo *burn rate* trên nhiều window, gắn với triệu chứng user thấy, và mỗi alert phải có runbook.

= Security
- *Least privilege* cho người, service, pipeline. Bật MFA.
- *Secrets*: dùng secret manager, rotate, ưu tiên credential ngắn hạn, không ghi vào log.
- *Supply chain*: pin dependency, scan image, tạo SBOM, sign artifact, verify trước khi deploy.
- *Network*: TLS mọi nơi, private subnet cho database, default deny.
- *Patching*: cập nhật base image, node, Kubernetes. Theo dõi CVE và version đã hết support.
- *Audit log*: ai làm gì, lưu ở nơi khó sửa.

#warn[Secret lỡ commit vào Git phải *rotate ngay*. Xóa commit là chưa đủ.]

= Backup, DR và capacity

== Backup
*RPO* là lượng data được phép mất, *RTO* là thời gian được phép để khôi phục. Quy tắc 3-2-1: 3 bản, 2 loại media, 1 bản off-site. Với database dùng base backup cộng WAL để point-in-time recovery.

#warn[Backup chưa từng restore thử thì chưa phải backup. Replica không phải backup. Giữ ít nhất một bản immutable, khác account.]

== Capacity
Tính request rate đỉnh, resource mỗi request, rồi cộng headroom cho việc mất một zone. Ví dụ giả định: đỉnh 3.000 request mỗi giây, mỗi Pod chịu 250 và muốn chạy 60% capacity: cần $3000 \/ (250 times 0.6) = 20$ Pod. Load test để lấy số thật.

= Incident response

== Quy trình
+ Detect và xác định severity.
+ Chỉ định *incident commander*, mở một kênh liên lạc.
+ *Mitigate trước*, tìm root cause sau: rollback, tắt feature flag, scale, shed load.
+ Cập nhật định kỳ cho stakeholder.
+ Viết *blameless postmortem* có action item, owner, deadline.

== Runbook: error rate tăng
+ Có deploy, config change, migration nào vừa xảy ra.
+ Lỗi ở toàn hệ thống hay một route, zone, version.
+ Saturation: CPU, memory, connection pool, disk, queue lag.
+ Dependency: database, cache, broker, API bên thứ ba.
+ Đọc trace và log của request lỗi.
+ Sau mitigate, xác nhận bằng metric phía user.

= Tổng hợp

== Luồng một request
#figure(grid(columns: 1, row-gutter: 8pt,
  flow(node[User], arrow(), node[DNS, CDN], arrow(), node(c: orange-f)[LB, Gateway], arrow(), node(c: green-f)[Service]),
  flow(node(c: green-f)[API Pod], arrow(), node(c: red-f)[Redis], arrow(label: "miss"), node(c: red-f)[Database]),
  flow(node(c: green-f)[API Pod], arrow(label: "event"), node(c: orange-f)[Kafka], arrow(), node(c: green-f)[Worker])),
  caption: [Đường đọc, đường ghi async và các thành phần liên quan.])

== Checklist trước production
+ Image non-root, pin version, đã scan.
+ Có request, limit, probe, graceful shutdown.
+ Ít nhất 2 replica trải trên nhiều zone, có PDB.
+ Timeout, retry có backoff, idempotency.
+ Secret không nằm trong code hoặc image.
+ Dashboard, alert theo SLO, runbook.
+ Rollback đã thử, migration tương thích ngược.
+ Backup đã restore thử, biết RPO và RTO.
+ Load test với data giống production.

== Lộ trình học
Linux và network, rồi Git và CI, Docker, Nginx, một database, Redis, Kubernetes, IaC, observability, cuối cùng là Kafka và distributed system. Mỗi bước nên tự dựng một lab, phá nó, rồi khôi phục.
