//! ## Map
//! - Role: Stage 4 Round-Trip stick-figure DTW trajectory comparator & Stage 5 abstract-word hook.
//! - Inputs: 2D/ND pose sequences, frame timestamps, framing scales, and storyboard text.
//! - Outputs: Normalized DTW distances, peak velocity timestamp, framing ratio, banned token hits.
//! - Invariants: Zero external dependencies, bounded frame count (<= 2048), nesting <= 2.

const MAX_DTW_FRAMES: usize = 2048;

const BANNED_TOKENS: [&str; 32] = [
    "angry", "anger", "furious", "fierce", "intense", "epic", "awesome", "powerful",
    "dramatic", "cool", "badass", "terrifying", "shocked", "nervous",
    "feels", "feeling", "felt", "thinks", "thinking", "thought", "decides", "decided", "realizes",
    "憤怒", "緊張", "驚訝", "覺得", "意識到", "決定", "強大", "帥氣", "震撼",
];

/// @outputs: 1
fn euclidean_dist(a: &[f64], b: &[f64]) -> Option<f64> {
    if a.len() != b.len() {
        return None;
    }
    let mut acc = 0.0_f64;
    for (&x, &y) in a.iter().zip(b.iter()) {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        acc = acc.hypot(x - y);
    }
    if acc.is_finite() { Some(acc) } else { None }
}

/// @outputs: 1
pub fn dtw_distance_2d(seq_a: &[[f64; 2]], seq_b: &[[f64; 2]]) -> Option<f64> {
    let n = seq_a.len();
    let m = seq_b.len();
    if n == 0 || m == 0 || n > MAX_DTW_FRAMES || m > MAX_DTW_FRAMES {
        return None;
    }
    let stride = m + 1;
    let mut dp = vec![1e18_f64; (n + 1) * stride];
    dp[0] = 0.0;
    for i in 1..=n {
        let a = seq_a[i - 1];
        for j in 1..=m {
            let dist = euclidean_dist(&a, &seq_b[j - 1])?;
            let prev = dp[(i - 1) * stride + j]
                .min(dp[i * stride + (j - 1)])
                .min(dp[(i - 1) * stride + (j - 1)]);
            dp[i * stride + j] = dist + prev;
        }
    }
    let norm = (n.max(m)) as f64;
    Some(((dp[n * stride + m] / norm) * 10000.0).round() / 10000.0)
}

/// @outputs: 1
/// @domain: dim [1..64]
pub fn dtw_distance_nd(seq_a: &[Vec<f64>], seq_b: &[Vec<f64>], dim: usize) -> Option<f64> {
    if !(1..=64).contains(&dim) {
        return None;
    }
    let n = seq_a.len();
    let m = seq_b.len();
    if n == 0 || m == 0 || n > MAX_DTW_FRAMES || m > MAX_DTW_FRAMES {
        return None;
    }
    if seq_a.iter().any(|v| v.len() != dim) || seq_b.iter().any(|v| v.len() != dim) {
        return None;
    }
    let stride = m + 1;
    let mut dp = vec![1e18_f64; (n + 1) * stride];
    dp[0] = 0.0;
    for i in 1..=n {
        for j in 1..=m {
            let dist = euclidean_dist(&seq_a[i - 1], &seq_b[j - 1])?;
            let prev = dp[(i - 1) * stride + j]
                .min(dp[i * stride + (j - 1)])
                .min(dp[(i - 1) * stride + (j - 1)]);
            dp[i * stride + j] = dist + prev;
        }
    }
    let norm = (n.max(m)) as f64;
    Some(((dp[n * stride + m] / norm) * 10000.0).round() / 10000.0)
}

