// ## Map
// - Role: core/video_phase10_math — Phase 10 pure math bricks (optical band classification, overflow-free pixel warmth, cut-mask windowing, cut debouncing, ROI validation, hotspot expansion, crosscut pairing) with Kani 0.68.0 exhaustive bidirectional verification harnesses.
// - Inputs: Finite IEEE-754 f64 optical/temporal/ROI scalars, u8 RGB triples, usize indices, and bounded cut timestamp slices (len <= 10_000).
// - Outputs: Validated bounds booleans, static classification labels, i8 warmth tags, clamped index/time pairs, debounced cut vectors, and ROI rectangles.
// - Invariants: #![forbid(unsafe_code)] crate invariant, 0 external deps, 0 unwrap/expect/panic/static mut/recursion, nesting <= 2, every function <= 60 lines.
// - Known Non-Goals: Shot 4 keeps `+ 1e-6` edge slack for `review_core.rs` parity; Shot 7 allows IEEE-754 `-0.0` (compares equal to `0.0`) for Rust parity.

const MAX_CUT_SLICE_LEN: usize = 10_000;
const TWO_POW_64: f64 = 18_446_744_073_709_551_616.0;
const MIN_VALID_CUT_SEC: f64 = 1e-6;
const DEBOUNCE_EPS_SEC: f64 = 1e-9;

/// Validates finite optical metric bounds `0.0 <= lsl < usl <= max_bound`.
/// @outputs: 2
/// @domain: lsl [0.0..2e6]
/// @domain: usl [0.0..2e6]
/// @domain: max_bound [0.001..2e6]
pub fn p10_validate_optical_bounds(lsl: f64, usl: f64, max_bound: f64) -> bool {
    if !lsl.is_finite() || !usl.is_finite() || !max_bound.is_finite() {
        return false;
    }
    if !(0.001..=2e6).contains(&max_bound) {
        return false;
    }
    lsl >= 0.0 && lsl < usl && usl <= max_bound
}

/// Classifies an optical metric into `TOO_BLURRY`, `PLASTIC_GLOSS`, or `IN_BAND`.
/// @outputs: 4
/// @domain: val [0.0..2e6]
/// @domain: lsl [0.0..2e6]
/// @domain: usl [0.0..2e6]
/// @domain: max_bound [0.001..2e6]
pub fn p10_classify_optical_metric(
    val: f64,
    lsl: f64,
    usl: f64,
    max_bound: f64,
    is_stylized: bool,
    is_realistic_band: bool,
    is_sharpness: bool,
) -> Option<&'static str> {
    if !p10_validate_optical_bounds(lsl, usl, max_bound) {
        return None;
    }
    if !val.is_finite() || !(0.0..=max_bound).contains(&val) {
        return None;
    }
    let eff_lsl = if is_stylized && is_realistic_band && is_sharpness {
        lsl.min(80.0)
    } else {
        lsl
    };
    let exempt_usl = is_stylized && is_sharpness;
    if val < eff_lsl {
        return Some("TOO_BLURRY");
    }
    if val > usl && !exempt_usl {
        return Some("PLASTIC_GLOSS");
    }
    Some("IN_BAND")
}

/// Classifies pixel warmth (`1` warm, `-1` cool, `0` neutral) using overflow-free integer math.
/// @outputs: 3
/// @domain: r [0..255]
/// @domain: g [0..255]
/// @domain: b [0..255]
pub fn p10_classify_pixel_warmth(r: u8, g: u8, b: u8) -> i8 {
    let r16 = r as u16;
    let b16 = b as u16;
    let max_c = r.max(g).max(b);
    let min_c = r.min(g).min(b);
    if max_c == 0 {
        return 0;
    }
    if ((max_c - min_c) as u32) * 100 <= (max_c as u32) * 12 {
        return 0;
    }
    if r16 > b16 + 8 {
        return 1;
    }
    if b16 > r16 + 8 {
        return -1;
    }
    0
}

