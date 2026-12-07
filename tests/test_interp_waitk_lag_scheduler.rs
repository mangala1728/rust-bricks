use rust_bricks::interp_waitk_lag_scheduler::interp_schedule_action;

#[test]
fn golden_cases() {
    // empty buffer → HOLD
    assert_eq!(
        interp_schedule_action(0, 5, 1_000, 1_500, 3_000, 0),
        Some((0, 0))
    );

    // not enough tokens, no punctuation, not timed‑out → HOLD
    assert_eq!(
        interp_schedule_action(3, 5, 1_000, 1_800, 3_000, 0),
        Some((0, 800))
    );

    // timeout dominates everything → FORCE_FLUSH
    assert_eq!(
        interp_schedule_action(2, 5, 1_000, 4_000, 3_000, 1),
        Some((2, 3_000))
    );

    // natural clause punctuation → FLUSH_CLAUSE
    assert_eq!(
        interp_schedule_action(2, 5, 1_000, 2_200, 3_000, 1),
        Some((1, 1_200))
    );

    // wait‑k reached → FLUSH_CLAUSE
    assert_eq!(
        interp_schedule_action(5, 5, 1_000, 2_500, 3_000, 0),
        Some((1, 1_500))
    );

    // illegal inputs → None
    assert!(interp_schedule_action(2, 5, 2_000, 1_500, 3_000, 0).is_none());
    assert!(interp_schedule_action(2, 0, 1_000, 1_500, 3_000, 0).is_none());
    assert!(interp_schedule_action(2, 5, 1_000, 1_500, 199, 0).is_none());
    assert!(interp_schedule_action(2, 5, 1_000, 1_500, 3_000, 2).is_none());
}
