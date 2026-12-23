use std::collections::VecDeque;

struct Stats {
    turnaround: f64,
    response: f64,
}

fn avg(xs: &[u32]) -> f64 {
    xs.iter().sum::<u32>() as f64 / xs.len() as f64
}

/// Run jobs to completion in the order given. All jobs arrive at t = 0.
/// `runtimes[i]` is the job id, so sorting a copy gives SJF.
fn run_in_order(runtimes: &[u32], order: &[usize]) -> Stats {
    let mut t = 0;
    let mut first = vec![0; runtimes.len()];
    let mut finish = vec![0; runtimes.len()];
    for &i in order {
        first[i] = t;
        t += runtimes[i];
        finish[i] = t;
    }
    Stats {
        turnaround: avg(&finish),
        response: avg(&first),
    }
}

fn fifo(runtimes: &[u32]) -> Stats {
    let order: Vec<usize> = (0..runtimes.len()).collect();
    run_in_order(runtimes, &order)
}

fn sjf(runtimes: &[u32]) -> Stats {
    let mut order: Vec<usize> = (0..runtimes.len()).collect();
    order.sort_by_key(|&i| runtimes[i]); // shortest job first
    run_in_order(runtimes, &order)
}

fn round_robin(runtimes: &[u32], quantum: u32) -> Stats {
    let n = runtimes.len();
    let mut remaining = runtimes.to_vec();
    let mut first: Vec<Option<u32>> = vec![None; n];
    let mut finish = vec![0; n];
    let mut queue: VecDeque<usize> = (0..n).collect();
    let mut t = 0;
    while let Some(i) = queue.pop_front() {
        first[i].get_or_insert(t); // only the first assignment counts
        let slice = remaining[i].min(quantum);
        t += slice;
        remaining[i] -= slice;
        if remaining[i] == 0 {
            finish[i] = t;
        } else {
            queue.push_back(i); // preempted, go to the back of the queue
        }
    }
    let first: Vec<u32> = first.into_iter().flatten().collect();
    Stats {
        turnaround: avg(&finish),
        response: avg(&first),
    }
}

fn main() {
    let jobs = [100, 10, 10]; // one long job in front of two short ones
    for (name, s) in [
        ("FIFO", fifo(&jobs)),
        ("SJF", sjf(&jobs)),
        ("RR q=1", round_robin(&jobs, 1)),
        ("RR q=10", round_robin(&jobs, 10)),
    ] {
        println!(
            "{name:8} turnaround = {:6.1}, response = {:5.1}",
            s.turnaround, s.response
        );
    }
    // FIFO suffers from the convoy effect. SJF minimizes turnaround.
    // RR gives the best response time but a worse turnaround.
}
