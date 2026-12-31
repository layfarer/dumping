// Compile: typst compile aws.typ

#set document(title: "AWS")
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
  #text(size: 22pt, weight: "bold")[AWS]
  #v(2pt)
  #text(size: 12pt)[Account, IAM, network, compute, storage, database, messaging, vận hành và cost.]
]

#v(6pt)
#outline(depth: 2, indent: auto)

= Nền tảng

== Region, AZ, shared responsibility
*Region* là một khu vực địa lý, gồm nhiều *availability zone* (AZ) tách biệt về hạ tầng. *Edge location* phục vụ CDN và DNS.

AWS lo security *của* cloud (datacenter, hardware). Bạn lo security *trong* cloud (IAM, config, data, OS của EC2).

== Account
Tách account theo môi trường (dev, staging, prod) bằng *AWS Organizations*. Account là blast radius mạnh nhất. *SCP* đặt trần quyền cho account.

#warn[Không dùng root user cho việc hằng ngày. Bật MFA, không tạo access key cho root, đặt budget alert ngay ngày đầu.]

= IAM

== Khái niệm
- *Role*: identity được assume, cấp credential ngắn hạn. Ưu tiên cho mọi workload.
- *Policy*: JSON gồm `Effect`, `Action`, `Resource`, `Condition`.
- *Trust policy*: ai được assume role.
- Người dùng nên đăng nhập qua *IAM Identity Center*.

Mặc định là deny. Explicit `Deny` luôn thắng. SCP và permission boundary chỉ giới hạn, không tự cấp quyền.

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": ["s3:GetObject", "s3:PutObject"],
    "Resource": "arn:aws:s3:::acme-prod-assets/uploads/*"
  }]
}
```

```python
# SDK tự lấy credential từ role, KHÔNG hard-code key
s3 = boto3.client("s3")
s3.upload_file("report.pdf", BUCKET, "uploads/report.pdf")
```

#warn[`Action: "*"` và `Resource: "*"` là nợ security. CI nên dùng OIDC federation thay vì access key dài hạn, và trust policy phải giới hạn đúng repo, branch.]

= Networking

== VPC
*VPC* là network riêng với dải CIDR. *Subnet* thuộc một AZ. Subnet là public khi route table có đường ra *Internet Gateway*. Private subnet ra Internet qua *NAT Gateway*.

#figure(grid(columns: 1, row-gutter: 8pt,
  flow(node[Internet], arrow(), node(c: orange-f)[ALB (public subnet)], arrow(), node(c: green-f)[App (private)], arrow(), node(c: red-f)[DB (private)]),
  flow(node(c: green-f)[App (private)], arrow(), node(c: orange-f)[NAT Gateway], arrow(), node[Internet])),
  caption: [Layout 3 tầng, lặp lại trên ít nhất 2 AZ.])

#table(columns: (auto, 1fr),
  [*Thành phần*], [*Đặc điểm*],
  [Security group], [Stateful, gắn vào resource, chỉ có allow.],
  [Network ACL], [Stateless, gắn vào subnet, có allow và deny.],
  [Gateway endpoint], [Vào S3, DynamoDB không qua NAT.],
  [Interface endpoint (PrivateLink)], [Vào service khác bằng private IP, có tính phí.],
  [Peering, Transit Gateway], [Nối nhiều VPC.],
)

Cho security group tham chiếu security group khác (DB chỉ nhận từ app) thay vì IP.

#warn[NAT Gateway và data transfer giữa AZ, region, ra Internet thường là cost bất ngờ. Chọn CIDR không trùng nhau ngay từ đầu.]

== Load balancer, DNS, CDN
*ALB* là L7 (HTTP, gRPC, WebSocket). *NLB* là L4, latency thấp, IP tĩnh. *Route 53* là DNS có health check và routing policy. *CloudFront* là CDN. *WAF* lọc request.

= Compute

#table(columns: (auto, 1fr, 1fr),
  [*Service*], [*Hợp với*], [*Lưu ý*],
  [EC2], [Kiểm soát OS, workload đặc thù.], [Tự patch và vận hành.],
  [ECS], [Container, đơn giản.], [Chỉ có trên AWS.],
  [EKS], [Cần Kubernetes ecosystem.], [Phải upgrade cluster.],
  [Fargate], [Chạy container không quản node.], [Ít tùy chỉnh hơn.],
  [Lambda], [Event-driven, traffic thất thường.], [Cold start, giới hạn thời gian.],
)

*Auto Scaling Group* giữ số EC2 theo health và metric. *Spot* rẻ nhưng có thể bị thu hồi.

== Lambda
Cuối 2026, timeout tối đa đã được nâng từ 15 lên 30 phút. Giới hạn áp dụng có thể khác theo kiểu invocation, hãy kiểm tra doc.

```python
table = boto3.resource("dynamodb").Table("processed")   # tái sử dụng khi warm

def handler(event, context):
    failures = []
    for rec in event["Records"]:                  # SQS batch
        try:
            process_idempotently(rec, table)      # delivery có thể trùng
        except Exception:
            log.exception("failed")
            failures.append({"itemIdentifier": rec["messageId"]})
    return {"batchItemFailures": failures}        # cần bật ReportBatchItemFailures
