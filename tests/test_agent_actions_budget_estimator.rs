use rust_bricks::agent_actions_budget_estimator::actions_budget_verdict;

#[test]
fn golden_values() {
    // <50% ok; exactly 50% → watch
    assert_eq!(actions_budget_verdict(0, 2000, 0), Some(0));
    assert_eq!(actions_budget_verdict(999, 2000, 0), Some(0));
    assert_eq!(actions_budget_verdict(1000, 2000, 0), Some(1));

    // exactly 80% → watch; just over 80% → warn
    assert_eq!(actions_budget_verdict(1600, 2000, 0), Some(1));
    assert_eq!(actions_budget_verdict(1601, 2000, 0), Some(2));

    // just before 100% → warn; exactly 100% → exhausted
    assert_eq!(actions_budget_verdict(1999, 2000, 0), Some(2));
    assert_eq!(actions_budget_verdict(2000, 2000, 0), Some(3));
    assert_eq!(actions_budget_verdict(2500, 2000, 0), Some(3));

    // projected extra pushes over 80%
    assert_eq!(actions_budget_verdict(1500, 2000, 101), Some(2));
    assert_eq!(actions_budget_verdict(1500, 2000, 100), Some(1));

    // different quota: 3000, 80% = 2400
    assert_eq!(actions_budget_verdict(2400, 3000, 0), Some(1));
    assert_eq!(actions_budget_verdict(2401, 3000, 0), Some(2));

    // illegal boundaries → None
    assert!(actions_budget_verdict(0, 0, 0).is_none());
    assert!(actions_budget_verdict(100_001, 2000, 0).is_none());
    assert!(actions_budget_verdict(0, 100_001, 0).is_none());
    assert!(actions_budget_verdict(0, 2000, 100_001).is_none());
}
