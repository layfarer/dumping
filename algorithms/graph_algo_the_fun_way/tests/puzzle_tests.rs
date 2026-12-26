use graph::puzzles::{solve_hanoi, solve_river, solve_slider};

#[test]
fn hanoi() {
    assert_eq!(solve_hanoi(4).unwrap().len(), 16);
}

#[test]
fn river() {
    let path = solve_river().unwrap();
    assert_eq!(path.len(), 8);
    assert_eq!(path.last(), Some(&15));
}

#[test]
fn slider() {
    let goal = [1, 2, 3, 4, 5, 6, 7, 8, 0];
    let start = [1, 2, 3, 4, 5, 6, 0, 7, 8];
    assert_eq!(solve_slider(3, 3, &start, &goal).unwrap().len(), 3);

    let swapped = [2, 1, 3, 4, 5, 6, 7, 8, 0];
    assert_eq!(solve_slider(3, 3, &swapped, &goal), None);
}
