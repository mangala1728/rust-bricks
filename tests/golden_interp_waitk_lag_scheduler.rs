// 本檔由 cloud_farmer 依 specs/interp_waitk_lag_scheduler.md 的 ```golden 區塊自動產生：預期值只能改規格書，不得手改本檔。
use rust_bricks::interp_waitk_lag_scheduler::*;

#[test]
fn golden_vectors_from_spec() {
    assert!(interp_schedule_action(0, 5, 1000, 1500, 3000, 0) == Some((0, 0)), "spec golden vector #1");
    assert!(interp_schedule_action(3, 5, 1000, 1800, 3000, 0) == Some((0, 800)), "spec golden vector #2");
    assert!(interp_schedule_action(2, 5, 1000, 4000, 3000, 1) == Some((2, 3000)), "spec golden vector #3");
    assert!(interp_schedule_action(2, 5, 1000, 2200, 3000, 1) == Some((1, 1200)), "spec golden vector #4");
    assert!(interp_schedule_action(5, 5, 1000, 2500, 3000, 0) == Some((1, 1500)), "spec golden vector #5");
    assert!(interp_schedule_action(1, 1, 1000, 1100, 200, 0) == Some((1, 100)), "spec golden vector #6");
    assert!(interp_schedule_action(500, 50, 0, 29_999, 30_000, 0) == Some((1, 29_999)), "spec golden vector #7");
    assert!(interp_schedule_action(2, 5, 2000, 1500, 3000, 0).is_none(), "spec golden vector #8");
    assert!(interp_schedule_action(2, 0, 1000, 1500, 3000, 0).is_none(), "spec golden vector #9");
    assert!(interp_schedule_action(2, 5, 1000, 1500, 199, 0).is_none(), "spec golden vector #10");
    assert!(interp_schedule_action(2, 5, 1000, 1500, 3000, 2).is_none(), "spec golden vector #11");
}
