// ## Map
// Role: core/video_comic_layout_geom — Zero-dependency pure geometry, Kinsoku line-break, and subtitle CPS bricks.
// Inputs: Rectangles [x, y, w, h], halo px, char slices with [start, end], CJK/ASCII counts, duration_sec.
// Outputs: Validated rectangle booleans, finite overlap area Option<f64>, safe Kinsoku cut index, weighted CPS Option<f64>.
// Invariants: Zero external deps, zero unsafe, zero unwrap/expect/panic, zero recursion, nesting <= 2, Rule R09 @outputs/@domain.

const MAX_HALO_PX: f64 = 1_000_000.0;
const MAX_CPS_CHARS: usize = 100_000;
const MIN_DURATION_SEC: f64 = 0.1;
const MAX_DURATION_SEC: f64 = 60.0;

const NO_LINE_START: [char; 23] = [
    '，', '。', '、', '！', '？', '：', '；', '」', '』', '）', '》', '】', '…', '—', '.', ',', '!',
    '?', ':', ';', ')', ']', '}',
];

const NO_LINE_END: [char; 8] = ['「', '『', '（', '《', '【', '(', '[', '{'];

/// @outputs: 1
fn is_no_line_start(ch: char) -> bool {
    let mut i = 0_usize;
    while i < NO_LINE_START.len() {
        if NO_LINE_START[i] == ch {
            return true;
        }
        i += 1;
    }
    false
}

/// @outputs: 1
fn is_no_line_end(ch: char) -> bool {
    let mut i = 0_usize;
    while i < NO_LINE_END.len() {
        if NO_LINE_END[i] == ch {
            return true;
        }
        i += 1;
    }
    false
}

/// Validates a rectangle [x, y, w, h] for finite coords, positive size, and finite far edges.
/// @outputs: 1
pub fn comic_validate_rect(r: [f64; 4]) -> bool {
    let all_finite = r[0].is_finite() && r[1].is_finite() && r[2].is_finite() && r[3].is_finite();
    if !all_finite || r[2] <= 0.0 || r[3] <= 0.0 {
        return false;
    }
    let x2 = r[0] + r[2];
    let y2 = r[1] + r[3];
    x2.is_finite() && y2.is_finite()
}

/// Computes overlap area between rect `a` and `halo`-expanded rect `b`; fails closed with `None` on invalid inputs or overflow.
/// @outputs: 1
/// @domain: halo [0.0..1000000.0]
pub fn comic_rect_overlap_area(a: [f64; 4], b: [f64; 4], halo: f64) -> Option<f64> {
    if !comic_validate_rect(a) || !comic_validate_rect(b) {
        return None;
    }
    if !halo.is_finite() || halo < 0.0 || halo > MAX_HALO_PX {
        return None;
    }
    let ax2 = a[0] + a[2];
    let ay2 = a[1] + a[3];
    let bx1 = b[0] - halo;
    let by1 = b[1] - halo;
    let bx2 = b[0] + b[2] + halo;
    let by2 = b[1] + b[3] + halo;
    if !bx1.is_finite() || !by1.is_finite() || !bx2.is_finite() || !by2.is_finite() {
        return None;
    }
    let iw = ax2.min(bx2) - a[0].max(bx1);
    let ih = ay2.min(by2) - a[1].max(by1);
    if !iw.is_finite() || !ih.is_finite() {
        return None;
    }
    if iw <= 0.0 || ih <= 0.0 {
        return Some(0.0);
    }
    let area = iw * ih;
    if area.is_finite() {
        Some(area)
    } else {
        None
    }
}

/// Steps a line-break index backward to avoid Kinsoku prohibited line-start/line-end punctuation.
/// @outputs: 1
pub fn comic_apply_kinsoku_break(chars: &[char], start: usize, end: usize) -> usize {
    let len = chars.len();
    let s = start.min(len);
    let e = end.min(len);
    if s >= e {
        return s;
    }
    if e <= s.saturating_add(1) || e >= len {
        return e;
    }
    let mut cut = e;
    let mut steps = 0_usize;
    while cut > s + 1 && steps < len {
        if !is_no_line_start(chars[cut]) && !is_no_line_end(chars[cut - 1]) {
            return cut;
        }
        cut -= 1;
        steps += 1;
    }
    if is_no_line_start(chars[cut]) || is_no_line_end(chars[cut - 1]) {
        e
    } else {
        cut
    }
}

