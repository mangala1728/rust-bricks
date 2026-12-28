// 本檔由 cargo run -- msa-gen 依 msa/token_policy.rs 與 specs/token_policy.md 的 ```golden 區塊自動產生，請勿手改。
#![allow(unused)]
#[path = "../msa/token_policy.rs"]
mod parts;
use rust_bricks::msa::*;

fn gauge_on_standard() -> Vec<usize> {
    use parts::standard::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

fn gauge_on_challenge_scunthorpe_substring_short() -> Vec<usize> {
    use parts::challenge_scunthorpe_substring_short::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

fn gauge_on_challenge_missing_combining_strip() -> Vec<usize> {
    use parts::challenge_missing_combining_strip::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

fn gauge_on_challenge_replace_splice_exempt() -> Vec<usize> {
    use parts::challenge_replace_splice_exempt::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

fn gauge_on_challenge_empty_pattern_bypass() -> Vec<usize> {
    use parts::challenge_empty_pattern_bypass::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

fn gauge_on_challenge_missing_separator_collapse() -> Vec<usize> {
    use parts::challenge_missing_separator_collapse::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

fn gauge_on_challenge_delimiter_prefix_bypass() -> Vec<usize> {
    use parts::challenge_delimiter_prefix_bypass::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

fn gauge_on_challenge_unsorted_exemptions() -> Vec<usize> {
    use parts::challenge_unsorted_exemptions::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

fn gauge_on_challenge_missing_unicode_tags_strip() -> Vec<usize> {
    use parts::challenge_missing_unicode_tags_strip::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

fn gauge_on_challenge_missing_extended_ignorable() -> Vec<usize> {
    use parts::challenge_missing_extended_ignorable::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

fn gauge_on_challenge_missing_hair_space_strip() -> Vec<usize> {
    use parts::challenge_missing_hair_space_strip::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

fn gauge_on_challenge_missing_fullwidth_fold() -> Vec<usize> {
    use parts::challenge_missing_fullwidth_fold::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

fn gauge_on_brick() -> Vec<usize> {
    use rust_bricks::token_policy::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0301}ore") == "gore")).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation")).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro")).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{00ad}ore") == "gore")).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore")).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore")).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore")).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore")).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ")).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("g\u{200a}ore") == "gore")).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_invisibles_and_combining("toguro") == "toguro")).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"])).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new())).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"])).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"])).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split_exempt_segments("gore", &[""]) == vec!["gore"])).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match_policy_token("toguro", &[""], &[""]) == None)).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None)).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None)).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(36); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(39); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(40); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None)).unwrap_or(false) { fails.push(41); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string()))).unwrap_or(false) { fails.push(42); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(43); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string()))).unwrap_or(false) { fails.push(44); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(45); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(46); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(47); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(48); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string()))).unwrap_or(false) { fails.push(49); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string()))).unwrap_or(false) { fails.push(50); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None)).unwrap_or(false) { fails.push(51); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None)).unwrap_or(false) { fails.push(52); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string()))).unwrap_or(false) { fails.push(53); }
    fails
}

#[test]
fn msa_token_policy() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let input = MsaInput {
        module: "token_policy".to_string(),
        tier: RiskTier::Strict,
        golden_total: 53,
        reference_ok: parts::standard_parts_ok(),
        standard_fails: gauge_on_standard(),
        challenges: vec![("challenge_scunthorpe_substring_short".to_string(), gauge_on_challenge_scunthorpe_substring_short()), ("challenge_missing_combining_strip".to_string(), gauge_on_challenge_missing_combining_strip()), ("challenge_replace_splice_exempt".to_string(), gauge_on_challenge_replace_splice_exempt()), ("challenge_empty_pattern_bypass".to_string(), gauge_on_challenge_empty_pattern_bypass()), ("challenge_missing_separator_collapse".to_string(), gauge_on_challenge_missing_separator_collapse()), ("challenge_delimiter_prefix_bypass".to_string(), gauge_on_challenge_delimiter_prefix_bypass()), ("challenge_unsorted_exemptions".to_string(), gauge_on_challenge_unsorted_exemptions()), ("challenge_missing_unicode_tags_strip".to_string(), gauge_on_challenge_missing_unicode_tags_strip()), ("challenge_missing_extended_ignorable".to_string(), gauge_on_challenge_missing_extended_ignorable()), ("challenge_missing_hair_space_strip".to_string(), gauge_on_challenge_missing_hair_space_strip()), ("challenge_missing_fullwidth_fold".to_string(), gauge_on_challenge_missing_fullwidth_fold())],
        tolerance_ratio_pct: None,
        brick_fails: Some(gauge_on_brick()),
        blind: Some(parts::blind_check(rust_bricks::token_policy::match_policy_token, 20000)),
    };
    std::panic::set_hook(hook);
    let line = result_line(&input);
    println!("{}", line);
    let gauge = gauge_verdict(&input);
    assert!(gauge != GaugeVerdict::Broken && gauge != GaugeVerdict::Redo, "量具不可信：{}", line);
    assert!(product_verdict(&input) != ProductVerdict::Reject, "產品拒收：{}", line);
}
