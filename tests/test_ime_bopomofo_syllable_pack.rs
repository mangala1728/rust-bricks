use rust_bricks::ime_bopomofo_syllable_pack::*;

#[test]
fn golden_basic_pack_unpack() {
    // 空音節恆等
    assert_eq!(bopomofo_pack(0, 0, 0, 0), Some(0));
    assert_eq!(bopomofo_unpack(0), Some((0, 0, 0, 0)));
}

#[test]
fn golden_bit_offsets() {
    // initial=1 (1<<9=512), medial=2 (2<<7=256), final=3 (3<<3=24), tone=4 -> 796
    assert_eq!(bopomofo_pack(1, 2, 3, 4), Some(796));
    assert_eq!(bopomofo_unpack(796), Some((1, 2, 3, 4)));
}

#[test]
fn golden_apply_key_sequence() {
    // 亂序輸入自動歸位
    let s1 = bopomofo_apply_key(0, 2, 3).unwrap(); // set final
    let s2 = bopomofo_apply_key(s1, 0, 1).unwrap(); // set initial
    let s3 = bopomofo_apply_key(s2, 1, 2).unwrap(); // set medial
    assert_eq!(bopomofo_apply_key(s3, 3, 4), Some(796));
}

#[test]
fn golden_overwrite_same_slot() {
    // 把聲調 4 改為輕聲 5 -> 796 - 4 + 5 = 797
    assert_eq!(bopomofo_apply_key(796, 3, 5), Some(797));
}

#[test]
fn golden_invalid_inputs() {
    // pack domain violations
    assert!(bopomofo_pack(22, 0, 0, 0).is_none());
    assert!(bopomofo_pack(0, 4, 0, 0).is_none());
    assert!(bopomofo_pack(0, 0, 14, 0).is_none());
    assert!(bopomofo_pack(0, 0, 0, 6).is_none());

    // unpack domain violations
    assert!(bopomofo_unpack(16_384).is_none());
    // unpack that yields out‑of‑range fields (e.g., tone 6)
    assert!(bopomofo_unpack(6).is_none());

    // apply_key domain violations
    assert!(bopomofo_apply_key(0, 4, 1).is_none()); // invalid slot_kind
    assert!(bopomofo_apply_key(0, 1, 4).is_none()); // medial value > 3
}
