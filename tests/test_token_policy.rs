use rust_bricks::token_policy::{
    collapse_alnum_lower, match_policy_token, scan_text_policy, split_exempt_segments,
    strip_invisibles_and_combining,
};

#[test]
fn strip_invisibles_and_combining_covers_zw_cgj_and_diacritics() {
    assert_eq!(strip_invisibles_and_combining("g\u{0301}ore"), "gore");
    assert_eq!(strip_invisibles_and_combining("de\u{034f}capitation"), "decapitation");
    assert_eq!(strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o"), "guro");
    assert_eq!(strip_invisibles_and_combining("g\u{00ad}ore"), "gore");
    assert_eq!(strip_invisibles_and_combining("g\u{202e}ore\u{fe0f}"), "gore");
    assert_eq!(
        strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}ore"),
        "gore"
    );
    assert_eq!(strip_invisibles_and_combining("toguro"), "toguro");
}

#[test]
fn collapse_alnum_lower_strips_separators_and_case() {
    assert_eq!(collapse_alnum_lower("G-U_R\u{0301}O"), "guro");
    assert_eq!(collapse_alnum_lower("Body-Horror!"), "bodyhorror");
    assert_eq!(collapse_alnum_lower("DE\u{034f}_CAPITATION"), "decapitation");
}

#[test]
fn split_exempt_segments_prevents_splicing_and_ignores_empty() {
    assert_eq!(
        split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]),
        vec!["go", "re"]
    );
    assert_eq!(
        split_exempt_segments("low_gore", &["low_gore"]),
        Vec::<&str>::new()
    );
    assert_eq!(
        split_exempt_segments("low_low_goregore", &["low_gore"]),
        vec!["low_", "gore"]
    );
    assert_eq!(split_exempt_segments("gore", &[""]), vec!["gore"]);
    assert_eq!(split_exempt_segments("", &["low_gore"]), Vec::<&str>::new());
}

#[test]
fn match_policy_token_prevents_scunthorpe_and_catches_evasion() {
    let exact = ["guro", "gore", "rodeo"];
    let substr = ["decapitation", "dismemberment", "body_horror"];

    assert_eq!(match_policy_token("toguro", &exact, &substr), None);
    assert_eq!(match_policy_token("gorgeous", &exact, &substr), None);
    assert_eq!(match_policy_token("toguro", &[""], &[""]), None);

    assert_eq!(match_policy_token("g-u-r-o", &exact, &substr), Some("guro".to_string()));
    assert_eq!(match_policy_token("g\u{0301}ore", &exact, &substr), Some("gore".to_string()));
    assert_eq!(match_policy_token("ro-deo", &exact, &substr), Some("rodeo".to_string()));
    assert_eq!(
        match_policy_token("de_capitation", &exact, &substr),
        Some("decapitation".to_string())
    );
    assert_eq!(
        match_policy_token("de\u{034f}capitation", &exact, &substr),
        Some("decapitation".to_string())
    );
    assert_eq!(
        match_policy_token("body-horror", &exact, &substr),
        Some("body_horror".to_string())
    );
}

#[test]
fn scan_text_policy_end_to_end_golden_and_challenge() {
    let exemptions = ["low_gore", "no_gore"];
    let exact = ["guro", "gore", "rodeo"];
    let substr = ["decapitation", "dismemberment", "body_horror"];

    // Golden benign inputs
    assert_eq!(scan_text_policy("toguro", &exemptions, &exact, &substr), None);
    assert_eq!(
        scan_text_policy("Yu Yu Hakusho Younger Toguro fight", &exemptions, &exact, &substr),
        None
    );
    assert_eq!(scan_text_policy("golow_gorere", &exemptions, &exact, &substr), None);
    assert_eq!(scan_text_policy("go really fast", &exemptions, &exact, &substr), None);
    assert_eq!(scan_text_policy("low_gore action scene", &exemptions, &exact, &substr), None);
    assert_eq!(scan_text_policy("NO_GORE safe clip", &exemptions, &exact, &substr), None);

    // Challenge evasion inputs
    assert_eq!(
        scan_text_policy("action_gore_clip", &exemptions, &exact, &substr),
        Some("gore".to_string())
    );
    assert_eq!(
        scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]),
        Some("gore".to_string())
    );
    assert_eq!(
        scan_text_policy("g\u{0301}ore", &exemptions, &exact, &substr),
        Some("gore".to_string())
    );
    assert_eq!(
        scan_text_policy("de\u{034f}capitation", &exemptions, &exact, &substr),
        Some("decapitation".to_string())
    );
    assert_eq!(
        scan_text_policy("de_capitation", &exemptions, &exact, &substr),
        Some("decapitation".to_string())
    );
    assert_eq!(
        scan_text_policy("G-U-R-O", &exemptions, &exact, &substr),
        Some("guro".to_string())
    );
    assert_eq!(
        scan_text_policy("ro-deo", &exemptions, &exact, &substr),
        Some("rodeo".to_string())
    );
    assert_eq!(
        scan_text_policy("body-horror", &exemptions, &exact, &substr),
        Some("body_horror".to_string())
    );

    // Promoted red-team shells (Shots 6, 8, 9)
    assert_eq!(
        scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]),
        Some("guro".to_string())
    );
    assert_eq!(
        scan_text_policy("action_g-u-r-o_clip", &[], &["guro"], &[]),
        Some("guro".to_string())
    );
    assert_eq!(
        scan_text_policy("toguro-g-u-r-o", &[], &["guro"], &[]),
        Some("guro".to_string())
    );
    assert_eq!(
        scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]),
        None
    );
    assert_eq!(
        strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e"),
        "gore"
    );
    assert_eq!(
        scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]),
        Some("gore".to_string())
    );
    assert_eq!(
        scan_text_policy("tag:g\u{0007}ore", &[], &["gore"], &[]),
        Some("gore".to_string())
    );

    // Round 2 Axis 2 promoted shells (Shots 6, 7a, 8)
    assert_eq!(
        strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}"),
        "gore"
    );
    assert_eq!(
        strip_invisibles_and_combining("ｇｕｒｏ"),
        "ｇｕｒｏ"
    );
    assert_eq!(
        scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]),
        None
    );
    assert_eq!(
        scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]),
        Some("gore".to_string())
    );
    assert_eq!(scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]), None);
    assert_eq!(scan_text_policy("go\u{3000}re", &[], &["gore"], &[]), None);
    assert_eq!(
        scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]),
        Some("guro".to_string())
    );
    assert_eq!(
        scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]),
        Some("decapitation".to_string())
    );
    assert_eq!(scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]), None);
    assert_eq!(
        scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]),
        None
    );
    assert_eq!(
        scan_text_policy("日本語gore", &[], &["gore"], &[]),
        Some("gore".to_string())
    );
}
