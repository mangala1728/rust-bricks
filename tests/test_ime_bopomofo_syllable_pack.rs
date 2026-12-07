// ## Map
// Role: Verify the correctness of the Bopomofo syllable pack/unpack and
//       the slot‑wise apply_key state machine.
// Inputs: Various valid and invalid parameter combinations.
// Outputs: Boolean test results (assertions).

use rust_bricks::ime_bopomofo_syllable_pack::*;

#[test]
fn golden_basic_pack_unpack() {
    // Empty syllable
    assert_eq!(bopomofo_pack(0, 0, 0, 0), Some(0));
    assert_eq!(bopomofo_unpack(0), Some((0, 0, 0, 0)));

    // Precise bit‑shift verification
    // 1<<9 = 512, 2<<7 = 256, 3<<3 = 24, tone = 4 => 796
    assert_eq!(bopomofo_pack(1, 2, 3, 4), Some(796));
    assert_eq!(bopomofo_unpack(796), Some((1, 2, 3, 4)));
}

#[test]
fn golden_apply_key_sequence() {
    // Random order input: final → initial → medial → tone
    let s1 = bopomofo_apply_key(0, 2, 3).unwrap(); // set final_rhyme = 3
    let s2 = bopomofo_apply_key(s1, 0, 1).unwrap(); // set initial = 1
    let s3 = bopomofo_apply_key(s2, 1, 2).unwrap(); // set medial = 2
    let result = bopomofo_apply_key(s3, 3, 4).unwrap(); // set tone = 4
    assert_eq!(result, 796);
}

#[test]
fn golden_overwrite_same_slot() {
    // Change tone from 4 to 5 (light tone)
    assert_eq!(bopomofo_apply_key(796, 3, 5), Some(797));
}

#[test]
fn golden_invalid_inputs() {
    // Out‑of‑range domain values
    assert!(bopomofo_pack(22, 0, 0, 0).is_none());
    assert!(bopomofo_pack(0, 4, 0, 0).is_none());
    assert!(bopomofo_pack(0, 0, 14, 0).is_none());
    assert!(bopomofo_pack(0, 0, 0, 6).is_none());

    // Invalid packed values
    assert!(bopomofo_unpack(16_384).is_none());
    // 6 = 0b0000_0000_0000_0110 → tone=6 (invalid)
    assert!(bopomofo_unpack(6).is_none());

    // Invalid slot_kind / value for apply_key
    assert!(bopomofo_apply_key(0, 4, 1).is_none());
    assert!(bopomofo_apply_key(0, 1, 4).is_none()); // medial max = 3
}
