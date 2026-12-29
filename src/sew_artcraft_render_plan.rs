// SPDX-License-Identifier: MIT OR Apache-2.0
//! ## Map
//! - Role: core/sew_artcraft_render_plan — Pure-Std ArtCraft/TextureCraft Material Parsing, Linear RGB & Decal SVG Planning Brick
//! - Inputs: `.mcmat` JSON text, fabric reference string, `(x_01mm, y_01mm, is_jump)` stitch points, render CLI parameters
//! - Outputs: Validated `McmatSpec`, mapped TextureCraft material id, deterministic SVG decal & batch JSON payloads
//! - Invariants:
//!   1. Zero external dependencies, zero mutable globals (`R09-2`), zero recursion (`R09-7`), nesting depth <= 2 (`R09-3`).
//!   2. Bounded stitch count (`MAX_DECAL_STITCHES = 20_000`) and strict `@domain` guards on all numeric parameters.
//!   3. Depth-aware JSON scanning prevents nested decoy key hijack, escaped-quote spoofing, and scientific notation bypass.

use std::fmt::Write as _;

pub const MAX_DECAL_STITCHES: usize = 20_000;
pub const MAX_JSON_SCAN_BYTES: usize = 262_144;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McmatSpec {
    pub fabric_ref: String,
    pub base_color_rgb: [u8; 3],
    pub roughness_milli: u16,
    pub yarn_width_01mm: u16,
}

/// Maps a sewing fabric reference name to TextureCraft's closest built-in fabric material ID.
/// @outputs: 6
pub fn map_fabric_ref_to_texturecraft(fabric_ref: &str) -> &'static str {
    let low = fabric_ref.trim().to_ascii_lowercase();
    if low.contains("canvas") || low.contains("linen") {
        return "linen";
    }
    if low.contains("denim") {
        return "denim";
    }
    if low.contains("leather") {
        return "leather";
    }
    if low.contains("velvet") {
        return "velvet";
    }
    if low.contains("wool") {
        return "wool";
    }
    "fabric"
}

/// Converts a single sRGB channel (`0..=255`) to linear RGB milli-units (`0..=1000`, gamma 2.2).
/// @outputs: 3
/// @domain: channel [0..255]
pub fn srgb_channel_to_linear_milli(channel: u8) -> u16 {
    if !(0..=255).contains(&channel) {
        return 0;
    }
    let norm = (channel as f64) / 255.0;
    let scaled = (norm.powf(2.2) * 1000.0).round();
    if scaled <= 0.0 {
        return 0;
    }
    if scaled >= 1000.0 {
        return 1000;
    }
    scaled as u16
}

/// Validates CLI rendering parameters for TextureCraft GPU path tracing.
/// @outputs: 2
/// @domain: samples [1..4096]
/// @domain: bounces [1..16]
/// @domain: width_px [64..4096]
/// @domain: height_px [64..4096]
pub fn validate_render_cli_params(samples: u32, bounces: u32, width_px: u32, height_px: u32) -> bool {
    if samples < 1 || samples > 4096 || bounces < 1 || bounces > 16 {
        return false;
    }
    if width_px < 64 || width_px > 4096 || height_px < 64 || height_px > 4096 {
        return false;
    }
    true
}

