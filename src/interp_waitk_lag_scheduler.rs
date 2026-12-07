// ## Map
//! Role: Scheduler for real‑time interpreter buffer.
//! Inputs: buffered_tokens, wait_k, oldest_token_ms, now_ms, max_lag_ms, has_clause_punct.
//! Outputs: action_code (0=HOLD, 1=FLUSH_CLAUSE, 2=FORCE_FLUSH), evs_lag_ms.
//! Invariants: 0 ≤ evs_lag_ms ≤ max_lag_ms ≤ 30_000, buffered_tokens ≤ 500, wait_k ∈ [1,50].

/// @outputs: 2
/// @domain: buffered_tokens [0..500]
/// @domain: wait_k [1..50]
/// @domain: oldest_token_ms [0..86400000]
/// @domain: now_ms [0..86400000]
/// @domain: max_lag_ms [200..30000]
/// @domain: has_clause_punct [0..1]
pub fn interp_schedule_action(
    buffered_tokens: u16,
    wait_k: u16,
    oldest_token_ms: u32,
    now_ms: u32,
    max_lag_ms: u32,
    has_clause_punct: u8,
) -> Option<(u8, u32)> {
    // ---------- domain guards ----------
    if buffered_tokens > 500
        || wait_k < 1
        || wait_k > 50
        || oldest_token_ms > 86_400_000
        || now_ms > 86_400_000
        || max_lag_ms < 200
        || max_lag_ms > 30_000
        || has_clause_punct > 1
    {
        return None;
    }
    // ---------- temporal consistency ----------
    if buffered_tokens > 0 && now_ms < oldest_token_ms {
        return None;
    }
    // ---------- compute EVS lag ----------
    let evs_lag_ms = if buffered_tokens == 0 {
        0
    } else {
        now_ms - oldest_token_ms
    };
    // ---------- rule 1: empty buffer ----------
    if buffered_tokens == 0 {
        return Some((0, evs_lag_ms));
    }
    // ---------- rule 2: timeout forces flush ----------
    if evs_lag_ms >= max_lag_ms {
        return Some((2, evs_lag_ms));
    }
    // ---------- rule 3: clause punctuation or wait‑k reached ----------
    if has_clause_punct == 1 || buffered_tokens >= wait_k {
        return Some((1, evs_lag_ms));
    }
    // ---------- default: hold ----------
    Some((0, evs_lag_ms))
}