/// Computes a clamped `[lo, hi]` cut-mask index window around `t_sec * fps`.
/// @outputs: 2
/// @domain: t_sec [0.0..1e308]
/// @domain: fps [1.0..240.0]
/// @domain: n_mads [1..18446744073709551615]
pub fn p10_clamp_cut_mask_window(t_sec: f64, fps: f64, n_mads: usize) -> Option<(usize, usize)> {
    if n_mads == 0 || !t_sec.is_finite() || !fps.is_finite() {
        return None;
    }
    if t_sec < 0.0 || t_sec > 1e308 || !(1.0..=240.0).contains(&fps) {
        return None;
    }
    let idx_f = t_sec * fps;
    if !idx_f.is_finite() || idx_f < 0.0 || idx_f >= TWO_POW_64 {
        return None;
    }
    let idx_r = idx_f.round();
    let idx_u64 = idx_r as u64;
    if (idx_u64 as u128) >= (n_mads as u128) {
        return None;
    }
    let idx = idx_u64 as usize;
    let last = n_mads - 1;
    Some((idx.saturating_sub(1), idx.saturating_add(1).min(last)))
}

/// Sorts 0..=3 finite positive `f64` values ascending with a loop-free network.
/// @outputs: 1
fn sort_f64_small3(vals: &mut [f64]) {
    if vals.len() <= 1 {
        return;
    }
    if vals.len() == 2 {
        if vals[0] > vals[1] {
            vals.swap(0, 1);
        }
        return;
    }
    if vals[0] > vals[1] {
        vals.swap(0, 1);
    }
    if vals[1] > vals[2] {
        vals.swap(1, 2);
    }
    if vals[0] > vals[1] {
        vals.swap(0, 1);
    }
}

/// Applies debounce filtering over an ascending slice of valid cut timestamps.
/// @outputs: 2
/// @domain: debounce_sec [0.05..2.0]
fn keep_debounced_vec(sorted: &[f64], debounce_sec: f64) -> Vec<f64> {
    if !debounce_sec.is_finite() || !(0.05..=2.0).contains(&debounce_sec) {
        return Vec::new();
    }
    let mut kept: Vec<f64> = Vec::with_capacity(sorted.len());
    for &t in sorted {
        let accept = match kept.last() {
            Some(&last) => (t - last) + DEBOUNCE_EPS_SEC >= debounce_sec,
            None => true,
        };
        if accept {
            kept.push(t);
        }
    }
    kept
}

/// Filters, sorts, and debounces up to 3 cut timestamps on the stack (zero intermediate alloc).
/// @outputs: 2
/// @domain: dur [0.0..86400.0]
/// @domain: debounce_sec [0.05..2.0]
fn debounce_small3(raw_ts: &[f64], dur: f64, debounce_sec: f64) -> ([f64; 3], usize) {
    if raw_ts.len() > 3 || !dur.is_finite() || !debounce_sec.is_finite() {
        return ([0.0; 3], 0);
    }
    if !(0.0..=86400.0).contains(&dur) || !(0.05..=2.0).contains(&debounce_sec) {
        return ([0.0; 3], 0);
    }
    let mut buf = [0.0f64; 3];
    let mut n = 0usize;
    for &t in raw_ts {
        if t.is_finite() && t >= MIN_VALID_CUT_SEC && t < dur {
            buf[n] = t;
            n += 1;
        }
    }
    sort_f64_small3(&mut buf[..n]);
    let mut out = [0.0f64; 3];
    let mut m = 0usize;
    for &t in &buf[..n] {
        if m == 0 || (t - out[m - 1]) + DEBOUNCE_EPS_SEC >= debounce_sec {
            out[m] = t;
            m += 1;
        }
    }
    (out, m)
}

/// Filters, sorts, and debounces cut timestamps in `[1e-6, dur)` for slices up to `10_000`.
/// @outputs: 2
/// @domain: dur [0.0..86400.0]
/// @domain: debounce_sec [0.05..2.0]
pub fn p10_debounce_cuts_sorted(raw_ts: &[f64], dur: f64, debounce_sec: f64) -> Vec<f64> {
    if raw_ts.len() > MAX_CUT_SLICE_LEN || !dur.is_finite() || !debounce_sec.is_finite() {
        return Vec::new();
    }
    if !(0.0..=86400.0).contains(&dur) || !(0.05..=2.0).contains(&debounce_sec) {
        return Vec::new();
    }
    if raw_ts.len() <= 3 {
        let (out, m) = debounce_small3(raw_ts, dur, debounce_sec);
        return out[..m].to_vec();
    }
    let mut filtered: Vec<f64> = Vec::with_capacity(raw_ts.len());
    for &t in raw_ts {
        if t.is_finite() && t >= MIN_VALID_CUT_SEC && t < dur {
            filtered.push(t);
        }
    }
    filtered.sort_by(f64::total_cmp);
    keep_debounced_vec(&filtered, debounce_sec)
}

