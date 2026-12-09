// 本檔由 cloud_farmer 依 specs/ime_bopomofo_syllable_pack.md 的 ```golden 區塊自動產生：預期值只能改規格書，不得手改本檔。
use rust_bricks::ime_bopomofo_syllable_pack::*;

#[test]
fn golden_vectors_from_spec() {
    assert!(bopomofo_pack(0, 0, 0, 0) == Some(0), "spec golden vector #1");
    assert!(bopomofo_unpack(0) == Some((0, 0, 0, 0)), "spec golden vector #2");
    assert!(bopomofo_pack(1, 2, 3, 4) == Some(796), "spec golden vector #3");
    assert!(bopomofo_unpack(796) == Some((1, 2, 3, 4)), "spec golden vector #4");
    let s1 = bopomofo_apply_key(0, 2, 3).unwrap();
    let s2 = bopomofo_apply_key(s1, 0, 1).unwrap();
    let s3 = bopomofo_apply_key(s2, 1, 2).unwrap();
    assert!(bopomofo_apply_key(s3, 3, 4) == Some(796), "spec golden vector #5");
    assert!(bopomofo_apply_key(796, 3, 5) == Some(797), "spec golden vector #6");
    assert!(bopomofo_pack(21, 3, 13, 5) == Some(11_245), "spec golden vector #7");
    assert!(bopomofo_unpack(11_245) == Some((21, 3, 13, 5)), "spec golden vector #8");
    assert!(bopomofo_apply_key(11_245, 0, 21) == Some(11_245), "spec golden vector #9");
    assert!(bopomofo_apply_key(0, 3, 5) == Some(5), "spec golden vector #10");
    assert!(bopomofo_pack(22, 0, 0, 0).is_none(), "spec golden vector #11");
    assert!(bopomofo_pack(0, 4, 0, 0).is_none(), "spec golden vector #12");
    assert!(bopomofo_pack(0, 0, 14, 0).is_none(), "spec golden vector #13");
    assert!(bopomofo_pack(0, 0, 0, 6).is_none(), "spec golden vector #14");
    assert!(bopomofo_unpack(16_384).is_none(), "spec golden vector #15");
    assert!(bopomofo_unpack(6).is_none(), "spec golden vector #16");
    assert!(bopomofo_apply_key(0, 4, 1).is_none(), "spec golden vector #17");
    assert!(bopomofo_apply_key(0, 1, 4).is_none(), "spec golden vector #18");
}