/// Escapes a string for safe JSON emission without external crates.
/// @outputs: 1
pub fn escape_json_str(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// Reads a JSON double-quoted string at byte index 0 of `s`, returning `(value, next_offset)`.
/// @outputs: 3
fn read_quoted_json_value(s: &str) -> Option<(String, usize)> {
    if !s.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut escaped = false;
    for (idx, ch) in s[1..].char_indices() {
        if escaped {
            out.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            return Some((out, idx + 2));
        }
        out.push(ch);
    }
    None
}

/// Advances string and `{}`/`[]` nesting state by one byte (`R09-3` flat helper).
/// @outputs: 3
/// @domain: b [0..255]
fn step_json_depths(b: u8, obj_d: &mut i32, arr_d: &mut i32, in_str: &mut bool, esc: &mut bool) -> bool {
    if !(0..=255).contains(&b) {
        return false;
    }
    if *in_str {
        if *esc { *esc = false; } else if b == b'\\' { *esc = true; } else if b == b'"' { *in_str = false; }
        return true;
    }
    match b {
        b'"' => *in_str = true,
        b'{' => *obj_d += 1,
        b'}' => *obj_d -= 1,
        b'[' => *arr_d += 1,
        b']' => *arr_d -= 1,
        _ => {}
    }
    *obj_d >= 0 && *arr_d >= 0
}

/// Validates balanced `{}`/`[]` framing with no trailing tokens after root object close.
/// @outputs: 2
fn is_balanced_json_object(json_text: &str) -> bool {
    let trimmed = json_text.trim_start_matches('\u{feff}').trim();
    if trimmed.len() > MAX_JSON_SCAN_BYTES || !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return false;
    }
    let bytes = trimmed.as_bytes();
    let (mut obj_d, mut arr_d, mut in_str, mut esc) = (0i32, 0i32, false, false);
    for (idx, &b) in bytes.iter().enumerate() {
        if !step_json_depths(b, &mut obj_d, &mut arr_d, &mut in_str, &mut esc) {
            return false;
        }
        if obj_d == 0 && arr_d == 0 && !in_str && idx + 1 < bytes.len() {
            return false;
        }
    }
    !in_str && obj_d == 0 && arr_d == 0
}

/// Updates `{}`/`[]` depth counters for a single non-quote JSON byte.
/// @outputs: 1
fn step_plain_json_brace(b: u8, obj_d: &mut i32, arr_d: &mut i32) {
    match b {
        b'{' => *obj_d += 1,
        b'}' => *obj_d -= 1,
        b'[' => *arr_d += 1,
        b']' => *arr_d -= 1,
        _ => {}
    }
}

/// Finds the value slice following a top-level `"key":` inside `obj_slice` (`obj_depth == 1 && arr_depth == 0`).
/// @outputs: 2
fn find_top_level_field_tail<'a>(obj_slice: &'a str, key: &str) -> Option<&'a str> {
    let bytes = obj_slice.as_bytes();
    let (mut obj_d, mut arr_d, mut i) = (0i32, 0i32, 0usize);
    while i < bytes.len() {
        let b = bytes[i];
        if b != b'"' {
            step_plain_json_brace(b, &mut obj_d, &mut arr_d);
            i += 1;
            continue;
        }
        let Some((tok, used)) = read_quoted_json_value(&obj_slice[i..]) else { return None; };
        let after_tok = obj_slice[i + used..].trim_start();
        if obj_d == 1 && arr_d == 0 && tok == key && after_tok.starts_with(':') {
            return Some(after_tok[1..].trim_start());
        }
        i += used;
    }
    None
}

/// Extracts a balanced `{ ... }` object slice from the start of `tail`.
/// @outputs: 2
fn extract_object_slice<'a>(tail: &'a str) -> Option<&'a str> {
    if !tail.starts_with('{') {
        return None;
    }
    let bytes = tail.as_bytes();
    let (mut obj_d, mut arr_d, mut in_str, mut esc) = (0i32, 0i32, false, false);
    for (idx, &b) in bytes.iter().enumerate() {
        if !step_json_depths(b, &mut obj_d, &mut arr_d, &mut in_str, &mut esc) {
            return None;
        }
        if obj_d == 0 && !in_str {
            return Some(&tail[..=idx]);
        }
    }
    None
}

/// Extracts a non-empty string field at top level of `obj_slice`.
/// @outputs: 2
fn extract_json_str_field(obj_slice: &str, key: &str) -> Option<String> {
    let tail = find_top_level_field_tail(obj_slice, key)?;
    let (val, _) = read_quoted_json_value(tail)?;
    if val.trim().is_empty() {
        return None;
    }
    Some(val)
}

