// 本檔由 cloud_farmer 依 specs/token_policy.md 的 ```golden 區塊自動產生：預期值只能改規格書，不得手改本檔。
use rust_bricks::token_policy::*;

#[test]
fn golden_vectors_from_spec() {
    assert!(strip_invisibles_and_combining("g\u{0301}ore") == "gore", "spec golden vector #1");
    assert!(strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation", "spec golden vector #2");
    assert!(strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro", "spec golden vector #3");
    assert!(strip_invisibles_and_combining("g\u{00ad}ore") == "gore", "spec golden vector #4");
    assert!(strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore", "spec golden vector #5");
    assert!(strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore", "spec golden vector #6");
    assert!(strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore", "spec golden vector #7");
    assert!(strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore", "spec golden vector #8");
    assert!(strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ", "spec golden vector #9");
    assert!(strip_invisibles_and_combining("g\u{200a}ore") == "gore", "spec golden vector #10");
    assert!(strip_invisibles_and_combining("toguro") == "toguro", "spec golden vector #11");
    assert!(split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"], "spec golden vector #12");
    assert!(split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new(), "spec golden vector #13");
    assert!(split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"], "spec golden vector #14");
    assert!(split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"], "spec golden vector #15");
    assert!(split_exempt_segments("gore", &[""]) == vec!["gore"], "spec golden vector #16");
    assert!(match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None, "spec golden vector #17");
    assert!(match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()), "spec golden vector #18");
    assert!(match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()), "spec golden vector #19");
    assert!(match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()), "spec golden vector #20");
    assert!(match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()), "spec golden vector #21");
    assert!(match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()), "spec golden vector #22");
    assert!(match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()), "spec golden vector #23");
    assert!(match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()), "spec golden vector #24");
    assert!(match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()), "spec golden vector #25");
    assert!(match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()), "spec golden vector #26");
    assert!(match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()), "spec golden vector #27");
    assert!(match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()), "spec golden vector #28");
    assert!(match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()), "spec golden vector #29");
    assert!(match_policy_token("toguro", &[""], &[""]) == None, "spec golden vector #30");
    assert!(scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None, "spec golden vector #31");
    assert!(scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None, "spec golden vector #32");
    assert!(scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None, "spec golden vector #33");
    assert!(scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None, "spec golden vector #34");
    assert!(scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()), "spec golden vector #35");
    assert!(scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()), "spec golden vector #36");
    assert!(scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()), "spec golden vector #37");
    assert!(scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()), "spec golden vector #38");
    assert!(scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()), "spec golden vector #39");
    assert!(scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()), "spec golden vector #40");
    assert!(scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None, "spec golden vector #41");
    assert!(scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()), "spec golden vector #42");
    assert!(scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()), "spec golden vector #43");
    assert!(scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()), "spec golden vector #44");
    assert!(scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None, "spec golden vector #45");
    assert!(scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()), "spec golden vector #46");
    assert!(scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None, "spec golden vector #47");
    assert!(scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None, "spec golden vector #48");
    assert!(scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()), "spec golden vector #49");
    assert!(scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()), "spec golden vector #50");
    assert!(scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None, "spec golden vector #51");
    assert!(scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None, "spec golden vector #52");
    assert!(scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()), "spec golden vector #53");
}
