use rust_bricks::agent_pressure_streak::pressure_streak_level;

#[test]
fn golden_vectors_from_spec() {
    // ---- valid domain --------------------------------------------------------
    let valid_cases = [
        ((0u32, 5u32), Some(0)),
        ((2, 5), Some(0)),
        ((3, 5), Some(1)),
        ((4, 5), Some(1)),
        ((5, 5), Some(2)),
        ((6, 5), Some(2)),
        ((0, 1), Some(1)),
        ((1, 1), Some(2)),
        ((0, 2), Some(1)),
        ((0, 3), Some(1)),
        ((0, 4), Some(0)),
        ((1_000_000, 1_000_000), Some(2)),
    ];

    for &((streak, limit), expected) in &valid_cases {
        assert_eq!(
            pressure_streak_level(streak, limit),
            expected,
            "streak={}, limit={}",
            streak,
            limit
        );
    }

    // ---- illegal domain ------------------------------------------------------
    assert!(pressure_streak_level(0, 0).is_none());
    assert!(pressure_streak_level(5, 0).is_none());
    assert!(pressure_streak_level(1_000_001, 5).is_none());
    assert!(pressure_streak_level(0, 1_000_001).is_none());
}