/// Parses a strict JSON number token (supports scientific notation, rejects leading `+` or trailing garbage).
/// @outputs: 4
fn parse_strict_json_f64(tail: &str) -> Option<f64> {
    if tail.starts_with('+') {
        return None;
    }
    let token: String = tail
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E'))
        .collect();
    if token.is_empty() {
        return None;
    }
    let rest = &tail[token.len()..];
    if let Some(next_b) = rest.as_bytes().first() {
        if !next_b.is_ascii_whitespace() && !matches!(next_b, b',' | b'}' | b']') {
            return None;
        }
    }
    let v = token.parse::<f64>().ok()?;
    if v.is_finite() { Some(v) } else { None }
}

/// Parses a 3-element integer array `[r, g, b]` at top level (`0..=255`, rejects `+` prefix).
/// @outputs: 3
fn extract_rgb_triple(obj_slice: &str, key: &str) -> Option<[u8; 3]> {
    let tail = find_top_level_field_tail(obj_slice, key)?;
    if !tail.starts_with('[') {
        return None;
    }
    let close = tail.find(']')?;
    let inner = &tail[1..close];
    let mut rgb = [0u8; 3];
    let mut count = 0usize;
    for part in inner.split(',') {
        let p = part.trim();
        if count >= 3 || p.starts_with('+') {
            return None;
        }
        let val = p.parse::<i32>().ok()?;
        if !(0..=255).contains(&val) {
            return None;
        }
        rgb[count] = val as u8;
        count += 1;
    }
    if count == 3 { Some(rgb) } else { None }
}

/// Extracts an optional `yarn_width_mm` from top level or `embroidery_thread` sub-object (fail-closed if present & invalid).
/// @outputs: 5
fn parse_yarn_width_field(trimmed: &str) -> Result<f64, &'static str> {
    if let Some(tail) = find_top_level_field_tail(trimmed, "yarn_width_mm") {
        let v = parse_strict_json_f64(tail).ok_or("INVALID_YARN_WIDTH")?;
        return if (0.05..=2.0).contains(&v) { Ok(v) } else { Err("YARN_WIDTH_OUT_OF_DOMAIN") };
    }
    let Some(emb_tail) = find_top_level_field_tail(trimmed, "embroidery_thread") else {
        return Ok(0.40);
    };
    let emb_obj = extract_object_slice(emb_tail).ok_or("INVALID_EMBROIDERY_THREAD")?;
    let Some(tail) = find_top_level_field_tail(emb_obj, "yarn_width_mm") else {
        return Ok(0.40);
    };
    let v = parse_strict_json_f64(tail).ok_or("INVALID_YARN_WIDTH")?;
    if (0.05..=2.0).contains(&v) { Ok(v) } else { Err("YARN_WIDTH_OUT_OF_DOMAIN") }
}

/// Parses and validates an ArtCraft `.mcmat` JSON payload without external dependencies.
/// @outputs: 9
pub fn parse_mcmat_json(json_text: &str) -> Result<McmatSpec, &'static str> {
    if !is_balanced_json_object(json_text) {
        return Err("INVALID_MCMAT_JSON_FRAMING");
    }
    let trimmed = json_text.trim_start_matches('\u{feff}').trim();
    let fabric_ref = extract_json_str_field(trimmed, "fabric_ref").ok_or("MISSING_FABRIC_REF")?;
    let base_color_rgb = extract_rgb_triple(trimmed, "base_color_rgb").ok_or("INVALID_BASE_COLOR_RGB")?;
    let roughness = match find_top_level_field_tail(trimmed, "roughness") {
        Some(tail) => parse_strict_json_f64(tail).ok_or("INVALID_ROUGHNESS")?,
        None => 0.86,
    };
    if !(0.0..=1.0).contains(&roughness) {
        return Err("ROUGHNESS_OUT_OF_DOMAIN");
    }
    let yarn_mm = parse_yarn_width_field(trimmed)?;
    Ok(McmatSpec {
        fabric_ref,
        base_color_rgb,
        roughness_milli: (roughness * 1000.0).round() as u16,
        yarn_width_01mm: (yarn_mm * 10.0).round() as u16,
    })
}

