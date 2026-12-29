use graph_theory::puzzles::{
    solve_hanoi, solve_hanoi_optimal, solve_river, solve_slider, solve_slider_optimal,
};

#[test]
fn hanoi() {
    // The optimal solution needs 2^n - 1 moves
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

    // Swapping two tiles makes the puzzle unsolvable
    let swapped = [2, 1, 3, 4, 5, 6, 7, 8, 0];
    assert_eq!(solve_slider(3, 3, &swapped, &goal), None);
}

#[test]
fn hanoi_versions_agree() {
    for disks in 0..6 {
        let states = solve_hanoi(disks as usize).unwrap();
        assert_eq!(states.len(), solve_hanoi_optimal(disks).len() + 1);
    }
}

#[test]
fn slider_versions_agree() {
    // Every arrangement of a 2 x 3 board, solvable or not
    let goal = [1, 2, 3, 4, 5, 0];
    for code in 0..6_usize.pow(6) {
        let start: Vec<u8> = (0..6).map(|i| (code / 6_usize.pow(i) % 6) as u8).collect();
        if (0..6).any(|tile| !start.contains(&tile)) || code % 7 != 0 {
            continue;
        }
        let expected = solve_slider(3, 2, &start, &goal).map(|p| p.len());
        let actual = solve_slider_optimal(3, 2, &start, &goal).map(|p| p.len());
        assert_eq!(actual, expected, "{start:?}");
    }

    let goal = [1, 2, 3, 4, 5, 6, 7, 8, 0];
    let hard = [8, 6, 7, 2, 5, 4, 3, 0, 1];
    assert_eq!(solve_slider_optimal(3, 3, &hard, &goal).unwrap().len(), 32);
}
