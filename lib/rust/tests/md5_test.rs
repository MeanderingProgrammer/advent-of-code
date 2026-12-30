use aoc::prelude::*;

#[test]
fn test_compute() {
    let input = "The quick brown fox jumps over the lazy dog";
    let expected = [0x9e107d9d, 0x372bb682, 0x6bd81d35, 0x42a419d6];
    assert_eq!(
        [expected; 8].map(Digest::from),
        Md5::from([input; 8]).compute()
    );
}