/// Computes `(min_x, max_x, min_y, max_y)` bounds over bounded stitch points.
/// @outputs: 2
/// @domain: limit [1..20000]
fn compute_stitch_bounds(points: &[(i32, i32, bool)], limit: usize) -> (i32, i32, i32, i32) {
    if limit < 1 || limit > 20000 || limit > points.len() {
        return (0, 0, 0, 0);
    }
    let mut min_x = points[0].0;
    let mut max_x = points[0].0;
    let mut min_y = points[0].1;
    let mut max_y = points[0].1;
    let mut i = 1usize;
    while i < limit {
        let (x, y, _) = points[i];
        if x < min_x { min_x = x; }
        if x > max_x { max_x = x; }
        if y < min_y { min_y = y; }
        if y > max_y { max_y = y; }
        i += 1;
    }
    (min_x, max_x, min_y, max_y)
}

/// Appends one dual-stroke embroidery line segment to `svg` when not a jump (`R09-3` flat helper).
/// @outputs: 2
/// @domain: stroke_px [0.5..512.0]
/// @domain: inner_px [0.5..512.0]
fn append_stitch_svg_segment(
    svg: &mut String,
    prev: Option<(f64, f64)>,
    cur: (f64, f64),
    is_jump: bool,
    stroke_px: f64,
    inner_px: f64,
) {
    if !stroke_px.is_finite() || !inner_px.is_finite() || stroke_px < 0.5 || stroke_px > 512.0 || inner_px < 0.5 || inner_px > 512.0 {
        return;
    }
    let Some((ox, oy)) = prev else {
        return;
    };
    if is_jump {
        return;
    }
    let _ = writeln!(svg, "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#B8860B\" stroke-width=\"{:.2}\"/>", ox, oy, cur.0, cur.1, stroke_px);
    let _ = writeln!(svg, "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#E5B94C\" stroke-width=\"{:.2}\"/>", ox, oy, cur.0, cur.1, inner_px);
}

/// Builds a deterministic transparent SVG of embroidery stitches for TextureCraft decal import.
/// @outputs: 4
/// @domain: size_px [64..2048]
/// @domain: pad_px [0..512]
/// @domain: yarn_width_01mm [1..50]
pub fn build_stitch_decal_svg(
    points_01mm: &[(i32, i32, bool)],
    size_px: u32,
    pad_px: u32,
    yarn_width_01mm: u16,
) -> Result<String, &'static str> {
    if !(64..=2048).contains(&size_px) || pad_px > 512 || !(1..=50).contains(&yarn_width_01mm) {
        return Err("DECAL_SVG_DOMAIN");
    }
    if pad_px * 2 >= size_px || points_01mm.len() < 2 {
        return Err("DECAL_SVG_INSUFFICIENT_DATA");
    }
    let limit = points_01mm.len().min(MAX_DECAL_STITCHES);
    let (min_x, max_x, min_y, max_y) = compute_stitch_bounds(points_01mm, limit);
    let span_x = (max_x as f64) - (min_x as f64);
    let span_y = (max_y as f64) - (min_y as f64);
    let span = span_x.max(span_y).max(1.0);
    let scale = ((size_px - 2 * pad_px) as f64) / span;
    let cx = ((min_x as f64) + (max_x as f64)) * 0.5;
    let cy = ((min_y as f64) + (max_y as f64)) * 0.5;
    let stroke_px = ((yarn_width_01mm as f64) * scale).clamp(2.5, 512.0);
    let inner_px = (stroke_px * 0.55).clamp(1.2, 512.0);
    let half = (size_px as f64) * 0.5;

    let mut svg = String::with_capacity(limit * 64 + 256);
    let _ = writeln!(svg, "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">", size_px, size_px, size_px, size_px);
    let _ = writeln!(svg, "<rect width=\"{}\" height=\"{}\" fill=\"none\"/>", size_px, size_px);
    svg.push_str("<g fill=\"none\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n");
    let mut prev: Option<(f64, f64)> = None;
    for &(x, y, is_jump) in points_01mm.iter().take(limit) {
        let cur = (half + ((x as f64) - cx) * scale, half + ((y as f64) - cy) * scale);
        append_stitch_svg_segment(&mut svg, prev, cur, is_jump, stroke_px, inner_px);
        prev = Some(cur);
    }
    svg.push_str("</g></svg>\n");
    Ok(svg)
}

