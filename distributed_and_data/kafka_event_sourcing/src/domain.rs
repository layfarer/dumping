//! DOMAIN thuần túy: không biết Kafka là gì.
//!
//! Ý tưởng event sourcing trong 3 dòng:
//!   Command --decide(state)--> Event      (kiểm tra luật, có thể bị từ chối)
//!   Event   --apply(state)-->  State'     (chỉ ghi nhận sự thật, KHÔNG bao giờ fail)
//!   State   = fold(apply, events)         (state không lưu, luôn dựng lại từ log)

use serde::{Deserialize, Serialize};

/// Event = sự việc ĐÃ xảy ra (quá khứ, bất biến, append-only).
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type")]
pub enum Event {
    Opened { owner: String },
    Deposited { amount: u64 },
    Withdrawn { amount: u64 },
}

/// Command = ý định của người dùng (có thể bị từ chối).
pub enum Command {
    Open(String),
    Deposit(u64),
    Withdraw(u64),
}

#[derive(Default, Debug, Clone)]
pub struct Account {
    pub open: bool,
    pub owner: String,
    pub balance: u64,
}

impl Account {
    /// Quyết định: command này có hợp lệ với state hiện tại không?
    pub fn decide(&self, cmd: Command) -> Result<Event, String> {
        match cmd {
            Command::Open(_) if self.open => Err("account already open".into()),
            Command::Open(owner) => Ok(Event::Opened { owner }),
            _ if !self.open => Err("account not open".into()),
            Command::Deposit(0) | Command::Withdraw(0) => Err("amount must be > 0".into()),
            Command::Deposit(amount) => Ok(Event::Deposited { amount }),
            Command::Withdraw(a) if a > self.balance => {
                Err(format!("insufficient funds: balance {}, requested {a}", self.balance))
            }
            Command::Withdraw(amount) => Ok(Event::Withdrawn { amount }),
        }
    }

    /// Áp dụng sự thật đã xảy ra. Không validate: event đã nằm trong log là chuyện đã rồi.
    pub fn apply(&mut self, e: &Event) {
        match e {
            Event::Opened { owner } => {
                self.open = true;
                self.owner = owner.clone();
            }
            Event::Deposited { amount } => self.balance += amount,
            Event::Withdrawn { amount } => self.balance -= amount,
        }
    }

    /// Dựng lại state từ lịch sử (rehydrate).
    pub fn replay(events: &[Event]) -> Self {
        let mut a = Self::default();
        events.iter().for_each(|e| a.apply(e));
        a
    }
}
