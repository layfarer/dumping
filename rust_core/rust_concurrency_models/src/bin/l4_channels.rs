//! Lesson 4: message passing (CSP style pipeline) with backpressure.

use std::{sync::mpsc::sync_channel, thread};

fn main() {
    let (number_tx, number_rx) = sync_channel::<u32>(2);
    let (square_tx, square_rx) = sync_channel::<u32>(2);

    thread::scope(|s| {
        // Stage 1: produce. `send` blocks while the channel is full
        s.spawn(move || {
            for n in 1..=6 {
                number_tx.send(n).unwrap();
            }
        }); // dropping the sender closes the channel

        // Stage 2: transform
        s.spawn(move || {
            for n in number_rx {
                square_tx.send(n * n).unwrap();
            }
        });

        // Stage 3: consume
        for square in square_rx {
            println!("got {square}");
        }
    });
}
