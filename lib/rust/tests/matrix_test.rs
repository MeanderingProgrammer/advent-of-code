use aoc::prelude::*;

#[test]
fn test_rref() {
    let input = [
        vec![2.0, 1.0, -1.0, 8.0],
        vec![-3.0, -1.0, 2.0, -11.0],
        vec![-2.0, 1.0, 2.0, -3.0],
    ];
    let output = [
        vec![1.0, 0.0, 0.0, 2.0],
        vec![0.0, 1.0, 0.0, 3.0],
        vec![0.0, 0.0, 1.0, -1.0],
    ];

    let mut actual: Matrix = input.into_iter().collect();
    actual.rref(3);

    let expected: Matrix = output.into_iter().collect();

    assert!(
        actual
            .iter()
            .flatten()
            .zip(expected.iter().flatten())
            .all(|(a, b)| (a - b).abs() < Matrix::EPSILON)
    );
}
