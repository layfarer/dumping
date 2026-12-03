//! Kafka đóng vai "event log": append-only, có thứ tự, đọc lại được từ đầu.
//!   - topic `account-events`, 3 partition
//!   - KEY = account_id  -> cùng account luôn vào cùng partition -> thứ tự theo account được giữ

use crate::domain::Event;
use rdkafka::{
    consumer::{BaseConsumer, Consumer},
    producer::{FutureProducer, FutureRecord},
    ClientConfig, Message, Offset, TopicPartitionList,
};
use std::{
    collections::HashMap,
    env,
    time::{Duration, Instant},
};

pub const TOPIC: &str = "account-events";

pub fn brokers() -> String {
    env::var("KAFKA_BROKERS").unwrap_or("localhost:9092".into())
}

pub fn producer() -> FutureProducer {
    ClientConfig::new()
        .set("bootstrap.servers", brokers())
        .set("enable.idempotence", "true") // retry không tạo event trùng
        .create()
        .expect("cannot create producer")
}

/// APPEND event vào log. Trả về (partition, offset) = "địa chỉ" vĩnh viễn của event.
pub async fn append(p: &FutureProducer, account_id: &str, e: &Event) -> Result<(i32, i64), String> {
    let payload = serde_json::to_string(e).map_err(|e| e.to_string())?;
    p.send(
        FutureRecord::to(TOPIC).key(account_id).payload(&payload),
        Duration::from_secs(5),
    )
    .await
    .map_err(|(err, _)| err.to_string())
}

/// REHYDRATE: đọc log từ đầu đến "cuối hiện tại", lọc event của 1 account.
/// (Kafka không có "query theo key" -> phải quét. Thực tế sẽ dùng snapshot/state store.)
pub fn load_events(account_id: &str) -> Result<Vec<Event>, String> {
    let c: BaseConsumer = ClientConfig::new()
        .set("bootstrap.servers", brokers())
        .set("group.id", "rehydrate-tmp") // bắt buộc có, nhưng ta không commit offset
        .set("enable.auto.commit", "false")
        .create()
        .map_err(|e| e.to_string())?;

    let md = c.fetch_metadata(Some(TOPIC), Duration::from_secs(5)).map_err(|e| e.to_string())?;
    let Some(topic) = md.topics().iter().find(|t| t.name() == TOPIC) else {
        return Ok(vec![]);
    };

    // Mỗi partition: đọc từ đầu tới offset cuối (high watermark - 1).
    let mut tpl = TopicPartitionList::new();
    let mut last_offset: HashMap<i32, i64> = HashMap::new();
    for p in topic.partitions() {
        let (low, high) = c
            .fetch_watermarks(TOPIC, p.id(), Duration::from_secs(5))
            .map_err(|e| e.to_string())?;
        tpl.add_partition_offset(TOPIC, p.id(), Offset::Beginning).map_err(|e| e.to_string())?;
        if high > low {
            last_offset.insert(p.id(), high - 1);
        }
    }
    c.assign(&tpl).map_err(|e| e.to_string())?;

    let mut events = vec![];
    let deadline = Instant::now() + Duration::from_secs(15);
    while !last_offset.is_empty() && Instant::now() < deadline {
        let Some(res) = c.poll(Duration::from_millis(500)) else { continue };
        let m = res.map_err(|e| e.to_string())?;
        if m.key() == Some(account_id.as_bytes()) {
            if let Some(payload) = m.payload() {
                events.push(serde_json::from_slice(payload).map_err(|e| e.to_string())?);
            }
        }
        if last_offset.get(&m.partition()) == Some(&m.offset()) {
            last_offset.remove(&m.partition()); // partition này đã đọc xong
        }
    }
    Ok(events)
}
