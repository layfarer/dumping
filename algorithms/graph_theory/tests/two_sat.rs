use graph_theory::search::{Literal, TwoSat};

#[test]
fn matches_brute_force() {
    let literals: Vec<Literal> = (0..3).flat_map(|v| [(v, true), (v, false)]).collect();
    let clauses: Vec<(Literal, Literal)> = (0..6)
        .flat_map(|i| (i..6).map(move |j| (i, j)))
        .map(|(i, j)| (literals[i], literals[j]))
        .collect();

    // A deterministic sample of clause subsets
    for seed in 0..20_000_u64 {
        let mask = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20;
        let chosen: Vec<_> = clauses
            .iter()
            .enumerate()
            .filter(|&(i, _)| mask & (1 << i) != 0 && (seed + i as u64).is_multiple_of(3))
            .map(|(_, &c)| c)
            .collect();

        let holds = |values: &[bool]| {
            chosen
                .iter()
                .all(|&((a, x), (b, y))| values[a] == x || values[b] == y)
        };
        let mut solver = TwoSat::new(3);
        for &(a, b) in &chosen {
            solver.add_clause(a, b);
        }

        let satisfiable = (0..8).any(|m| holds(&[m & 1 != 0, m & 2 != 0, m & 4 != 0]));
        match solver.solve() {
            Some(values) => assert!(holds(&values), "seed {seed}"),
            None => assert!(!satisfiable, "seed {seed}"),
        }
    }
}
