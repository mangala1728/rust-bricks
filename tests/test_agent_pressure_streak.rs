use rust_bricks::agent_pressure_streak::pressure_streak_level;

/// Verify every golden vector defined in the specification.
#[test]
fn golden_vectors_from_spec() {
    // limit = 5 (standard farmer setting)
    assert_eq!(pressure_streak_level(0, 5), Some(0));
    assert_eq!(pressure_streak_level(2, 5), Some(0));
    assert_eq!(pressure_streak_level(3, 5), Some(1));
    assert_eq!(pressure_streak_level(4, 5), Some(1));
    assert_eq!(pressure_streak_level(5, 5), Some(2));
    assert_eq!(pressure_streak_level(6, 5), Some(2));

    // small limits
    assert_eq!(pressure_streak_level(0, 1), Some(1));
    assert_eq!(pressure_streak_level(1, 1), Some(2));
    assert_eq!(pressure_streak_level(0, 2), Some(1));
    assert_eq!(pressure_streak_level(0, 3), Some(1));
    assert_eq!(pressure_streak_level(0, 4), Some(0));

    // extreme valid values
    assert_eq!(pressure_streak_level(1_000_000, 1_000_000), Some(2));

    // illegal / out‑of‑domain inputs
    assert!(pressure_streak_level(0, 0).is_none());
    assert!(pressure_streak_level(5, 0).is_none());
    assert!(pressure_streak_level(1_000_001, 5).is_none());
    assert!(pressure_streak_level(0, 1_000_001).is_none());
}
