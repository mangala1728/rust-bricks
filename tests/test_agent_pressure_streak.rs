use rust_bricks::agent_pressure_streak::pressure_streak_level;

/// Golden‑value test suite for `pressure_streak_level`.
#[test]
fn golden_values() {
    // limit = 5 (standard farmer setting)
    assert_eq!(pressure_streak_level(0, 5), Some(0));
    assert_eq!(pressure_streak_level(2, 5), Some(0));
    assert_eq!(pressure_streak_level(3, 5), Some(1));
    assert_eq!(pressure_streak_level(4, 5), Some(1));
    assert_eq!(pressure_streak_level(5, 5), Some(2));
    assert_eq!(pressure_streak_level(6, 5), Some(2));

    // tiny limits
    assert_eq!(pressure_streak_level(0, 1), Some(1));
    assert_eq!(pressure_streak_level(1, 1), Some(2));
    assert_eq!(pressure_streak_level(0, 2), Some(1));

    // other edge cases
    assert_eq!(pressure_streak_level(0, 3), Some(0));
    assert_eq!(pressure_streak_level(0, 4), Some(0));
    assert_eq!(pressure_streak_level(1_000_000, 1_000_000), Some(2));

    // illegal inputs → None
    assert!(pressure_streak_level(0, 0).is_none());
    assert!(pressure_streak_level(5, 0).is_none());
    assert!(pressure_streak_level(1_000_001, 5).is_none());
    assert!(pressure_streak_level(0, 1_000_001).is_none());
}
