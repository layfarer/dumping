mod domain;
mod log;

use domain::{Account, Command};
use rdkafka::{
    consumer::{Consumer, StreamConsumer},
    ClientConfig, Message,
};
use std::{collections::HashMap, env};

const USAGE: &str = "usage:
  cargo run -- cmd open <id> <owner>      # WRITE side: command -> event
  cargo run -- cmd deposit <id> <amount>
  cargo run -- cmd withdraw <id> <amount>
  cargo run -- history <id>               # đọc log, in lại từng bước của state
  cargo run -- project                    # READ side: consumer dựng read model (Ctrl-C để dừng)";

#[tokio::main]
async fn main() -> Result<(), String> {
    let a: Vec<String> = env::args().collect();
    let arg = |i: usize| a.get(i).map(String::as_str).unwrap_or("");
    match arg(1) {
        "cmd" => handle_command(arg(2), arg(3), arg(4)).await,
        "history" => history(arg(2)),
        "project" => project().await,
        _ => Ok(eprintln!("{USAGE}")),
    }
}

/// WRITE SIDE: rehydrate -> decide -> append
async fn handle_command(kind: &str, id: &str, param: &str) -> Result<(), String> {
    let num = || {
        param
            .parse::<u64>()
            .map_err(|_| "amount must be a number".to_string())
    };
    let cmd = match kind {
        "open" => Command::Open(param.to_string()),
        "deposit" => Command::Deposit(num()?),
        "withdraw" => Command::Withdraw(num()?),
        _ => return Err(USAGE.into()),
    };

    let events = log::load_events(id)?; // 1. đọc lịch sử từ Kafka
    let mut acct = Account::replay(&events); // 2. dựng state hiện tại
    let event = acct.decide(cmd)?; // 3. kiểm tra luật (có thể từ chối)
    let p = log::producer();
    let (part, off) = log::append(&p, id, &event).await?; // 4. ghi sự thật mới vào log
    acct.apply(&event);

    println!("OK  {event:?}  -> partition {part}, offset {off}");
    println!(
        "    state now: {acct:?}  (from {} past events + 1 new)",
        events.len()
    );
    Ok(())
}

/// Event log = audit trail: xem state thay đổi qua từng event.
fn history(id: &str) -> Result<(), String> {
    let mut acct = Account::default();
    for (i, e) in log::load_events(id)?.iter().enumerate() {
        acct.apply(e);
        println!("#{i} {e:?}  =>  balance {}", acct.balance);
    }
    Ok(())
}

/// READ SIDE (CQRS): 1 consumer đọc log và duy trì "read model" riêng.
/// Đổi GROUP => consumer group mới => đọc lại từ đầu => dựng lại view từ số 0.
async fn project() -> Result<(), String> {
    let group = env::var("GROUP").unwrap_or("balance-projection".into());
    let c: StreamConsumer = ClientConfig::new()
        .set("bootstrap.servers", log::brokers())
        .set("group.id", &group)
        .set("auto.offset.reset", "earliest") // group mới -> đọc từ đầu log
        .set("enable.auto.commit", "true") // nhớ offset đã xử lý -> restart không đọc lại từ đầu
        .create()
        .map_err(|e| e.to_string())?;
    c.subscribe(&[log::TOPIC]).map_err(|e| e.to_string())?;
    println!("projection group='{group}' started...");

    let mut view: HashMap<String, Account> = HashMap::new(); // read model (in-memory)
    loop {
        let m = c.recv().await.map_err(|e| e.to_string())?;
        let key = String::from_utf8_lossy(m.key().unwrap_or_default()).to_string();
        let Ok(e) = serde_json::from_slice(m.payload().unwrap_or_default()) else {
            continue;
        };
        let acct = view.entry(key.clone()).or_default();
        acct.apply(&e);
        let balance = acct.balance; // copy out: ends the mutable borrow of `view`
        println!(
            "p{}@{:<3} {key:<8} {e:?}  =>  balance {balance}   | accounts in view: {}",
            m.partition(),
            m.offset(),
            view.len()
        );
    }
}
