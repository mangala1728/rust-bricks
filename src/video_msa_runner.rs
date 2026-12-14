//! ## Map
//! - Role: Pure 09-contract MSA confusion-matrix & repeatability evaluator brick.
//! - Inputs: Per-vector boolean outcomes, expected pass flags, and confusion matrix counts.
//! - Outputs: Consistency flag, Recall%, Precision%, Repeatability, and pass/fail verdict.
//! - Invariants: Zero unsafe, zero global mutables, zero unwrap, zero recursion, nesting <= 2.

/// @outputs: 2
pub fn evaluate_vector_outcomes(expected_pass: bool, outcomes: &[bool]) -> Result<(bool, bool), String> {
    if outcomes.is_empty() || outcomes.len() > 16 {
        return Err(format!("outcomes len out of domain [1..16]: {}", outcomes.len()));
    }
    let first = outcomes[0];
    let consistent = outcomes.iter().all(|&v| v == first);
    let obs = outcomes.iter().all(|&v| v);
    let _ = expected_pass;
    Ok((consistent, obs))
}

/// @outputs: 4
/// @domain: tp [0..10000]
/// @domain: tn [0..10000]
/// @domain: fp [0..10000]
/// @domain: fn_cnt [0..10000]
/// @domain: repeat_matches [0..10000]
/// @domain: total_vectors [1..10000]
pub fn compute_msa_metrics(
    tp: usize,
    tn: usize,
    fp: usize,
    fn_cnt: usize,
    repeat_matches: usize,
    total_vectors: usize,
) -> Result<(f64, f64, f64, bool), String> {
    if tp > 10_000 || tn > 10_000 || fp > 10_000 || fn_cnt > 10_000 || repeat_matches > 10_000 {
        return Err("confusion count out of domain [0..10000]".to_string());
    }
    if !(1..=10_000).contains(&total_vectors) {
        return Err(format!("total_vectors out of domain [1..10000]: {total_vectors}"));
    }
    if tp + tn + fp + fn_cnt != total_vectors || repeat_matches > total_vectors {
        return Err("confusion matrix counts do not match total_vectors".to_string());
    }
    let recall = if tp + fn_cnt > 0 {
        ((tp as f64 / (tp + fn_cnt) as f64) * 10000.0).round() / 100.0
    } else {
        100.0
    };
    let precision = if tp + fp > 0 {
        ((tp as f64 / (tp + fp) as f64) * 10000.0).round() / 100.0
    } else {
        100.0
    };
    let repeatability = ((repeat_matches as f64 / total_vectors as f64) * 100.0).round() / 100.0;
    let recall_ok = (tp + fn_cnt) > 0 && tp * 10 >= 9 * (tp + fn_cnt);
    let prec_ok = (tp + fp) > 0 && tp * 10 >= 9 * (tp + fp);
    let rep_ok = repeat_matches == total_vectors;
    let passed = recall_ok && prec_ok && rep_ok;
    Ok((recall, precision, repeatability, passed))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_msa_metrics_and_guards() {
        assert_eq!(evaluate_vector_outcomes(true, &[true, true, true]), Ok((true, true)));
        assert_eq!(evaluate_vector_outcomes(false, &[true, false, true]), Ok((false, false)));
        assert!(evaluate_vector_outcomes(true, &[]).is_err());
        assert_eq!(compute_msa_metrics(7, 10, 0, 0, 17, 17), Ok((100.0, 100.0, 1.0, true)));
        assert_eq!(compute_msa_metrics(8, 10, 0, 2, 20, 20), Ok((80.0, 100.0, 1.0, false)));
        assert_eq!(compute_msa_metrics(200, 0, 0, 0, 199, 200), Ok((100.0, 100.0, 1.0, false)));
        assert_eq!(compute_msa_metrics(2699, 0, 0, 300, 2999, 2999), Ok((90.0, 100.0, 1.0, false)));
        assert_eq!(compute_msa_metrics(0, 10, 0, 0, 10, 10), Ok((100.0, 100.0, 1.0, false)));
        assert!(compute_msa_metrics(1, 0, 0, 0, 1, 2).is_err());
        assert!(compute_msa_metrics(0, 0, 0, 0, 0, 0).is_err());
    }
}
