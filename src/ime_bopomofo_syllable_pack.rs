// ## Map
// Role:   Encode / decode a single Bopomofo syllable into a 14‑bit u16.
// Inputs: initial (0..21), medial (0..3), final_rhyme (0..13), tone (0..5)
// Outputs: packed u16 (0..16383) or tuple (initial, medial, final_rhyme, tone)
// Invariants:
//   - Bits [9..14) store `initial` (6 bits, value ≤ 21)
//   - Bits [7..9)  store `medial`   (2 bits, value ≤ 3)
//   - Bits [3..7)  store `final_rhyme` (4 bits, value ≤ 13)
//   - Bits [0..3)  store `tone`    (3 bits, value ≤ 5)
//   - Upper 2 bits of the u16 are always zero.

/// @outputs: 2
/// @domain: initial [0..21]
/// @domain: medial [0..3]
/// @domain: final_rhyme [0..13]
/// @domain: tone [0..5]
pub fn bopomofo_pack(initial: u8, medial: u8, final_rhyme: u8, tone: u8) -> Option<u16> {
    if initial > 21 || medial > 3 || final_rhyme > 13 || tone > 5 {
        return None;
    }
    let packed = ((initial as u16) << 9)
        | ((medial as u16) << 7)
        | ((final_rhyme as u16) << 3)
        | (tone as u16);
    Some(packed)
}

/// @outputs: 2
/// @domain: packed [0..16383]
pub fn bopomofo_unpack(packed: u16) -> Option<(u8, u8, u8, u8)> {
    if packed > 16_383 {
        return None;
    }
    let initial = ((packed >> 9) & 0x3F) as u8;
    let medial = ((packed >> 7) & 0x03) as u8;
    let final_rhyme = ((packed >> 3) & 0x0F) as u8;
    let tone = (packed & 0x07) as u8;

    if initial > 21 || final_rhyme > 13 || tone > 5 {
        return None;
    }
    Some((initial, medial, final_rhyme, tone))
}

/// @outputs: 2
/// @domain: current_packed [0..16383]
/// @domain: slot_kind [0..3]
/// @domain: value [0..21]
pub fn bopomofo_apply_key(current_packed: u16, slot_kind: u8, value: u8) -> Option<u16> {
    if current_packed > 16_383 || slot_kind > 3 || value > 21 {
        return None;
    }
    let (mut initial, mut medial, mut final_rhyme, mut tone) =
        match bopomofo_unpack(current_packed) {
            Some(t) => t,
            None => return None,
        };

    match slot_kind {
        0 => {
            if value > 21 {
                return None;
            }
            initial = value;
        }
        1 => {
            if value > 3 {
                return None;
            }
            medial = value;
        }
        2 => {
            if value > 13 {
                return None;
            }
            final_rhyme = value;
        }
        3 => {
            if value > 5 {
                return None;
            }
            tone = value;
        }
        _ => return None, // unreachable because of guard
    }

    bopomofo_pack(initial, medial, final_rhyme, tone)
}
