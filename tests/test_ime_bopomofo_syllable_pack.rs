use rust_bricks::ime_bopomofo_syllable_pack::*;

#[test]
fn golden_vectors_from_spec() {
    // empty syllable
    assert_eq!(bopomofo_pack(0, 0, 0, 0), Some(0));
    assert_eq!(bopomofo_unpack(0), Some((0, 0, 0, 0)));

    // exact bit offsets
    assert_eq!(bopomofo_pack(1, 2, 3, 4), Some(796));
    assert_eq!(bopomofo_unpack(796), Some((1, 2, 3, 4)));

    // unordered input auto‑reposition
    let s1 = bopomofo_apply_key(0, 2, 3).unwrap();
    let s2 = bopomofo_apply_key(s1, 0, 1).unwrap();
    let s3 = bopomofo_apply_key(s2, 1, 2).unwrap();
    assert_eq!(bopomofo_apply_key(s3, 3, 4), Some(796));

    // overwrite same slot
    assert_eq!(bopomofo_apply_key(796, 3, 5), Some(797));

    // edge of domain
    assert_eq!(bopomofo_pack(21, 3, 13, 5), Some(11_245));
    assert_eq!(bopomofo_unpack(11_245), Some((21, 3, 13, 5)));
    assert_eq!(bopomofo_apply_key(11_245, 0, 21), Some(11_245));
    assert_eq!(bopomofo_apply_key(0, 3, 5), Some(5));

    // illegal domain rejection
    assert!(bopomofo_pack(22, 0, 0, 0).is_none());
    assert!(bopomofo_pack(0, 4, 0, 0).is_none());
    assert!(bopomofo_pack(0, 0, 14, 0).is_none());
    assert!(bopomofo_pack(0, 0, 0, 6).is_none());
    assert!(bopomofo_unpack(16_384).is_none());
    assert!(bopomofo_unpack(6).is_none()); // 6 decodes to tone=6 which is illegal
    assert!(bopomofo_apply_key(0, 4, 1).is_none());
    assert!(bopomofo_apply_key(0, 1, 4).is_none());
}
