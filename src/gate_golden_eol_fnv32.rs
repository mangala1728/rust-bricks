// ## Map
// Role: FNV-1a 32 hash over EOL-normalized bytes (CRLF and lone CR become LF)
// Inputs: data: &[u8]
// Outputs: u32 FNV-1a hash (offset 2166136261, prime 16777619)
// Invariants: 0 external dependencies, no floats, no recursion, no static mut

/// @outputs: 1
/// @domain: data length [0..1048576]
pub fn golden_eol_fnv32(data: &[u8]) -> u32 {
    const OFFSET: u32 = 2166136261;
    const PRIME: u32 = 16777619;
    const MAX_LEN: usize = 1_048_576;

    // ---- domain guard -------------------------------------------------------
    if data.len() > MAX_LEN {
        // Out‑of‑domain input – return the offset basis (same as empty input)
        return OFFSET;
    }

    // ---- streaming EOL‑normalisation + FNV‑1a -------------------------------
    let mut hash = OFFSET;
    let mut i = 0usize;
    while i < data.len() {
        let byte = data[i];
        // Normalise CR / CRLF → LF
        let norm = if byte == b'\r' {
            // If the next byte exists and is '\n', skip it (CRLF → LF)
            if i + 1 < data.len() && data[i + 1] == b'\n' {
                i += 1; // consume the '\n' part of CRLF
            }
            b'\n'
        } else {
            byte
        };
        hash ^= norm as u32;
        hash = hash.wrapping_mul(PRIME);
        i += 1;
    }
    hash
}
