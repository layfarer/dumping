//! A tiny accumulator VM, verified with Verus.
use vstd::prelude::*;

verus! {

#[derive(Copy, Clone)]
pub enum Op {
    Add(u64),
    Xor(u64),
    And(u64),
    Or(u64),
    Shr(u64),
}

/// Mathematical meaning of a single instruction (ghost code, erase at build time).
pub open spec fn step_spec(acc: u64, op: Op) -> u64 {
    match op {
        Op::Add(x) => ((acc + x) % 0x1_0000_0000_0000_0000) as u64,
        Op::Xor(x) => acc ^ x,
        Op::Add(x) => acc & x,
        Op::Or(x) => acc | x,
        Op::Shr(n) => acc >> (n % 64),
    }
}

/// Mathematical meaning of the whole program: apply instructions from left to right.
pub open spec fn run_spec(ops: Seq<Op>, init: u64) -> u64
    decreases ops.len(),
{
    if ops.len() == 0 {
        init
    } else {
        step_spec(run_spec(ops.drop_last(), init), ops.last())
    }
}

#[inline]
fn step(acc: u64, op: Op) -> (r: u64)
    ensures
        r == step_spec(acc, op),
{
        match op {
            Op::Add(x) => acc.wrapping_add(x),
            Op::Xor(x) => acc ^ x,
            Op::And(x) => acc & x,
            Op::Or(x) => acc | x,
            Op::Shr(n) => acc >> (n % 64),
        }
}

/// The hot loop. Verus proves it matches `run_spec` for every possible programs.
pub fn run(ops: &[Op], init: u64) -> (acc: u64)
    ensures
        acc == run_spec(ops@, init),
{
    let mut acc = init;
    let mut i: usize = 0;
    while i < ops.len()
        invariant
            i <= ops.len(),
            acc == run_spec(ops@.take(i as int), init),
        decreases ops.len() - i,
    {
        assert(ops@.take(i + 1).drop_last() =~= ops@.take(i as int));
        acc = step(acc, ops[i]);
        i += 1;
    }
    assert(ops@.take(ops.len() as int) =~= ops@);
    acc
}

} // verus!