/// Validates a normalized `[x, y, w, h]` ROI rectangle with `1e-6` edge slack.
/// @outputs: 2
/// @domain: x [0.0..0.95]
/// @domain: y [0.0..0.95]
/// @domain: w [0.05..1.0]
/// @domain: h [0.05..1.0]
pub fn p10_validate_roi_bounds(x: f64, y: f64, w: f64, h: f64) -> bool {
    if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite() {
        return false;
    }
    if !(0.0..=0.95).contains(&x) || !(0.0..=0.95).contains(&y) {
        return false;
    }
    if !(0.05..=1.0).contains(&w) || !(0.05..=1.0).contains(&h) {
        return false;
    }
    x + w <= 1.0 + 1e-6 && y + h <= 1.0 + 1e-6
}

/// Expands a 4x4 grid cell index (`0..16`) into a clamped `0.45 x 0.45` ROI box.
/// @outputs: 17
/// @domain: cell_idx [0..15]
pub fn p10_expand_hotspot_cell(cell_idx: usize) -> Option<[f64; 4]> {
    if cell_idx >= 16 {
        return None;
    }
    let row = cell_idx / 4;
    let col = cell_idx % 4;
    let cx = (col as f64 + 0.5) * 0.25;
    let cy = (row as f64 + 0.5) * 0.25;
    let x = (cx - 0.225).clamp(0.0, 0.55);
    let y = (cy - 0.225).clamp(0.0, 0.55);
    Some([x, y, 0.45, 0.45])
}

