#[derive(Clone, Debug)]
enum Rec {
    Begin,
    Block { blk: usize, data: u8 },
    End, // the commit record
}

enum Op {
    Log(Rec),
    Apply(usize, u8), // checkpoint: write in place
    ClearLog,
}

struct Disk {
    blocks: [u8; 8],
    journal: Vec<Rec>,
}

impl Disk {
    /// Execute only the first `crash_at` operations, then "lose power".
    fn run(&mut self, ops: &[Op], crash_at: usize) {
        for op in ops.iter().take(crash_at) {
            match op {
                Op::Log(r) => self.journal.push(r.clone()),
                Op::Apply(blk, data) => self.blocks[*blk] = *data,
                Op::ClearLog => self.journal.clear(),
            }
        }
    }

    /// Redo recovery: replay the journal only if the commit record made it to disk.
    fn recover(&mut self) {
        if matches!(self.journal.last(), Some(Rec::End)) {
            for r in self.journal.clone() {
                if let Rec::Block { blk, data } = r {
                    self.blocks[blk] = data; // idempotent, so crashing during recovery is fine
                }
            }
        }
        self.journal.clear(); // an uncommitted transaction is simply discarded
    }
}

fn tx_ops(updates: &[(usize, u8)]) -> Vec<Op> {
    let mut ops = vec![Op::Log(Rec::Begin)];
    ops.extend(
        updates
            .iter()
            .map(|&(blk, data)| Op::Log(Rec::Block { blk, data })),
    );
    ops.push(Op::Log(Rec::End)); // commit point
    ops.extend(updates.iter().map(|&(blk, data)| Op::Apply(blk, data)));
    ops.push(Op::ClearLog);
    ops
}

fn main() {
    let updates = [(1, 10), (2, 20)]; // both blocks must change together
    let ops = tx_ops(&updates);

    for crash_at in 0..=ops.len() {
        let mut disk = Disk {
            blocks: [0; 8],
            journal: Vec::new(),
        };
        disk.run(&ops, crash_at);
        disk.recover();

        let state = (disk.blocks[1], disk.blocks[2]);
        let verdict = match state {
            (0, 0) => "old state",
            (10, 20) => "new state",
            _ => panic!("inconsistent state {state:?} after crash at op {crash_at}"),
        };
        println!("crash after {crash_at:2} ops -> {verdict}");
    }
    // The switch from old to new happens exactly when the End record is written.
}
