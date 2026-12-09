// ## Map
// Role: Scheduler – decides the next action for a streaming ASR buffer.
// Inputs:
//   - buffered_tokens: u16   // number of tokens currently buffered (0..500)
//   - wait_k: u16           // wait‑k parameter (1..50)
//   - oldest_token_ms: u32  // timestamp of the oldest buffered token (0..86_400_000)
//   - now_ms: u32           // current timestamp (0..86_400_000)
//   - max_lag_ms: u32       // maximum allowed EVS lag (200..30_000)
//   - has_clause_punct: u8 // 1 if a clause‑ending punctuation was detected, else 0 (0..1)
// Outputs:
//   - action_code: u8       // 0 = HOLD, 1 = FLUSH_CLAUSE, 2 = FORCE_FLUSH
//   - evs_lag_ms: u32       // current EVS lag in milliseconds
// Invariants:
//   - evs_lag_ms = now_ms - oldest_token_ms (or 0 when buffer empty)
//   - Priority (Iron Law 11):
//       1. Empty buffer → HOLD
//       2. evs_lag_ms ≥ max_lag_ms → FORCE_FLUSH
//       3. clause punctuation OR buffered_tokens ≥ wait_k → FLUSH_CLAUSE
//       4. otherwise → HOLD

/// @outputs: 2
/// @domain: buffered_tokens [0..500]
/// @domain: wait_k [1..50]
/// @domain: oldest_token_ms [0..86400000]
/// @domain: now_ms [0..86400000]
/// @domain: max_lag_ms [200..30000]
/// @domain: has_clause_punct [0..1]
///
/// Returns `Some((action_code, evs_lag_ms))` according to the
/// Wait‑k / EVS scheduling policy, or `None` if any input violates its domain
/// or if a time‑rollback situation is detected.
pub fn interp_schedule_action(
    buffered_tokens: u16,
    wait_k: u16,
    oldest_token_ms: u32,
    now_ms: u32,
    max_lag_ms: u32,
    has_clause_punct: u8,
) -> Option<(u8, u32)> {
    // ----- Domain guards ----------------------------------------------------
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
    // Time‑rollback guard (only meaningful when there is something buffered)
    if buffered_tokens > 0 && now_ms < oldest_token_ms {
        return None;
    }

    // ----- Compute EVS lag ---------------------------------------------------
    let evs_lag_ms = if buffered_tokens == 0 {
        0
    } else {
        now_ms - oldest_token_ms
    };

    // ----- Iron Law 11 – priority rules ------------------------------------
    // 1. Empty buffer → HOLD
    if buffered_tokens == 0 {
        return Some((0, 0));
    }
    // 2. Lag exceeds max → FORCE_FLUSH
    if evs_lag_ms >= max_lag_ms {
        return Some((2, evs_lag_ms));
    }
    // 3. Clause punctuation OR enough tokens → FLUSH_CLAUSE
    if has_clause_punct == 1 || buffered_tokens >= wait_k {
        return Some((1, evs_lag_ms));
    }
    // 4. Default → HOLD
    Some((0, evs_lag_ms))
}