/// Selects a bracketing `(pre, post)` frame-pair around cut timestamp `t_cut`.
/// @outputs: 2
/// @domain: t_cut [0.0..86400.0]
/// @domain: dur [0.0..86400.0]
pub fn p10_select_crosscut_pair(t_cut: f64, dur: f64) -> Option<(f64, f64)> {
    if !t_cut.is_finite() || !dur.is_finite() || !(0.0..=86400.0).contains(&dur) {
        return None;
    }
    if t_cut <= 0.0 || t_cut >= dur {
        return None;
    }
    if dur <= 0.10 {
        return Some((t_cut, t_cut));
    }
    let (min_t, max_t) = if t_cut > 0.05 && t_cut < dur - 0.05 {
        (0.05, dur - 0.05)
    } else {
        (0.0, dur)
    };
    let pre = (t_cut - 0.15).clamp(min_t, t_cut);
    let post = (t_cut + 0.15).clamp(t_cut, max_t);
    Some((pre, post))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_optical_validation_and_classification() {
        assert!(p10_validate_optical_bounds(10.0, 100.0, 200.0));
        assert!(!p10_validate_optical_bounds(100.0, 10.0, 200.0));
        assert!(!p10_validate_optical_bounds(0.0, 1.0, 0.0005));
        assert!(!p10_validate_optical_bounds(f64::NAN, 10.0, 100.0));
        assert_eq!(
            p10_classify_optical_metric(50.0, 100.0, 200.0, 500.0, true, true, true),
            Some("TOO_BLURRY")
        );
        assert_eq!(
            p10_classify_optical_metric(85.0, 120.0, 200.0, 500.0, true, true, true),
            Some("IN_BAND")
        );
        assert_eq!(
            p10_classify_optical_metric(350.0, 120.0, 200.0, 500.0, true, false, true),
            Some("IN_BAND")
        );
        assert_eq!(
            p10_classify_optical_metric(350.0, 120.0, 200.0, 500.0, false, false, true),
            Some("PLASTIC_GLOSS")
        );
        assert_eq!(
            p10_classify_optical_metric(600.0, 120.0, 200.0, 500.0, false, false, true),
            None
        );
    }

    /// @outputs: 1
    #[test]
    fn test_pixel_warmth_and_symmetry() {
        assert_eq!(p10_classify_pixel_warmth(0, 0, 0), 0);
        assert_eq!(p10_classify_pixel_warmth(100, 100, 100), 0);
        assert_eq!(p10_classify_pixel_warmth(255, 200, 250), 0);
        assert_eq!(p10_classify_pixel_warmth(220, 120, 80), 1);
        assert_eq!(p10_classify_pixel_warmth(80, 120, 220), -1);
        assert_eq!(p10_classify_pixel_warmth(250, 200, 255), 0);
        assert_eq!(p10_classify_pixel_warmth(100, 50, 10), 1);
        assert_eq!(p10_classify_pixel_warmth(10, 50, 100), -1);
    }

    /// @outputs: 1
    #[test]
    fn test_cut_mask_window_and_debounce() {
        assert_eq!(p10_clamp_cut_mask_window(1.0, 24.0, 100), Some((23, 25)));
        assert_eq!(p10_clamp_cut_mask_window(0.0, 24.0, 1), Some((0, 0)));
        assert_eq!(p10_clamp_cut_mask_window(1e308, 240.0, 10), None);
        assert_eq!(p10_clamp_cut_mask_window(1.0, 24.0, 0), None);
        assert_eq!(p10_clamp_cut_mask_window(1.0, 0.5, 100), None);
        assert_eq!(p10_clamp_cut_mask_window(f64::NAN, 24.0, 100), None);

        let big_n: usize = (1usize << 53) + 1;
        assert_eq!(
            p10_clamp_cut_mask_window(9_007_199_254_740_992.0, 1.0, big_n),
            Some((big_n - 2, big_n - 1))
        );
        assert_eq!(
            p10_clamp_cut_mask_window(9_007_199_254_740_994.0, 1.0, big_n),
            None
        );
        let raw = [3.5, f64::NAN, 0.0, 1.0, 1.1, 1.6, 5.0, 4.99, -2.0];
        assert_eq!(p10_debounce_cuts_sorted(&raw, 5.0, 0.25), vec![1.0, 1.6, 3.5, 4.99]);
        assert_eq!(p10_debounce_cuts_sorted(&[0.1, 0.35], 5.0, 0.25), vec![0.1, 0.35]);
        assert_eq!(p10_debounce_cuts_sorted(&[3600.0, 3600.1], 4000.0, 0.1), vec![3600.0, 3600.1]);
        assert_eq!(p10_debounce_cuts_sorted(&[5e-324, 0.2], 5.0, 0.25), vec![0.2]);
        assert!(p10_debounce_cuts_sorted(&raw, 5.0, 0.01).is_empty());
        assert!(p10_debounce_cuts_sorted(&raw, 90000.0, 0.25).is_empty());
    }

    /// @outputs: 1
    #[test]
    fn test_roi_hotspot_and_crosscut() {
        assert!(p10_validate_roi_bounds(0.0, 0.0, 1.0, 1.0));
        assert!(!p10_validate_roi_bounds(0.6, 0.0, 0.5, 0.5));
        assert!(!p10_validate_roi_bounds(0.0, 0.0, 0.01, 0.5));
        assert_eq!(p10_expand_hotspot_cell(16), None);
        for idx in 0..16 {
            let b = p10_expand_hotspot_cell(idx);
            assert!(b.is_some());
            if let Some(r) = b {
                assert!(p10_validate_roi_bounds(r[0], r[1], r[2], r[3]));
            }
        }
        assert_eq!(p10_select_crosscut_pair(0.04, 0.08), Some((0.04, 0.04)));
        assert_eq!(p10_select_crosscut_pair(0.02, 5.0), Some((0.0, 0.02 + 0.15)));
        assert_eq!(p10_select_crosscut_pair(4.98, 5.0), Some((4.83, 5.0)));
        assert_eq!(p10_select_crosscut_pair(2.0, 5.0), Some((1.85, 2.15)));
        assert_eq!(p10_select_crosscut_pair(0.0, 5.0), None);
        assert_eq!(p10_select_crosscut_pair(5.0, 5.0), None);
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    /// Byte-by-byte exact equality avoiding CBMC's unbounded `memcmp` loop.
    /// @outputs: 2
    fn eq_bytes(a: &[u8], b: &[u8]) -> bool {
        if a.len() != b.len() {
            return false;
        }
        let mut i = 0;
        while i < b.len() {
            if a[i] != b[i] {
                return false;
            }
            i += 1;
        }
        true
    }

    /// Proves bidirectional iff contract for `p10_validate_optical_bounds`.
    /// @outputs: 1
    #[kani::proof]
    fn proof_p10_validate_optical_bounds_invariants() {
        let lsl: f64 = kani::any();
        let usl: f64 = kani::any();
        let max_bound: f64 = kani::any();
        let ok = p10_validate_optical_bounds(lsl, usl, max_bound);
        let spec = lsl.is_finite()
            && usl.is_finite()
            && max_bound.is_finite()
            && max_bound >= 0.001
            && max_bound <= 2e6
            && lsl >= 0.0
            && lsl < usl
            && usl <= max_bound;
        assert_eq!(ok, spec);
    }

    /// Proves bidirectional exact label semantics and stylized sharpness USL exemption.
    /// @outputs: 1
    #[kani::proof]
    #[kani::unwind(15)]
    fn proof_p10_classify_optical_stylized_safety() {
        let val: f64 = kani::any();
        let lsl: f64 = kani::any();
        let usl: f64 = kani::any();
        let max_bound: f64 = kani::any();
        let is_stylized: bool = kani::any();
        let is_realistic_band: bool = kani::any();
        let is_sharpness: bool = kani::any();
        let res = p10_classify_optical_metric(
            val,
            lsl,
            usl,
            max_bound,
            is_stylized,
            is_realistic_band,
            is_sharpness,
        );
        let valid_input = p10_validate_optical_bounds(lsl, usl, max_bound)
            && val.is_finite()
            && val >= 0.0
            && val <= max_bound;
        if !valid_input {
            assert!(res.is_none());
            return;
        }
        let Some(label) = res else {
            // @safety-proof: valid_input checked above; Kani asserts unreachable None.
            assert!(false, "valid input returned None");
            return;
        };
        let eff_lsl = if is_stylized && is_realistic_band && is_sharpness {
            lsl.min(80.0)
        } else {
            lsl
        };
        let exempt_usl = is_stylized && is_sharpness;
        let expected: &[u8] = if val < eff_lsl {
            b"TOO_BLURRY"
        } else if !exempt_usl && val > usl {
            b"PLASTIC_GLOSS"
        } else {
            b"IN_BAND"
        };
        assert!(eq_bytes(label.as_bytes(), expected));
        if exempt_usl {
            assert!(!eq_bytes(label.as_bytes(), b"PLASTIC_GLOSS"));
        }
    }

    /// Proves `p10_classify_pixel_warmth` is overflow-free, bounded, and R/B antisymmetric.
    /// @outputs: 1
    #[kani::proof]
    fn proof_p10_pixel_warmth_no_overflow_and_symmetry() {
        let r: u8 = kani::any();
        let g: u8 = kani::any();
        let b: u8 = kani::any();
        let w = p10_classify_pixel_warmth(r, g, b);
        let w_swapped = p10_classify_pixel_warmth(b, g, r);
        assert!(w == -1 || w == 0 || w == 1);
        assert!(w == -w_swapped);
    }

    /// Proves `p10_clamp_cut_mask_window` is lossless for `n_mads > 2^53` and overflow-free.
    /// @outputs: 1
    #[kani::proof]
    fn proof_p10_cut_mask_window_no_overflow() {
        let t_sec: f64 = kani::any();
        let fps: f64 = kani::any();
        let n_mads: usize = kani::any();
        if let Some((lo, hi)) = p10_clamp_cut_mask_window(t_sec, fps, n_mads) {
            assert!(n_mads > 0);
            assert!(lo <= hi && hi < n_mads && hi - lo <= 2);
            let idx_f = t_sec * fps;
            assert!(idx_f.is_finite() && idx_f >= 0.0 && idx_f < TWO_POW_64);
        }
    }

    /// Proves bounded `debounce_small3` pair filter, sort, strict order, and epsilon debounce.
    /// @outputs: 1
    #[kani::proof]
    #[kani::unwind(4)]
    fn proof_p10_debounce_cuts_sorted_bounded() {
        let raw_ts: [f64; 2] = [kani::any(), kani::any()];
        let dur: f64 = kani::any();
        let debounce_sec: f64 = kani::any();
        let (out, m) = debounce_small3(&raw_ts, dur, debounce_sec);
        let valid = dur.is_finite()
            && debounce_sec.is_finite()
            && dur >= 0.0
            && dur <= 86400.0
            && debounce_sec >= 0.05
            && debounce_sec <= 2.0;
        if !valid {
            assert_eq!(m, 0);
            return;
        }
        assert!(m <= 2);
        if m >= 1 {
            assert!(out[0].is_finite() && out[0] >= MIN_VALID_CUT_SEC && out[0] < dur);
        }
        if m == 2 {
            assert!(out[1].is_finite() && out[1] >= MIN_VALID_CUT_SEC && out[1] < dur);
            assert!(out[0] < out[1]);
            assert!((out[1] - out[0]) + DEBOUNCE_EPS_SEC >= debounce_sec);
        }
    }

    /// Proves bounded `debounce_small3` triple bounds and strict ascending ordering.
    /// @outputs: 1
    #[kani::proof]
    #[kani::unwind(5)]
    fn proof_p10_debounce_cuts_sorted_triple_order() {
        let raw_ts: [f64; 3] = [kani::any(), kani::any(), kani::any()];
        let dur: f64 = kani::any();
        let debounce_sec: f64 = kani::any();
        let (out, m) = debounce_small3(&raw_ts, dur, debounce_sec);
        let valid = dur.is_finite()
            && debounce_sec.is_finite()
            && dur >= 0.0
            && dur <= 86400.0
            && debounce_sec >= 0.05
            && debounce_sec <= 2.0;
        if !valid {
            assert_eq!(m, 0);
            return;
        }
        assert!(m <= 3);
        if m >= 1 {
            assert!(out[0].is_finite() && out[0] >= MIN_VALID_CUT_SEC && out[0] < dur);
        }
        if m >= 2 {
            assert!(out[1].is_finite() && out[1] >= MIN_VALID_CUT_SEC && out[1] < dur);
            assert!(out[0] < out[1]);
        }
        if m == 3 {
            assert!(out[2].is_finite() && out[2] >= MIN_VALID_CUT_SEC && out[2] < dur);
            assert!(out[1] < out[2]);
        }
    }

    /// Proves bidirectional iff contract for `p10_validate_roi_bounds`.
    /// @outputs: 1
    #[kani::proof]
    fn proof_p10_validate_roi_bounds_invariants() {
        let x: f64 = kani::any();
        let y: f64 = kani::any();
        let w: f64 = kani::any();
        let h: f64 = kani::any();
        let ok = p10_validate_roi_bounds(x, y, w, h);
        let spec = x.is_finite()
            && y.is_finite()
            && w.is_finite()
            && h.is_finite()
            && x >= 0.0
            && x <= 0.95
            && y >= 0.0
            && y <= 0.95
            && w >= 0.05
            && w <= 1.0
            && h >= 0.05
            && h <= 1.0
            && x + w <= 1.0 + 1e-6
            && y + h <= 1.0 + 1e-6;
        assert_eq!(ok, spec);
    }

    /// Proves `p10_expand_hotspot_cell` yields None iff `cell_idx >= 16` and valid ROIs for `0..16`.
    /// @outputs: 1
    #[kani::proof]
    fn proof_p10_expand_hotspot_cell_always_valid() {
        let cell_idx: usize = kani::any();
        let res = p10_expand_hotspot_cell(cell_idx);
        assert_eq!(res.is_some(), cell_idx < 16);
        if cell_idx >= 16 {
            return;
        }
        let Some(b) = res else {
            // @safety-proof: cell_idx < 16 proved above; Kani asserts unreachable None.
            assert!(false, "valid cell_idx returned None");
            return;
        };
        assert!(p10_validate_roi_bounds(b[0], b[1], b[2], b[3]));
    }

    /// Proves completeness and bracketing invariants of `p10_select_crosscut_pair`.
    /// @outputs: 1
    #[kani::proof]
    fn proof_p10_crosscut_pair_bounds_and_order() {
        let t_cut: f64 = kani::any();
        let dur: f64 = kani::any();
        let res = p10_select_crosscut_pair(t_cut, dur);
        let valid = t_cut.is_finite()
            && dur.is_finite()
            && dur >= 0.0
            && dur <= 86400.0
            && t_cut > 0.0
            && t_cut < dur;
        assert_eq!(res.is_some(), valid);
        if !valid {
            return;
        }
        let Some((pre, post)) = res else {
            // @safety-proof: valid checked above; Kani asserts unreachable None.
            assert!(false, "valid input returned None");
            return;
        };
        assert!(pre.is_finite() && post.is_finite());
        assert!(0.0 <= pre && pre <= t_cut && t_cut <= post && post <= dur);
        if dur > 0.10 && t_cut > 0.05 && t_cut < dur - 0.05 {
            assert!(0.05 <= pre && pre < t_cut && t_cut < post && post <= dur - 0.05);
        }
    }
}