/// @outputs: 1
pub fn compute_peak_velocity_time(times_s: &[f64], joint_norms: &[Vec<[f64; 2]>]) -> Option<f64> {
    if times_s.len() < 2 || times_s.len() != joint_norms.len() || times_s.len() > MAX_DTW_FRAMES {
        return None;
    }
    if !times_s[0].is_finite() {
        return None;
    }
    let mut best_t = times_s[0];
    let mut best_v = -1.0_f64;
    for i in 1..times_s.len() {
        let prev = &joint_norms[i - 1];
        let curr = &joint_norms[i];
        if prev.is_empty() || prev.len() != curr.len() || !times_s[i].is_finite() {
            return None;
        }
        let mut sum_v = 0.0_f64;
        for (a, b) in curr.iter().zip(prev.iter()) {
            sum_v += euclidean_dist(a, b)?;
        }
        let mean_v = sum_v / (curr.len() as f64);
        if mean_v > best_v {
            best_v = mean_v;
            best_t = times_s[i];
        }
    }
    let scaled = best_t * 1000.0;
    if !scaled.is_finite() {
        return None;
    }
    Some(scaled.round() / 1000.0)
}

/// @outputs: 1
/// @domain: gt_mean_h [0.001..10.0]
/// @domain: blind_mean_h [0.001..10.0]
pub fn compute_framing_scale_ratio(gt_mean_h: f64, blind_mean_h: f64) -> Option<f64> {
    if !gt_mean_h.is_finite() || !(0.001..=10.0).contains(&gt_mean_h) {
        return None;
    }
    if !blind_mean_h.is_finite() || !(0.001..=10.0).contains(&blind_mean_h) {
        return None;
    }
    Some(((blind_mean_h / gt_mean_h) * 1000.0).round() / 1000.0)
}

/// @outputs: 1
fn has_ascii_word(haystack: &str, tok: &str) -> bool {
    let mut start = 0;
    while let Some(rel) = haystack[start..].find(tok) {
        let idx = start + rel;
        let end = idx + tok.len();
        let before_ok = haystack[..idx].chars().next_back().is_none_or(|c| !c.is_ascii_alphanumeric());
        let after_ok = haystack[end..].chars().next().is_none_or(|c| !c.is_ascii_alphanumeric());
        let lighting_compound = tok == "cool" && haystack[end..].starts_with("-tone");
        if before_ok && after_ok && !lighting_compound {
            return true;
        }
        start = end;
    }
    false
}

/// @outputs: 1
pub fn scan_banned_abstract_tokens(text: &str) -> Vec<&'static str> {
    let low = text.to_lowercase();
    BANNED_TOKENS
        .iter()
        .copied()
        .filter(|tok| {
            if tok.is_ascii() {
                has_ascii_word(&low, tok)
            } else {
                low.contains(tok)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_dtw_velocity_scale_and_hook() {
        let a = [[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]];
        let b = [[0.0, 0.0], [1.0, 1.0], [2.0, 0.0]];
        assert_eq!(dtw_distance_2d(&a, &b), Some(0.3333));
        assert_eq!(dtw_distance_2d(&[[f64::NAN, 0.0]], &b), None);
        assert_eq!(dtw_distance_2d(&[[f64::INFINITY, 0.0]], &b), None);
        assert_eq!(dtw_distance_2d(&[[1e308, 0.0]], &[[-1e308, 0.0]]), None);

        let na = vec![vec![0.0, 0.0, 0.0], vec![1.0, 0.0, 0.0]];
        let nb = vec![vec![0.0, 0.0, 0.0], vec![1.0, 0.0, 0.0]];
        assert_eq!(dtw_distance_nd(&na, &nb, 3), Some(0.0));
        assert_eq!(dtw_distance_nd(&na, &nb, 0), None);

        let times = [0.0, 0.5, 1.0];
        let joints = vec![
            vec![[0.0, 0.0], [0.0, 0.0]],
            vec![[0.1, 0.0], [0.1, 0.0]],
            vec![[1.1, 0.0], [1.1, 0.0]],
        ];
        assert_eq!(compute_peak_velocity_time(&times, &joints), Some(1.0));
        assert_eq!(compute_peak_velocity_time(&[0.0, 1e306], &joints[..2]), None);
        assert_eq!(compute_framing_scale_ratio(0.4614, 0.7830), Some(1.697));
        assert_eq!(scan_banned_abstract_tokens("The fighter feels angry."), vec!["angry", "feels"]);
        assert_eq!(scan_banned_abstract_tokens("He felt anger and decided."), vec!["anger", "felt", "decided"]);
        assert!(scan_banned_abstract_tokens("Left arm extends under cool-toned lighting.").is_empty());
    }
}
