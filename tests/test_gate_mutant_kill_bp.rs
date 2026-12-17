use rust_bricks::gate_mutant_kill_bp::mutant_kill_bp;

#[test]
fn golden_values() {
    // Valid edge cases
    assert_eq!(mutant_kill_bp(0, 10), Some(0));
    assert_eq!(mutant_kill_bp(10, 10), Some(10000));

    // Truncation (floor) checks
    assert_eq!(mutant_kill_bp(1, 3), Some(3333));
    assert_eq!(mutant_kill_bp(2, 3), Some(6666));
    assert_eq!(mutant_kill_bp(1, 6), Some(1666));
    assert_eq!(mutant_kill_bp(79, 80), Some(9875));
    assert_eq!(mutant_kill_bp(1, 2), Some(5000));
    assert_eq!(mutant_kill_bp(999_999, 1_000_000), Some(9999));

    // Invalid inputs → None
    assert!(mutant_kill_bp(0, 0).is_none());
    assert!(mutant_kill_bp(5, 0).is_none());
    assert!(mutant_kill_bp(11, 10).is_none());
    assert!(mutant_kill_bp(1_000_001, 1_000_001).is_none());
}
