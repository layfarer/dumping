use graph_theory::puzzles::solve_prisoners_and_guards;

#[test]
fn prisoners_and_guards() {
    let path = solve_prisoners_and_guards().unwrap();
    assert_eq!(path.len(), 12); // 11 crossings
    assert_eq!(path[11].to_string(), "0,0,R");
}