/// Computes weighted subtitle reading speed (CJK=1.0, ASCII=0.5) over a bounded duration.
/// @outputs: 1
/// @domain: cjk_count [0..100000]
/// @domain: ascii_count [0..100000]
/// @domain: duration_sec [0.1..60.0]
pub fn comic_compute_subtitle_cps_weighted(cjk_count: usize, ascii_count: usize, duration_sec: f64) -> Option<f64> {
    if cjk_count > MAX_CPS_CHARS || ascii_count > MAX_CPS_CHARS {
        return None;
    }
    if !duration_sec.is_finite() || duration_sec < MIN_DURATION_SEC || duration_sec > MAX_DURATION_SEC {
        return None;
    }
    let weight = (cjk_count as f64) + (ascii_count as f64) * 0.5;
    let cps = weight / duration_sec;
    if cps.is_finite() {
        Some(cps)
    } else {
        None
    }
}

/// Counts non-whitespace CJK vs ASCII characters in `text` and computes weighted subtitle CPS.
/// @outputs: 1
/// @domain: duration_sec [0.1..60.0]
pub fn comic_compute_subtitle_cps(text: &str, duration_sec: f64) -> Option<f64> {
    let mut cjk = 0_usize;
    let mut ascii = 0_usize;
    for ch in text.chars() {
        if ch.is_whitespace() {
            continue;
        }
        if ch.is_ascii() {
            ascii = ascii.saturating_add(1);
        } else {
            cjk = cjk.saturating_add(1);
        }
    }
    comic_compute_subtitle_cps_weighted(cjk, ascii, duration_sec)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_validate_rect_and_overflow() {
        assert!(comic_validate_rect([0.0, 0.0, 100.0, 50.0]));
        assert!(!comic_validate_rect([0.0, 0.0, 0.0, 50.0]));
        assert!(!comic_validate_rect([0.0, 0.0, -10.0, 50.0]));
        assert!(!comic_validate_rect([f64::NAN, 0.0, 10.0, 10.0]));
        assert!(!comic_validate_rect([1e308, 0.0, 1e308, 100.0]));
    }

    /// @outputs: 1
    #[test]
    fn test_overlap_area_and_halo() {
        assert_eq!(comic_rect_overlap_area([0.0, 0.0, 10.0, 10.0], [5.0, 5.0, 10.0, 10.0], 0.0), Some(25.0));
        assert_eq!(comic_rect_overlap_area([0.0, 0.0, 10.0, 10.0], [20.0, 0.0, 10.0, 10.0], 0.0), Some(0.0));
        assert_eq!(comic_rect_overlap_area([0.0, 0.0, 10.0, 10.0], [15.0, 0.0, 10.0, 10.0], 8.0), Some(30.0));
        assert_eq!(comic_rect_overlap_area([1e308, 0.0, 1e308, 10.0], [0.0, 0.0, 10.0, 10.0], 0.0), None);
        assert_eq!(comic_rect_overlap_area([0.0, 0.0, 10.0, 10.0], [0.0, 0.0, 10.0, 10.0], -1.0), None);
    }

    /// @outputs: 1
    #[test]
    fn test_kinsoku_multistep_and_fallback() {
        let chars: Vec<char> = "你好世界，歡迎光臨".chars().collect();
        let cut = comic_apply_kinsoku_break(&chars, 0, 4);
        assert_eq!(cut, 3);
        let chained: Vec<char> = "你好！？歡迎".chars().collect();
        assert_eq!(comic_apply_kinsoku_break(&chained, 0, 3), 1);
        let narrow: Vec<char> = "你！？好".chars().collect();
        assert_eq!(comic_apply_kinsoku_break(&narrow, 0, 2), 2);
        assert_eq!(comic_apply_kinsoku_break(&[], 0, 5), 0);
        assert_eq!(comic_apply_kinsoku_break(&['a', 'b', 'c', 'd'], 3, 1), 3);
    }

    /// @outputs: 1
    #[test]
    fn test_subtitle_cps_weighted_and_wrapper() {
        let cps = comic_compute_subtitle_cps("你好世界 24fps", 2.0);
        assert_eq!(cps, Some(3.25));
        assert_eq!(comic_compute_subtitle_cps_weighted(100_001, 0, 1.0), None);
        assert_eq!(comic_compute_subtitle_cps_weighted(10, 0, 0.05), None);
        assert_eq!(comic_compute_subtitle_cps_weighted(10, 0, 61.0), None);
        assert_eq!(comic_compute_subtitle_cps_weighted(10, 0, f64::NAN), None);
        for d in [0.1, 0.5, 1.0, 2.0, 10.0, 60.0] {
            let lo = comic_compute_subtitle_cps_weighted(10, 7, d);
            let hi = comic_compute_subtitle_cps_weighted(25, 7, d);
            assert!(lo.is_some() && hi.is_some() && lo <= hi);
        }
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    /// @outputs: 1
    #[kani::proof]
    fn proof_validate_rect_invariants() {
        let r: [f64; 4] = [kani::any(), kani::any(), kani::any(), kani::any()];
        let ok = comic_validate_rect(r);
        if ok {
            assert!(r[0].is_finite() && r[1].is_finite());
            assert!(r[2].is_finite() && r[3].is_finite());
            assert!(r[2] > 0.0 && r[3] > 0.0);
            assert!((r[0] + r[2]).is_finite() && (r[1] + r[3]).is_finite());
        }
        let bad = !r[0].is_finite() || !r[1].is_finite() || !r[2].is_finite() || !r[3].is_finite() || r[2] <= 0.0 || r[3] <= 0.0;
        if bad {
            assert!(!ok);
        }
    }

    /// @outputs: 1
    #[kani::proof]
    fn proof_overlap_area_fail_closed_and_nonnegative() {
        let a: [f64; 4] = [kani::any(), kani::any(), kani::any(), kani::any()];
        let b: [f64; 4] = [kani::any(), kani::any(), kani::any(), kani::any()];
        let halo: f64 = kani::any();
        let res = comic_rect_overlap_area(a, b, halo);
        if !comic_validate_rect(a) || !comic_validate_rect(b) || !halo.is_finite() || halo < 0.0 || halo > MAX_HALO_PX {
            assert!(res.is_none());
        }
        if let Some(area) = res {
            assert!(area.is_finite() && area >= 0.0);
        }
    }

    /// @outputs: 1
    #[kani::proof]
    fn proof_overlap_area_self_positive() {
        let x: f64 = kani::any();
        let y: f64 = kani::any();
        let w: f64 = kani::any();
        let h: f64 = kani::any();
        let halo: f64 = kani::any();
        kani::assume(x.is_finite() && x >= -1e6 && x <= 1e6);
        kani::assume(y.is_finite() && y >= -1e6 && y <= 1e6);
        kani::assume(w.is_finite() && w >= 1e-3 && w <= 1e6);
        kani::assume(h.is_finite() && h >= 1e-3 && h <= 1e6);
        kani::assume(halo.is_finite() && halo >= 0.0 && halo <= 1e3);
        let a = [x, y, w, h];
        let res = comic_rect_overlap_area(a, a, halo);
        assert!(res.is_some());
        if let Some(area) = res {
            assert!(area.is_finite() && area > 0.0);
        }
    }

    /// @outputs: 1
    #[kani::proof]
    fn proof_kinsoku_break_bounds_no_panic() {
        let chars: [char; 6] = [kani::any(), kani::any(), kani::any(), kani::any(), kani::any(), kani::any()];
        let start: usize = kani::any();
        let end: usize = kani::any();
        kani::assume(start <= 8 && end <= 8);
        let cut = comic_apply_kinsoku_break(&chars, start, end);
        assert!(cut <= 6);
        let s = start.min(6);
        let e = end.min(6);
        if s >= e {
            assert!(cut == s);
        } else {
            assert!(cut > s && cut <= e);
        }
    }

    /// @outputs: 1
    #[kani::proof]
    fn proof_kinsoku_break_honors_valid_cut() {
        let c0: char = kani::any();
        let c1: char = kani::any();
        let c2: char = kani::any();
        let idx: usize = kani::any();
        kani::assume(idx < NO_LINE_START.len());
        kani::assume(!is_no_line_end(c1) && !is_no_line_start(c2));
        let chars = [c0, c1, c2, NO_LINE_START[idx]];
        let cut = comic_apply_kinsoku_break(&chars, 0, 3);
        assert!(cut == 2);
        assert!(!is_no_line_start(chars[cut]) && !is_no_line_end(chars[cut - 1]));
    }

    /// @outputs: 1
    #[kani::proof]
    fn proof_cps_weighted_domain_and_finiteness() {
        let cjk: usize = kani::any();
        let ascii: usize = kani::any();
        let dur: f64 = kani::any();
        let res = comic_compute_subtitle_cps_weighted(cjk, ascii, dur);
        let out_dom = cjk > MAX_CPS_CHARS || ascii > MAX_CPS_CHARS || !dur.is_finite() || dur < MIN_DURATION_SEC || dur > MAX_DURATION_SEC;
        if out_dom {
            assert!(res.is_none());
            return;
        }
        assert!(res.is_some());
        if let Some(v) = res {
            assert!(v.is_finite() && v >= 0.0);
        }
    }

    /// @outputs: 1
    #[kani::proof]
    fn proof_cps_weighted_monotonic_unit_duration() {
        let cjk1: usize = kani::any();
        let cjk2: usize = kani::any();
        let ascii: usize = kani::any();
        kani::assume(cjk1 <= cjk2 && cjk2 <= MAX_CPS_CHARS);
        kani::assume(ascii <= MAX_CPS_CHARS);
        let r1 = comic_compute_subtitle_cps_weighted(cjk1, ascii, 1.0);
        let r2 = comic_compute_subtitle_cps_weighted(cjk2, ascii, 1.0);
        assert!(r1.is_some() && r2.is_some());
        if let (Some(v1), Some(v2)) = (r1, r2) {
            assert!(v1 <= v2);
        }
    }
}
