// ## Map
// Role: 0‑14 bit encoder/decoder for Taiwanese New Bopomofo syllables.
// Inputs: initial (0..21), medial (0..3), final_rhyme (0..13), tone (0..5),
//         packed (0..16383), slot_kind (0..3), value (0..21).
// Outputs: packed u16, tuple (u8,u8,u8,u8), updated packed u16.
// Invariants: packed never exceeds 0x3FFF; each field stays within its domain.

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
    if packed > 0x3FFF {
        return None;
    }
    let initial = ((packed >> 9) & 0x1F) as u8;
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
    if current_packed > 0x3FFF || slot_kind > 3 || value > 21 {
        return None;
    }
    let (mut i, mut m, mut f, mut t) = bopomofo_unpack(current_packed)?;
    match slot_kind {
        0 => {
            if value > 21 {
                return None;
            }
            i = value;
        }
        1 => {
            if value > 3 {
                return None;
            }
            m = value;
        }
        2 => {
            if value > 13 {
                return None;
            }
            f = value;
        }
        3 => {
            if value > 5 {
                return None;
            }
            t = value;
        }
        _ => return None,
    }
    bopomofo_pack(i, m, f, t)
}