/// Formats a TextureCraft `batch` JSON script applying fabric material, tint, and optional embroidery decal.
/// @outputs: 4
/// @domain: roughness_milli [0..1000]
pub fn build_texturecraft_batch_json(
    tcraft_path: &str,
    mapped_material: &str,
    linear_rgb_milli: [u16; 3],
    roughness_milli: u16,
    decal_path: Option<&str>,
    decal_name: Option<&str>,
) -> Result<String, &'static str> {
    if roughness_milli > 1000 || linear_rgb_milli.iter().any(|&c| c > 1000) {
        return Err("BATCH_JSON_DOMAIN");
    }
    if tcraft_path.trim().is_empty() || mapped_material.trim().is_empty() {
        return Err("BATCH_JSON_EMPTY_ARG");
    }
    let tc_esc = escape_json_str(tcraft_path);
    let mat_esc = escape_json_str(mapped_material);
    let r = (linear_rgb_milli[0] as f64) * 0.001;
    let g = (linear_rgb_milli[1] as f64) * 0.001;
    let b = (linear_rgb_milli[2] as f64) * 0.001;
    let rough = (roughness_milli as f64) * 0.001;
    let mut decal_steps = String::new();
    if let (Some(dp), Some(dn)) = (decal_path, decal_name) {
        let dp_esc = escape_json_str(dp);
        let dn_esc = escape_json_str(dn);
        let _ = write!(
            decal_steps,
            ",\n    {{\"id\":\"resource.import\",\"params\":{{\"path\":\"{}\"}}}},\n    {{\"id\":\"layer.add.decal\",\"params\":{{\"name\":\"embroidery_motif\",\"image\":\"{}\",\"channel\":\"baseColor\",\"position\":[0.0,0.0,19.0],\"normal\":[0.0,0.0,1.0],\"up\":[0.0,1.0,0.0],\"size\":[85.0,85.0],\"depth\":16.0}}}}",
            dp_esc, dn_esc
        );
    }
    Ok(format!(
        "{{\n  \"open\": \"{}\",\n  \"steps\": [\n    {{\"id\":\"material.apply\",\"params\":{{\"material\":\"{}\"}}}},\n    {{\"id\":\"layer.add.fill\",\"params\":{{\"name\":\"mcmat_canvas_tint\",\"color\":[{:.4},{:.4},{:.4}],\"roughness\":{:.3},\"metallic\":0.0}}}},\n    {{\"id\":\"layer.blend\",\"params\":{{\"channel\":\"baseColor\",\"mode\":\"multiply\",\"opacity\":0.65}}}}{}\n  ],\n  \"save\": \"{}\"\n}}\n",
        tc_esc, mat_esc, r, g, b, rough, decal_steps, tc_esc
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_golden_mcmat_and_linear_rgb() {
        assert_eq!(map_fabric_ref_to_texturecraft("canvas_12oz"), "linen");
        assert_eq!(map_fabric_ref_to_texturecraft("denim_raw"), "denim");
        assert_eq!(srgb_channel_to_linear_milli(214), 680);
        assert_eq!(srgb_channel_to_linear_milli(198), 573);
        assert_eq!(srgb_channel_to_linear_milli(174), 431);

        let raw = r#"{"schema":"artcraft.mcmat.v1","fabric_ref":"canvas_12oz","base_color_rgb":[214,198,174],"roughness":0.86,"embroidery_thread":{"yarn_width_mm":0.40}}"#;
        let parsed = match parse_mcmat_json(raw) {
            Ok(v) => v,
            // @safety-proof: unit test fail-fast on unexpected Err
            Err(e) => panic!("expected valid mcmat: {e}"),
        };
        assert_eq!(parsed.fabric_ref, "canvas_12oz");
        assert_eq!(parsed.base_color_rgb, [214, 198, 174]);
        assert_eq!(parsed.roughness_milli, 860);
        assert_eq!(parsed.yarn_width_01mm, 4);
    }

    /// @outputs: 1
    #[test]
    fn test_redteam_shells_sh12_to_sh15() {
        // SH-12: Nested decoy key hijack & escaped-quote spoofing
        let hijack = r#"{"embroidery_thread":{"fabric_ref":"leather","base_color_rgb":[0,0,0],"roughness":0.10},"fabric_ref":"canvas","base_color_rgb":[214,198,174],"roughness":0.86}"#;
        let p_hijack = match parse_mcmat_json(hijack) {
            Ok(v) => v,
            // @safety-proof: unit test fail-fast on unexpected Err
            Err(e) => panic!("expected valid top-level fields: {e}"),
        };
        assert_eq!(p_hijack.fabric_ref, "canvas");
        assert_eq!(p_hijack.roughness_milli, 860);

        let escaped = r#"{"note":"\"fabric_ref\":\"leather\"","fabric_ref":"canvas","base_color_rgb":[214,198,174]}"#;
        assert!(parse_mcmat_json(escaped).is_ok());

        // SH-13: Scientific notation domain bypass
        assert!(parse_mcmat_json(r#"{"fabric_ref":"canvas","base_color_rgb":[214,198,174],"roughness":1e2}"#).is_err());
        assert!(parse_mcmat_json(r#"{"fabric_ref":"canvas","base_color_rgb":[214,198,174],"yarn_width_mm":1e-9}"#).is_err());
        assert!(parse_mcmat_json(r#"{"fabric_ref":"canvas","base_color_rgb":[214,198,174],"roughness":5e-1}"#).is_ok());

        // SH-14: Fail-open defaults, whitespace fabric_ref, bracket imbalance, +10
        assert!(parse_mcmat_json(r#"{"fabric_ref":"   ","base_color_rgb":[10,20,30]}"#).is_err());
        assert!(parse_mcmat_json(r#"{"fabric_ref":"canvas","base_color_rgb":[10,20,30],"roughness":"BAD"}"#).is_err());
        assert!(parse_mcmat_json(r#"{"fabric_ref":"canvas","base_color_rgb":[+10,20,30]}"#).is_err());
        assert!(parse_mcmat_json(r#"{"fabric_ref":"canvas","base_color_rgb":[10,20,30],"broken":[1,2}"#).is_err());

        // SH-15: i32 arithmetic overflow in decal SVG bounds & tiny cluster stroke clamp
        assert!(build_stitch_decal_svg(&[(i32::MIN, 0, false), (i32::MAX, 0, false)], 512, 48, 4).is_ok());
        let tiny_svg = match build_stitch_decal_svg(&[(0, 0, false), (1, 1, false)], 512, 48, 4) {
            Ok(s) => s,
            // @safety-proof: unit test fail-fast on unexpected Err
            Err(e) => panic!("expected tiny cluster svg: {e}"),
        };
        assert!(tiny_svg.contains("stroke=\"#B8860B\""));
        assert!(parse_mcmat_json(r#"{"fabric_ref":"canvas","base_color_rgb":[10,20,30],"roughness":0.86foo}"#).is_err());
    }

    /// @outputs: 1
    #[test]
    fn test_decal_svg_and_batch_json_escaping() {
        let pts = [(0, 0, false), (160, 900, false)];
        let svg = match build_stitch_decal_svg(&pts, 512, 48, 4) {
            Ok(s) => s,
            // @safety-proof: unit test fail-fast on unexpected Err
            Err(e) => panic!("expected valid svg: {e}"),
        };
        assert!(svg.contains("stroke=\"#B8860B\""));
        assert!(build_stitch_decal_svg(&[(0, 0, false)], 512, 48, 4).is_err());

        let batch = match build_texturecraft_batch_json("a\"b.tcraft", "linen", [680, 573, 431], 860, None, None) {
            Ok(b) => b,
            // @safety-proof: unit test fail-fast on unexpected Err
            Err(e) => panic!("expected valid batch: {e}"),
        };
        assert!(batch.contains("a\\\"b.tcraft"));
    }
}
