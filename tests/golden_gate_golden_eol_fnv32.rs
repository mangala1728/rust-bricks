// 本檔由 cloud_farmer 依 specs/gate_golden_eol_fnv32.md 的 ```golden 區塊自動產生：預期值只能改規格書，不得手改本檔。
use rust_bricks::gate_golden_eol_fnv32::*;

#[test]
fn golden_vectors_from_spec() {
    assert!(golden_eol_fnv32(b"") == 2166136261, "spec golden vector #1");
    assert!(golden_eol_fnv32(b"a") == 3826002220, "spec golden vector #2");
    assert!(golden_eol_fnv32(b"a\n") == 623167186, "spec golden vector #3");
    assert!(golden_eol_fnv32(b"a\r\n") == 623167186, "spec golden vector #4");
    assert!(golden_eol_fnv32(b"a\r") == 623167186, "spec golden vector #5");
    assert!(golden_eol_fnv32(b"a\rb") == 686081808, "spec golden vector #6");
    assert!(golden_eol_fnv32(b"a\r\nb") == 686081808, "spec golden vector #7");
    assert!(golden_eol_fnv32(b"ab\r\ncd\n") == 4155845815, "spec golden vector #8");
    assert!(golden_eol_fnv32(b"\r\n\r\n") == 2274317941, "spec golden vector #9");
    assert!(golden_eol_fnv32(b"\n\n") == 2274317941, "spec golden vector #10");
}
