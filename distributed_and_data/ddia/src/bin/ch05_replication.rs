//! Ch5 - Replication: followers lag behind the leader, so reads can go back in time.
//!
//! Deterministic simulation (no threads): we decide exactly when each follower
//! applies the replication log, to make the anomalies reproducible.

use std::collections::HashMap;

#[derive(Default)]
struct Node {
    data: HashMap<String, String>,
    /// How many log entries this node has applied
    applied: usize,
}

struct Cluster {
    leader: Node,
    followers: Vec<Node>,
    /// The replication log: ordered list of writes shipped from the leader
    log: Vec<(String, String)>,
}

impl Cluster {
    fn new(followers: usize) -> Self {
        Self {
            leader: Node::default(),
            followers: (0..followers).map(|_| Node::default()).collect(),
            log: Vec::new(),
        }
    }

    /// Writes go to the leader only. Returns the log position of this write
    fn write(&mut self, key: &str, value: &str) -> usize {
        self.leader.data.insert(key.into(), value.into());
        self.log.push((key.into(), value.into()));
        self.leader.applied = self.log.len();
        self.log.len()
    }

    /// One follower applies the next pending log entry (replication is async)
    fn catch_up_one(&mut self, follower: usize) {
        let node = &mut self.followers[follower];
        if let Some((key, value)) = self.log.get(node.applied) {
            node.data.insert(key.into(), value.into());
            node.applied += 1;
        }
    }

    fn read_follower(&self, follower: usize, key: &str) -> Option<&String> {
        self.followers[follower].data.get(key)
    }

    /// read-your-writes: a follower may serve the read only if it has already
    /// applied the user's last write. Otherwise fall back to the leader
    fn read_your_writes(
        &self,
        follower: usize,
        key: &str,
        my_last_write: usize,
    ) -> (Option<&String>, &'static str) {
        if self.followers[follower].applied >= my_last_write {
            (self.followers[follower].data.get(key), "follower")
        } else {
            (self.leader.data.get(key), "leader")
        }
    }
}

fn main() {
    let mut cluster = Cluster::new(2);

    // Alice posts a comment. The write is acknowledged by the leader
    let my_write = cluster.write("comment:42", "hello");

    // Replication is async: follower 0 has caught up, follower 1 has not
    cluster.catch_up_one(0);

    println!("== anomaly 1: not reading your own write ==");
    println!(
        "Alice reloads, load balancer picks follower 1 -> {:?}",
        cluster.read_follower(1, "comment:42")
    );
    println!("(her comment vanished!)");

    println!("\n== anomaly 2: time goes backwards (non-monotonic reads) ==");
    println!(
        "read #1 from follower 0 -> {:?}",
        cluster.read_follower(0, "comment:42")
    );
    println!(
        "read #2 from follower 1 -> {:?}",
        cluster.read_follower(1, "comment:42")
    );

    println!("\n== fix: read-your-writes (track your last write position) ==");
    let (value, source) = cluster.read_your_writes(1, "comment:42", my_write);
    println!("follower 1 is behind -> served by {source}: {value:?}");

    cluster.catch_up_one(1);
    let (value, source) = cluster.read_your_writes(1, "comment:42", my_write);
    println!("follower 1 caught up -> served by {source}: {value:?}");
}
