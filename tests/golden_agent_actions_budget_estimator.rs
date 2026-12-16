// 本檔由 cloud_farmer 依 specs/agent_actions_budget_estimator.md 的 ```golden 區塊自動產生：預期值只能改規格書，不得手改本檔。
use rust_bricks::agent_actions_budget_estimator::*;

#[test]
fn golden_vectors_from_spec() {
    assert!(actions_budget_verdict(0, 2000, 0) == Some(0), "spec golden vector #1");
    assert!(actions_budget_verdict(999, 2000, 0) == Some(0), "spec golden vector #2");
    assert!(actions_budget_verdict(1000, 2000, 0) == Some(1), "spec golden vector #3");
    assert!(actions_budget_verdict(1600, 2000, 0) == Some(1), "spec golden vector #4");
    assert!(actions_budget_verdict(1601, 2000, 0) == Some(2), "spec golden vector #5");
    assert!(actions_budget_verdict(1999, 2000, 0) == Some(2), "spec golden vector #6");
    assert!(actions_budget_verdict(2000, 2000, 0) == Some(3), "spec golden vector #7");
    assert!(actions_budget_verdict(2500, 2000, 0) == Some(3), "spec golden vector #8");
    assert!(actions_budget_verdict(1500, 2000, 101) == Some(2), "spec golden vector #9");
    assert!(actions_budget_verdict(1500, 2000, 100) == Some(1), "spec golden vector #10");
    assert!(actions_budget_verdict(2400, 3000, 0) == Some(1), "spec golden vector #11");
    assert!(actions_budget_verdict(2401, 3000, 0) == Some(2), "spec golden vector #12");
    assert!(actions_budget_verdict(0, 0, 0).is_none(), "spec golden vector #13");
    assert!(actions_budget_verdict(100001, 2000, 0).is_none(), "spec golden vector #14");
    assert!(actions_budget_verdict(0, 100001, 0).is_none(), "spec golden vector #15");
    assert!(actions_budget_verdict(0, 2000, 100001).is_none(), "spec golden vector #16");
}
