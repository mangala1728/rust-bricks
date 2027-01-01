use rust_bricks::gate_mutant_kill_bp::*;

#[test]
fn test_golden_vectors() {
    assert_eq!(mutant_kill_bp(0, 10), Some(0));
    assert_eq!(mutant_kill_bp(10, 10), Some(10000));
    assert_eq!(mutant_kill_bp(1, 3), Some(3333));
    assert_eq!(mutant_kill_bp(2, 3), Some(6666));
    assert_eq!(mutant_kill_bp(1, 6), Some(1666));
    assert_eq!(mutant_kill_bp(1, 7), Some(1428));
    assert_eq!(mutant_kill_bp(3, 7), Some(4285));
    assert_eq!(mutant_kill_bp(6, 7), Some(8571));
    assert_eq!(mutant_kill_bp(79, 80), Some(9875));
    assert_eq!(mutant_kill_bp(1, 2), Some(5000));
    assert_eq!(mutant_kill_bp(999999, 1000000), Some(9999));
    assert_eq!(mutant_kill_bp(1, 1000000), Some(0));
    assert_eq!(mutant_kill_bp(9999, 10000), Some(9999));
    assert_eq!(mutant_kill_bp(1000000, 1000000), Some(10000));
    assert_eq!(mutant_kill_bp(0, 0), None);
    assert_eq!(mutant_kill_bp(5, 0), None);
    assert_eq!(mutant_kill_bp(11, 10), None);
    assert_eq!(mutant_kill_bp(1000000, 999999), None);
    assert_eq!(mutant_kill_bp(1000001, 1000001), None);
    assert_eq!(mutant_kill_bp(0, 1000001), None);
}

#[test]
fn test_exact_floor_division_kills_rounding_mutants() {
    // 2/3 * 10000 = 6666.666... 若四捨五入得 6667，無條件捨去必為 6666
    assert_eq!(mutant_kill_bp(2, 3), Some(6666));
    // 1/6 * 10000 = 1666.666... 若四捨五入得 1667，無條件捨去必為 1666
    assert_eq!(mutant_kill_bp(1, 6), Some(1666));
    // 1/7 * 10000 = 1428.571... 若四捨五入得 1429，無條件捨去必為 1428
    assert_eq!(mutant_kill_bp(1, 7), Some(1428));
    // 3/7 * 10000 = 4285.714... 若四捨五入得 4286，無條件捨去必為 4285
    assert_eq!(mutant_kill_bp(3, 7), Some(4285));
    // 6/7 * 10000 = 8571.428... 若四捨五入得 8572，無條件捨去必為 8571
    assert_eq!(mutant_kill_bp(6, 7), Some(8571));
    // 1/1000000 * 10000 = 0.01 若進位或四捨五入得 1，無條件捨去必為 0
    assert_eq!(mutant_kill_bp(1, 1_000_000), Some(0));
}

#[test]
fn test_boundary_domain_extremes() {
    // 最小合法分母
    assert_eq!(mutant_kill_bp(0, 1), Some(0));
    assert_eq!(mutant_kill_bp(1, 1), Some(10000));
    assert_eq!(mutant_kill_bp(2, 1), None);

    // 最大合法總量
    assert_eq!(mutant_kill_bp(0, 1_000_000), Some(0));
    assert_eq!(mutant_kill_bp(500_000, 1_000_000), Some(5000));
    assert_eq!(mutant_kill_bp(1_000_000, 1_000_000), Some(10000));

    // 守衛邊界突變防護 (殺死 > 改 >= 或邊界偏移)
    assert_eq!(mutant_kill_bp(1_000_001, 1_000_000), None);
    assert_eq!(mutant_kill_bp(1_000_000, 1_000_001), None);
    assert_eq!(mutant_kill_bp(1, 0), None);
    assert_eq!(mutant_kill_bp(0, 0), None);
}
