// 本檔由 cloud_farmer 依 specs/agent_pressure_streak.md 的 ```golden 區塊自動產生：預期值只能改規格書，不得手改本檔。
use rust_bricks::agent_pressure_streak::*;

#[test]
fn golden_vectors_from_spec() {
    assert!(pressure_streak_level(0, 5) == Some(0), "spec golden vector #1");
    assert!(pressure_streak_level(2, 5) == Some(0), "spec golden vector #2");
    assert!(pressure_streak_level(3, 5) == Some(1), "spec golden vector #3");
    assert!(pressure_streak_level(4, 5) == Some(1), "spec golden vector #4");
    assert!(pressure_streak_level(5, 5) == Some(2), "spec golden vector #5");
    assert!(pressure_streak_level(6, 5) == Some(2), "spec golden vector #6");
    assert!(pressure_streak_level(0, 1) == Some(1), "spec golden vector #7");
    assert!(pressure_streak_level(1, 1) == Some(2), "spec golden vector #8");
    assert!(pressure_streak_level(0, 2) == Some(1), "spec golden vector #9");
    assert!(pressure_streak_level(0, 3) == Some(1), "spec golden vector #10");
    assert!(pressure_streak_level(0, 4) == Some(0), "spec golden vector #11");
    assert!(pressure_streak_level(1000000, 1000000) == Some(2), "spec golden vector #12");
    assert!(pressure_streak_level(0, 0).is_none(), "spec golden vector #13");
    assert!(pressure_streak_level(5, 0).is_none(), "spec golden vector #14");
    assert!(pressure_streak_level(1000001, 5).is_none(), "spec golden vector #15");
    assert!(pressure_streak_level(0, 1000001).is_none(), "spec golden vector #16");
}
