use rust_bricks::gate_golden_eol_fnv32::*;

#[test]
fn golden_vectors() {
    // (input, expected FNV‑1a 32‑bit hash after EOL normalisation)
    let cases: &[(&[u8], u32)] = &[
        (b"", 2166136261),
        (b"a", 3826002220),
        (b"a\n", 623167186),
        (b"a\r\n", 623167186),
        (b"a\r", 623167186),
        (b"a\rb", 686081808),
        (b"a\r\nb", 686081808),
        (b"ab\r\ncd\n", 4155845815),
        (b"\r\n\r\n", 2274317941),
        (b"\n\n", 2274317941),
    ];

    for &(input, expected) in cases {
        assert_eq!(
            golden_eol_fnv32(input),
            expected,
            "hash mismatch for input: {:?}",
            input
        );
    }
}
