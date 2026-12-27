//! Lesson 5: the actor model. One thread owns the state, others send messages.

use std::{
    sync::mpsc::{Sender, channel},
    thread,
};

enum Message {
    Deposit(u64),
    Withdraw { amount: u64, reply: Sender<bool> },
    Balance { reply: Sender<u64> },
}

fn spawn_account() -> Sender<Message> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        let mut balance = 0u64; // private state, no lock needed
        for message in rx {
            match message {
                Message::Deposit(amount) => balance += amount,
                Message::Withdraw { amount, reply } => {
                    let rest = balance.checked_sub(amount);
                    balance = rest.unwrap_or(balance);
                    let _ = reply.send(rest.is_some());
                }
                Message::Balance { reply } => {
                    let _ = reply.send(balance);
                }
            }
        }
    });
    tx
}

fn main() {
    let account = spawn_account();

    thread::scope(|s| {
        for _ in 0..4 {
            let account = account.clone();
            s.spawn(move || account.send(Message::Deposit(25)).unwrap());
        }
    });

    let (reply, response) = channel();
    account
        .send(Message::Withdraw { amount: 500, reply })
        .unwrap();
    println!("withdraw 500 ok? {}", response.recv().unwrap());

    let (reply, response) = channel();
    account.send(Message::Balance { reply }).unwrap();
    println!("balance = {}", response.recv().unwrap());
}
