struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

/// Walk the ticket list until the running total passes the winning ticket.
fn pick(tickets: &[u32], winner: u32) -> usize {
    let mut counter = 0;
    for (i, &t) in tickets.iter().enumerate() {
        counter += t;
        if counter > winner {
            return i;
        }
    }
    unreachable!("winner is always below the total")
}

fn pick_std(tickets: &[u32], winner: u32) -> usize {
    tickets
        .iter()
        .scan(0, |acc, &t| {
            *acc += t;
            Some(*acc)
        })
        .position(|acc| acc > winner)
        .unwrap()
}

fn main() {
    let tickets = [100, 50, 250]; // A gets 25%, B gets 12.5%, C gets 62.5%
    let total: u32 = tickets.iter().sum();
    let mut rng = XorShift(0x2545_F491_4F6C_DD1D);
    let mut wins = [0u32; 3];
    let draws = 100_000;
    for _ in 0..draws {
        let winner = (rng.next() % u64::from(total)) as u32;
        let i = pick(&tickets, winner);
        assert_eq!(i, pick_std(&tickets, winner));
        wins[i] += 1;
    }
    for (name, w) in ["A", "B", "C"].iter().zip(wins) {
        println!(
            "{name}: {:.1}% of the CPU",
            100.0 * f64::from(w) / f64::from(draws)
        );
    }
    // Lottery is only probabilistically fair. Stride scheduling makes it deterministic.
}
