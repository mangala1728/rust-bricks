use rust_bricks::interp_waitk_lag_scheduler::*;

#[test]
fn golden_vectors_interp_waitk_lag_scheduler() {
    // Empty buffer → HOLD, lag = 0
    assert_eq!(
        interp_schedule_action(0, 5, 1000, 1500, 3000, 0),
        Some((0, 0))
    );

    // Not enough tokens, no punctuation, not timed‑out → HOLD
    assert_eq!(
        interp_schedule_action(3, 5, 1000, 1800, 3000, 0),
        Some((0, 800))
    );

    // Timeout overrides everything → FORCE_FLUSH
    assert_eq!(
        interp_schedule_action(2, 5, 1000, 4000, 3000, 1),
        Some((2, 3000))
    );

    // Clause punctuation detected → FLUSH_CLAUSE
    assert_eq!(
        interp_schedule_action(2, 5, 1000, 2200, 3000, 1),
        Some((1, 1200))
    );

    // Token count reaches wait_k → FLUSH_CLAUSE
    assert_eq!(
        interp_schedule_action(5, 5, 1000, 2500, 3000, 0),
        Some((1, 1500))
    );

    // Edge of domain: minimal wait_k & max_lag, single token
    assert_eq!(
        interp_schedule_action(1, 1, 1000, 1100, 200, 0),
        Some((1, 100))
    );

    // Edge of domain: maximal buffered_tokens & wait_k, large timestamps
    assert_eq!(
        interp_schedule_action(500, 50, 0, 29_999, 30_000, 0),
        Some((1, 29_999))
    );

    // Invalid cases – should return None
    assert!(interp_schedule_action(2, 5, 2000, 1500, 3000, 0).is_none()); // time rollback
    assert!(interp_schedule_action(2, 0, 1000, 1500, 3000, 0).is_none()); // wait_k out of range
    assert!(interp_schedule_action(2, 5, 1000, 1500, 199, 0).is_none()); // max_lag too small
    assert!(interp_schedule_action(2, 5, 1000, 1500, 3000, 2).is_none()); // punct out of range
}
