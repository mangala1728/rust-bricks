// ## Map
// Role: FNV-1a 32 hash over EOL-normalized bytes (CRLF and lone CR become LF)
// Inputs: data: &[u8]
// Outputs: u32 FNV-1a hash (offset 2166136261, prime 16777619)
// Invariants: 0 external dependencies, no floats, no recursion, no static mut

/// @outputs: 1
/// @domain: data length [0..1048576]
pub fn golden_eol_fnv32(data: &[u8]) -> u32 {
    // @safety-proof: no unsafe code used
    if data.len() < 0 || data.len() > 1_048_576 {
        // out‑of‑domain: return the offset basis (the defined “empty” hash)
        return 0x811c9dc5;
    }

    const OFFSET: u32 = 0x811c9dc5; // 2166136261
    const PRIME: u32 = 0x01000193; // 16777619

    let mut hash = OFFSET;
    let mut i = 0usize;

    while i < data.len() {
        let mut byte = data[i];
        if byte == b'\r' {
            // Look ahead for a following '\n' (CRLF)
            if i + 1 < data.len() && data[i + 1] == b'\n' {
                // Normalise CRLF → LF and skip the '\n'
                byte = b'\n';
                i += 2;
            } else {
                // Lone CR → LF
                byte = b'\n';
                i += 1;
            }
        } else {
            i += 1;
        }

        hash ^= byte as u32;
        hash = hash.wrapping_mul(PRIME);
    }

    hash
}
