// 本檔由 cloud_farmer 依 specs/gate_mutant_kill_bp.md 的 ```golden 區塊自動產生：預期值只能改規格書，不得手改本檔。
use rust_bricks::gate_mutant_kill_bp::*;

#[test]
fn golden_vectors_from_spec() {
    assert!(mutant_kill_bp(0, 10) == Some(0), "spec golden vector #1");
    assert!(mutant_kill_bp(10, 10) == Some(10000), "spec golden vector #2");
    assert!(mutant_kill_bp(1, 3) == Some(3333), "spec golden vector #3");
    assert!(mutant_kill_bp(2, 3) == Some(6666), "spec golden vector #4");
    assert!(mutant_kill_bp(1, 6) == Some(1666), "spec golden vector #5");
    assert!(mutant_kill_bp(1, 7) == Some(1428), "spec golden vector #6");
    assert!(mutant_kill_bp(3, 7) == Some(4285), "spec golden vector #7");
    assert!(mutant_kill_bp(6, 7) == Some(8571), "spec golden vector #8");
    assert!(mutant_kill_bp(79, 80) == Some(9875), "spec golden vector #9");
    assert!(mutant_kill_bp(1, 2) == Some(5000), "spec golden vector #10");
    assert!(mutant_kill_bp(999999, 1000000) == Some(9999), "spec golden vector #11");
    assert!(mutant_kill_bp(1, 1000000) == Some(0), "spec golden vector #12");
    assert!(mutant_kill_bp(9999, 10000) == Some(9999), "spec golden vector #13");
    assert!(mutant_kill_bp(1000000, 1000000) == Some(10000), "spec golden vector #14");
    assert!(mutant_kill_bp(0, 0).is_none(), "spec golden vector #15");
    assert!(mutant_kill_bp(5, 0).is_none(), "spec golden vector #16");
    assert!(mutant_kill_bp(11, 10).is_none(), "spec golden vector #17");
    assert!(mutant_kill_bp(1000000, 999999).is_none(), "spec golden vector #18");
    assert!(mutant_kill_bp(1000001, 1000001).is_none(), "spec golden vector #19");
    assert!(mutant_kill_bp(0, 1000001).is_none(), "spec golden vector #20");
}