```

#warn[Lambda scale nhanh có thể làm cạn connection của database. Đặt reserved hoặc maximum concurrency, dùng RDS Proxy. Tránh vòng lặp Lambda ghi vào chính S3 prefix đang trigger nó.]

= Storage

== S3
Object storage, durability thiết kế rất cao, strong read-after-write consistency. Có versioning, lifecycle, storage class (Standard, Intelligent-Tiering, Glacier), multipart upload, presigned URL, replication.

#warn[Giữ *Block Public Access*. Durability cao không chống được việc bạn xóa nhầm, hãy bật versioning hoặc Object Lock. Lifecycle cho version cũ và multipart dở dang để không tốn tiền.]

== EBS, EFS
*EBS* là block volume gắn vào EC2, thuộc một AZ. *EFS* là file system chia sẻ qua nhiều AZ.

= Database

#table(columns: (auto, 1fr),
  [*Service*], [*Đặc điểm*],
  [RDS], [PostgreSQL, MySQL, ... managed. Multi-AZ cho failover.],
  [Aurora], [Tương thích MySQL, PostgreSQL, storage replicate qua 3 AZ.],
  [Aurora DSQL], [Distributed SQL serverless, tương thích một phần PostgreSQL.],
  [DynamoDB], [Key-value, document, serverless, latency ổn định.],
  [ElastiCache], [Valkey, Redis OSS, Memcached managed.],
  [Redshift, Athena], [Warehouse và query trực tiếp trên S3.],
)

Multi-AZ phục vụ availability, read replica phục vụ scale read. Kiểu Multi-AZ instance cổ điển không cho đọc từ standby.

== DynamoDB
Thiết kế theo *access pattern*. *Partition key* quyết định phân bố, *sort key* cho range. *GSI* là view theo key khác và eventually consistent.

```python
# Một đơn hàng cho mỗi item: pk = USER#<id>, sk = ORDER#<ts>#<id>
table.put_item(
    Item={"pk": f"USER#{uid}", "sk": f"ORDER#{ts}#{oid}", "total": total},
    ConditionExpression="attribute_not_exists(pk)",   # không ghi đè
)
table.query(
    KeyConditionExpression=Key("pk").eq(f"USER#{uid}")
        & Key("sk").begins_with("ORDER#"),
    ScanIndexForward=False, Limit=20,
)
```

#warn[`Scan` đắt và chậm. Hot partition vẫn throttle. Item tối đa 400 KB. Kết quả query được phân page, phải xử lý `LastEvaluatedKey`.]

= Messaging

#table(columns: (auto, 1fr),
  [*Service*], [*Dùng cho*],
  [SQS], [Queue. Standard là at-least-once, FIFO có ordering theo group.],
  [SNS], [Pub/sub, fan-out đến nhiều SQS.],
  [EventBridge], [Event bus, routing theo rule.],
  [Kinesis, MSK], [Stream có replay. MSK là Kafka managed.],
  [Step Functions], [Workflow có state, retry.],
)

SQS cần *visibility timeout* dài hơn thời gian xử lý và *dead letter queue*.

= Infrastructure as Code

```hcl
resource "aws_security_group" "db" {
  name   = "db"
  vpc_id = var.vpc_id
}

resource "aws_vpc_security_group_ingress_rule" "db_from_app" {
  security_group_id            = aws_security_group.db.id
  referenced_security_group_id = aws_security_group.app.id
  from_port                    = 5432
  to_port                      = 5432
  ip_protocol                  = "tcp"
}

resource "aws_db_instance" "main" {
  identifier                  = "app-prod"
  engine                      = "postgres"
  engine_version              = "18"
  instance_class              = "db.m7g.large"
  allocated_storage           = 100
  username                    = "app_admin"
  manage_master_user_password = true       # secret nằm trong Secrets Manager
  multi_az                    = true
  storage_encrypted           = true
  backup_retention_period     = 14
  deletion_protection         = true
  db_subnet_group_name        = var.db_subnet_group
  vpc_security_group_ids      = [aws_security_group.db.id]
  final_snapshot_identifier   = "app-prod-final"
}
```

Đoạn trên rút gọn, cần khai báo thêm variable và security group của app. *CloudFormation* và *CDK* là lựa chọn native của AWS.

= Vận hành, security, cost

== Observability và audit
*CloudWatch* cho metric, log, alarm. *X-Ray* và OpenTelemetry cho trace. *CloudTrail* ghi API call. *Config* theo dõi thay đổi cấu hình. *GuardDuty* phát hiện hành vi đáng ngờ.

== Secret và encryption
*KMS* quản key. *Secrets Manager* hỗ trợ rotation. *SSM Parameter Store* cho config. *Session Manager* thay cho SSH mở port 22.

== Well-Architected
Sáu pillar: operational excellence, security, reliability, performance efficiency, cost optimization, sustainability.

== Cost
- Tag theo team và service, đặt budget và anomaly detection.
- Right-size trước, rồi mới mua Savings Plans hoặc Reserved.
- Tắt môi trường dev ngoài giờ, đặt log retention.
- Xem NAT, data transfer, EBS không gắn, snapshot cũ.

= Lộ trình lab
+ IAM, budget alert, CLI với credential ngắn hạn.
+ Dựng VPC 2 AZ bằng Terraform.
+ Deploy container lên ECS sau ALB.
+ Thêm RDS, S3, SQS worker.
+ Alarm, dashboard, restore thử database.
+ `terraform destroy` môi trường lab để tránh tốn tiền.
