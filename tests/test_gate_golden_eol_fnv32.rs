// ## Map
// Role: integration test for `gate_golden_eol_fnv32::golden_eol_fnv32`
// Inputs: various byte slices
// Outputs: asserted u32 hash values
// Invariants: pure Rust, no external crates, deterministic golden vectors

use rust_bricks::gate_golden_eol_fnv32::golden_eol_fnv32;

/// Helper to assert a single golden vector.
fn assert_golden(input: &[u8], expected: u32) {
    assert_eq!(golden_eol_fnv32(input), expected);
}

#[test]
fn golden_empty() {
    assert_golden(b"", 2166136261);
}

#[test]
fn golden_single_byte() {
    assert_golden(b"a", 3826002220);
}

#[test]
fn golden_lf_variants() {
    // LF
    assert_golden(b"a\n", 623167186);
    // CRLF → LF
    assert_golden(b"a\r\n", 623167186);
    // Lone CR → LF
    assert_golden(b"a\r", 623167186);
}

#[test]
fn golden_mixed_newlines() {
    // a\r b  (CR treated as LF)
    assert_golden(b"a\rb", 686081808);
    // a\r\nb (CRLF treated as LF)
    assert_golden(b"a\r\nb", 686081808);
}

#[test]
fn golden_multi_line() {
    // "ab\r\ncd\n" → "ab\ncd\n"
    assert_golden(b"ab\r\ncd\n", 4155845815);
}

#[test]
fn golden_double_newline() {
    // Two CRLFs → two LFs
    assert_golden(b"\r\n\r\n", 2274317941);
    // Two LFs (control)
    assert_golden(b"\n\n", 2274317941);
}
