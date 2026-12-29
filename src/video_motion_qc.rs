//! ## Map
//! - Role: Pure 09-contract algorithms for true >= 24fps living-animation QC, Ken Burns rigid-motion detection,
//!   high-privilege director/screenwriter hold-waiver RBAC, shot cadence, kinetic prompt linting, and -14 LUFS loudness gating.
//! - Inputs: Per-frame MAD arrays, 4x4 block motion vectors, waiver policy fields, shot types/durations, prompts, and loudness readings.
//! - Outputs: Motion series metrics, non-rigid residual & Ken Burns flag, RBAC waiver verdict, cadence/prompt/loudness lint verdicts.
//! - Invariants: Zero external deps; zero unsafe; zero unwrap; zero recursion; nesting <= 2; bounded loops; full @domain guards.

const MAX_FRAMES: usize = 2400;
const MIN_FPS: f64 = 1.0;
const MAX_FPS: f64 = 240.0;
const MAX_WAIVER_RATIO: f64 = 0.15;
const WAIVER_TOLERANCE_SEC: f64 = 0.10;
const TEMPO_GRAY_W: usize = 160;
const TEMPO_GRAY_H: usize = 90;
const TEMPO_GRAY_BYTES: usize = TEMPO_GRAY_W * TEMPO_GRAY_H;
const TEMPO_PIXEL_DIFF_THRESH: i32 = 12;
const TEMPO_QUIET_AREA_MAX: f64 = 0.014;
const TEMPO_QUIET_CENTER_MAX: f64 = 0.012;
const TEMPO_BRIDGE_AREA_MAX: f64 = 0.018;
const TEMPO_MIN_QUIET_SAMPLES: usize = 7;
const TEMPO_MAX_SAMPLES: usize = 1200;

/// Time interval and area metrics for a tempo lull or active window.
#[derive(Debug, Clone, PartialEq)]
pub struct TempoSpan {
    pub start_sec: f64,
    pub end_sec: f64,
    pub first_frame: usize,
    pub last_frame: usize,
    pub mean_area: f64,
    pub peak_area: f64,
}

/// Summary metrics and editorial inspect cues from `analyze_tempo_frames`.
#[derive(Debug, Clone, PartialEq)]
pub struct TempoReport {
    pub body_sec: f64,
    pub tail_ignored_sec: f64,
    pub sample_count: usize,
    pub median_area: f64,
    pub median_center: f64,
    pub median_outer: f64,
    pub localized_fraction: f64,
    pub broad_fraction: f64,
    pub quiet_runs: Vec<TempoSpan>,
    pub inspect_windows: Vec<TempoSpan>,
    pub strongest: Option<TempoSpan>,
}

/// Summary of frame-to-frame motion activity and frozen intervals.
#[derive(Debug, Clone, PartialEq)]
pub struct MotionSeriesStats {
    pub effective_fps: f64,
    pub frozen_ratio: f64,
    pub max_frozen_streak_sec: f64,
    pub frozen_segments: Vec<(f64, f64)>,
}

/// Summary of 4x4 block motion decomposition against a rigid translation + radial zoom model.
#[derive(Debug, Clone, PartialEq)]
pub struct NonRigidMotionStats {
    pub global_motion_mag: f64,
    pub non_rigid_residual: f64,
    pub is_ken_burns_suspect: bool,
}

/// @outputs: 0
fn close_frozen_run(
    cur_start: &mut Option<usize>,
    idx: usize,
    dt: f64,
    max_streak: &mut usize,
    segments: &mut Vec<(f64, f64)>,
) {
    if let Some(s) = cur_start.take() {
        let len = idx - s;
        *max_streak = (*max_streak).max(len);
        segments.push((s as f64 * dt, idx as f64 * dt));
    }
}

/// @outputs: 1
/// @domain: fps [1.0..240.0]
/// @domain: freeze_mad_thresh [0.0..50.0]
pub fn analyze_frame_motion_series(
    frame_mad: &[f64],
    fps: f64,
    freeze_mad_thresh: f64,
) -> Result<MotionSeriesStats, String> {
    if !fps.is_finite() || !(MIN_FPS..=MAX_FPS).contains(&fps) {
        return Err(format!("fps out of domain [{MIN_FPS}..{MAX_FPS}]: {fps}"));
    }
    if !freeze_mad_thresh.is_finite() || !(0.0..=50.0).contains(&freeze_mad_thresh) {
        return Err(format!("freeze_mad_thresh out of domain [0.0..50.0]: {freeze_mad_thresh}"));
    }
    if frame_mad.is_empty() || frame_mad.len() > MAX_FRAMES {
        return Err(format!("frame_mad len out of domain [1..{MAX_FRAMES}]: {}", frame_mad.len()));
    }
    let dt = 1.0 / fps;
    let total = frame_mad.len();
    let mut frozen_count = 0_usize;
    let mut active_count = 0_usize;
    let mut cur_start: Option<usize> = None;
    let mut max_streak = 0_usize;
    let mut segments: Vec<(f64, f64)> = Vec::new();
    for (idx, &mad) in frame_mad.iter().enumerate() {
        if !mad.is_finite() || mad < 0.0 {
            return Err(format!("Invalid frame MAD at index {idx}: {mad}"));
        }
        if mad <= freeze_mad_thresh {
            frozen_count += 1;
            cur_start.get_or_insert(idx);
            continue;
        }
        active_count += 1;
        close_frozen_run(&mut cur_start, idx, dt, &mut max_streak, &mut segments);
    }
    close_frozen_run(&mut cur_start, total, dt, &mut max_streak, &mut segments);
    let effective_fps = ((active_count + 1) as f64 / (total + 1) as f64) * fps;
    let frozen_ratio = frozen_count as f64 / total as f64;
    Ok(MotionSeriesStats {
        effective_fps,
        frozen_ratio,
        max_frozen_streak_sec: max_streak as f64 * dt,
        frozen_segments: segments,
    })
}

/// @outputs: 1
/// @domain: block_dx [-64.0..64.0]
/// @domain: block_dy [-64.0..64.0]
pub fn compute_non_rigid_motion_score(
    block_dx: &[f64; 16],
    block_dy: &[f64; 16],
) -> Result<NonRigidMotionStats, String> {
    let coords: [f64; 4] = [-1.5, -0.5, 0.5, 1.5];
    let mut sum_dx = 0.0_f64;
    let mut sum_dy = 0.0_f64;
    let mut r2_sum = 0.0_f64;
    let mut rad_dot = 0.0_f64;
    for i in 0..16 {
        let dx = block_dx[i];
        let dy = block_dy[i];
        if !dx.is_finite() || !dy.is_finite() || dx.abs() > 64.0 || dy.abs() > 64.0 {
            return Err(format!("Motion vector out of domain [-64..64] at block {i}"));
        }
        sum_dx += dx;
        sum_dy += dy;
    }
    let mean_dx = sum_dx / 16.0;
    let mean_dy = sum_dy / 16.0;
    for i in 0..16 {
        let cx = coords[i % 4];
        let cy = coords[i / 4];
        r2_sum += cx * cx + cy * cy;
        rad_dot += (block_dx[i] - mean_dx) * cx + (block_dy[i] - mean_dy) * cy;
    }
    let zoom = if r2_sum > 1e-9 { rad_dot / r2_sum } else { 0.0 };
    let mut res_sq_sum = 0.0_f64;
    let mut mag_sum = 0.0_f64;
    for i in 0..16 {
        let cx = coords[i % 4];
        let cy = coords[i / 4];
        let pred_dx = mean_dx + zoom * cx;
        let pred_dy = mean_dy + zoom * cy;
        let rx = block_dx[i] - pred_dx;
        let ry = block_dy[i] - pred_dy;
        res_sq_sum += rx * rx + ry * ry;
        mag_sum += (block_dx[i] * block_dx[i] + block_dy[i] * block_dy[i]).sqrt();
    }
    let global_mag = mag_sum / 16.0;
    let residual = (res_sq_sum / 16.0).sqrt();
    let is_ken_burns = global_mag >= 0.35 && residual < 0.22 * global_mag.max(1.0);
    Ok(NonRigidMotionStats {
        global_motion_mag: global_mag,
        non_rigid_residual: residual,
        is_ken_burns_suspect: is_ken_burns,
    })
}

/// @outputs: 1
pub fn intent_max_hold_cap(intent_type: &str) -> Result<f64, String> {
    match intent_type {
        "DEADPAN_BEAT" => Ok(2.0),
        "COMEDIC_SHOCK_FREEZE" => Ok(2.5),
        "IMPACT_HITSTOP" => Ok(0.25),
        "HARMONY_POSTCARD" => Ok(3.5),
        "CONTEMPLATIVE_MA" => Ok(4.0),
        _ => Err(format!("UNKNOWN_INTENT_TYPE: {intent_type}")),
    }
}

/// @outputs: 1
/// @domain: max_hold_sec [0.05..4.0]
/// @domain: actual_hold_sec [0.0..60.0]
/// @domain: episode_waived_ratio [0.0..1.0]
pub fn validate_hold_waiver_policy(
    role: &str,
    stage: &str,
    intent_type: &str,
    max_hold_sec: f64,
    actual_hold_sec: f64,
    episode_waived_ratio: f64,
) -> Result<(), String> {
    let role_ok = matches!(role, "human_director" | "lead_director" | "lead_screenwriter");
    if !role_ok {
        return Err(format!("UNAUTHORIZED_WAIVER_ROLE: {role}"));
    }
    if stage != "storyboard_lock" {
        return Err(format!("INVALID_APPROVAL_STAGE: {stage} (must be storyboard_lock)"));
    }
    let cap = intent_max_hold_cap(intent_type)?;
    if !max_hold_sec.is_finite() || max_hold_sec < 0.05 || max_hold_sec > cap {
        return Err(format!("WAIVER_CAP_EXCEEDED: {intent_type} max_hold_sec={max_hold_sec:.2} > cap={cap:.2}"));
    }
    if !actual_hold_sec.is_finite() || !(0.0..=60.0).contains(&actual_hold_sec) {
        return Err(format!("actual_hold_sec out of domain [0.0..60.0]: {actual_hold_sec}"));
    }
    if actual_hold_sec > max_hold_sec + WAIVER_TOLERANCE_SEC {
        return Err(format!("WAIVER_EXCEEDED: actual={actual_hold_sec:.2}s > approved={max_hold_sec:.2}s+{WAIVER_TOLERANCE_SEC:.2}s"));
    }
    if !episode_waived_ratio.is_finite() || !(0.0..=1.0).contains(&episode_waived_ratio) {
        return Err(format!("episode_waived_ratio out of domain [0.0..1.0]: {episode_waived_ratio}"));
    }
    if episode_waived_ratio > MAX_WAIVER_RATIO + 1e-6 {
        return Err(format!("EPISODE_WAIVER_BUDGET_EXCEEDED: {episode_waived_ratio:.3} > {MAX_WAIVER_RATIO:.3}"));
    }
    Ok(())
}

/// @outputs: 1
/// @domain: duration_sec [0.1..60.0]
pub fn evaluate_shot_cadence(shot_type: &str, duration_sec: f64) -> Result<(), String> {
    if !duration_sec.is_finite() || !(0.1..=60.0).contains(&duration_sec) {
        return Err(format!("duration_sec out of domain [0.1..60.0]: {duration_sec}"));
    }
    let max_dur = match shot_type {
        "action" => 3.0,
        "dialogue" => 4.5,
        "establishing" => 4.0,
        "transition" => 3.0,
        _ => return Err(format!("UNKNOWN_SHOT_TYPE: {shot_type}")),
    };
    if duration_sec > max_dur {
        return Err(format!("SHOT_CADENCE_EXCEEDED: {shot_type} duration={duration_sec:.2}s > max={max_dur:.2}s"));
    }
    Ok(())
}

/// @outputs: 1
pub fn lint_kinetic_prompt(prompt: &str, shot_type: &str) -> Result<Vec<String>, String> {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        return Err("Empty prompt rejected".to_string());
    }
    if !matches!(shot_type, "action" | "dialogue" | "establishing" | "transition") {
        return Err(format!("UNKNOWN_SHOT_TYPE: {shot_type}"));
    }
    let lower = trimmed.to_ascii_lowercase();
    let banned = [
        "wallpaper",
        "still illustration",
        "static portrait",
        "static photograph",
        "slideshow",
        "frozen",
        "poster",
        "masterpiece",
        "8k artstation",
    ];
    let mut errors: Vec<String> = Vec::new();
    for term in banned {
        if has_phrase_or_word(&lower, term) {
            errors.push(format!("BANNED_STATIC_TERM: {term}"));
        }
    }
    let tokens: Vec<&str> = lower.split(|c: char| !c.is_ascii_alphanumeric()).filter(|s| !s.is_empty()).collect();
    let primary_verbs = [
        "dive", "dives", "diving", "clash", "clashes", "burst", "bursts", "sweep", "sweeps",
        "turn", "turns", "glance", "glances", "blink", "blinks", "breathe", "breathes",
        "raise", "raises", "smile", "smiles", "nod", "nods", "speak", "speaks", "fly", "flies",
        "fall", "falls", "splash", "splashes", "plunge", "plunges", "strike", "strikes",
        "dash", "dashes", "tilt", "tilts", "leap", "leaps", "spin", "spins", "roll", "rolls",
    ];
    if !primary_verbs.iter().any(|w| tokens.contains(w)) {
        errors.push("MISSING_PRIMARY_ACTION_VERB".to_string());
    }
    let secondary_terms = [
        "feather", "feathers", "hair", "cloth", "silk", "scarf", "garland", "robe", "water",
        "ripple", "ripples", "droplet", "droplets", "dust", "mote", "motes", "shadow", "shadows",
        "cloud", "clouds", "wave", "waves", "wind", "petal", "petals", "leaf", "leaves",
        "mist", "smoke", "spark", "sparks", "breeze", "flutter", "flutters", "sway", "sways",
        "drift", "drifts", "stream", "streams",
    ];
    if !secondary_terms.iter().any(|w| tokens.contains(w)) {
        errors.push("MISSING_SECONDARY_OR_ENV_MOTION".to_string());
    }
    Ok(errors)
}

/// @outputs: 1
fn has_phrase_or_word(lower: &str, term: &str) -> bool {
    if term.contains(' ') {
        return lower.contains(term);
    }
    lower.split(|c: char| !c.is_ascii_alphanumeric()).any(|tok| tok == term)
}

/// @outputs: 1
/// @domain: integrated_lufs [-70.0..0.0]
/// @domain: true_peak_dbtp [-70.0..12.0]
pub fn evaluate_loudness_spec(integrated_lufs: f64, true_peak_dbtp: f64) -> Result<(), String> {
    if !integrated_lufs.is_finite() || !(-70.0..=0.0).contains(&integrated_lufs) {
        return Err(format!("integrated_lufs out of domain [-70..0]: {integrated_lufs}"));
    }
    if !true_peak_dbtp.is_finite() || !(-70.0..=12.0).contains(&true_peak_dbtp) {
        return Err(format!("true_peak_dbtp out of domain [-70..12]: {true_peak_dbtp}"));
    }
    if integrated_lufs < -16.0 || integrated_lufs > -12.0 {
        return Err(format!("LOUDNESS_OUT_OF_RANGE: {integrated_lufs:.2} LUFS (target -14.0 +/- 2.0)"));
    }
    if true_peak_dbtp > -1.0 {
        return Err(format!("TRUE_PEAK_EXCEEDED: {true_peak_dbtp:.2} dBTP (max -1.0 dBTP)"));
    }
    Ok(())
}

/// Genre-specific director's ruler specification.
#[derive(Debug, Clone, PartialEq)]
pub struct GenreRulerSpec {
    pub genre: &'static str,
    pub max_shot_sec: f64,
    pub min_non_rigid_residual: f64,
    pub max_long_freeze_ratio: f64,
    pub allowed_intents: &'static [&'static str],
    pub mandatory_weapons: &'static [&'static str],
    pub forbidden_weapons: &'static [&'static str],
}

/// @outputs: 1
pub fn genre_ruler_spec(genre: &str) -> Result<GenreRulerSpec, String> {
    match genre {
        "sakuga_action" => Ok(GenreRulerSpec {
            genre: "sakuga_action",
            max_shot_sec: 3.0,
            min_non_rigid_residual: 1.20,
            max_long_freeze_ratio: 0.05,
            allowed_intents: &["IMPACT_HITSTOP", "HARMONY_POSTCARD"],
            mandatory_weapons: &["FL2VA_large_displacement", "bg_smear_parallax", "bw_impact_flash_2_4f", "pure_foley_no_vo"],
            forbidden_weapons: &["long_static_dialogue", "soft_ken_burns_zoom"],
        }),
        "purana_hybrid" => Ok(GenreRulerSpec {
            genre: "purana_hybrid",
            max_shot_sec: 4.0,
            min_non_rigid_residual: 0.70,
            max_long_freeze_ratio: 0.05,
            allowed_intents: &["DEADPAN_BEAT", "COMEDIC_SHOCK_FREEZE", "IMPACT_HITSTOP", "HARMONY_POSTCARD", "CONTEMPLATIVE_MA"],
            mandatory_weapons: &["frame_story_mirror_cutback", "jcut_match_cut", "serious_comedic_contrast"],
            forbidden_weapons: &["tpad_clone_hold", "single_shot_9s_narration"],
        }),
        "dialogue_comedy" => Ok(GenreRulerSpec {
            genre: "dialogue_comedy",
            max_shot_sec: 4.5,
            min_non_rigid_residual: 0.35,
            max_long_freeze_ratio: 0.05,
            allowed_intents: &["DEADPAN_BEAT", "COMEDIC_SHOCK_FREEZE", "HARMONY_POSTCARD"],
            mandatory_weapons: &["shot_reverse_shot", "reaction_cutback", "audio_drop_cue"],
            forbidden_weapons: &["bw_impact_flash_spam", "IMPACT_HITSTOP"],
        }),
        "literary_drama" => Ok(GenreRulerSpec {
            genre: "literary_drama",
            max_shot_sec: 7.0,
            min_non_rigid_residual: 0.20,
            max_long_freeze_ratio: 0.05,
            allowed_intents: &["CONTEMPLATIVE_MA", "HARMONY_POSTCARD"],
            mandatory_weapons: &["slow_organic_push_in", "natural_foley_ambience", "micro_acting_two_beat"],
            forbidden_weapons: &["bw_impact_flash", "whip_pan", "speed_lines", "IMPACT_HITSTOP", "COMEDIC_SHOCK_FREEZE"],
        }),
        "scenic_atmosphere" => Ok(GenreRulerSpec {
            genre: "scenic_atmosphere",
            max_shot_sec: 10.0,
            min_non_rigid_residual: 0.12,
            max_long_freeze_ratio: 0.03,
            allowed_intents: &["CONTEMPLATIVE_MA"],
            mandatory_weapons: &["living_env_parallax", "ambient_wind_water_light"],
            forbidden_weapons: &["action_5beat_cuts", "bw_impact_flash", "whip_pan", "IMPACT_HITSTOP", "DEADPAN_BEAT", "COMEDIC_SHOCK_FREEZE"],
        }),
        _ => Err(format!("UNKNOWN_GENRE: {genre}")),
    }
}

/// @outputs: 1
/// @domain: total_dur_sec [0.001..86400.0]
/// @domain: min_long_sec [0.001..60.0]
pub fn compute_long_freeze_ratio(segments: &[(f64, f64)], total_dur_sec: f64, min_long_sec: f64) -> Result<f64, String> {
    if !total_dur_sec.is_finite() || !(0.001..=86_400.0).contains(&total_dur_sec) || !min_long_sec.is_finite() || !(0.001..=60.0).contains(&min_long_sec) {
        return Err("INVALID_FREEZE_DURATION_DOMAIN".to_string());
    }
    let mut long_sum = 0.0_f64;
    for &(s, e) in segments {
        if !s.is_finite() || !e.is_finite() || s < 0.0 || e < s {
            return Err(format!("INVALID_FREEZE_SEGMENT: ({s}, {e})"));
        }
        let d = e - s;
        if d >= min_long_sec {
            long_sum += d;
        }
    }
    Ok((long_sum / total_dur_sec).clamp(0.0, 1.0))
}

/// @outputs: 1
pub fn measure_center_outer_diff(prev: &[u8], cur: &[u8]) -> Result<(f64, f64, f64), String> {
    if prev.len() < TEMPO_GRAY_BYTES || cur.len() < TEMPO_GRAY_BYTES {
        return Err(format!("Frame buffer len < {TEMPO_GRAY_BYTES}: prev={}, cur={}", prev.len(), cur.len()));
    }
    let mut changed_total = 0_usize;
    let mut changed_center = 0_usize;
    let mut center_total = 0_usize;
    for y in 0..TEMPO_GRAY_H {
        let in_y = (22..68).contains(&y);
        let row = y * TEMPO_GRAY_W;
        for x in 0..TEMPO_GRAY_W {
            let idx = row + x;
            let diff = (prev[idx] as i32 - cur[idx] as i32).abs();
            let hit = usize::from(diff > TEMPO_PIXEL_DIFF_THRESH);
            let in_center = in_y && (40..120).contains(&x);
            changed_total += hit;
            center_total += usize::from(in_center);
            changed_center += usize::from(in_center && hit == 1);
        }
    }
    let outer_total = TEMPO_GRAY_BYTES.saturating_sub(center_total).max(1);
    let changed_outer = changed_total.saturating_sub(changed_center);
    Ok((
        changed_total as f64 / TEMPO_GRAY_BYTES as f64,
        changed_center as f64 / center_total.max(1) as f64,
        changed_outer as f64 / outer_total as f64,
    ))
}

/// @outputs: 1
pub fn median_sorted(vals: &[f64]) -> f64 {
    if vals.is_empty() {
        return 0.0;
    }
    let mut s = vals.to_vec();
    s.sort_by(f64::total_cmp);
    let mid = s.len() / 2;
    if s.len() % 2 == 1 {
        s[mid]
    } else {
        0.5 * (s[mid - 1] + s[mid])
    }
}

/// @outputs: 1
/// @domain: lo [0..1200]
/// @domain: hi [1..1200]
pub fn build_tempo_span(
    samples: &[(f64, usize, usize, f64, f64, f64)],
    lo: usize,
    hi: usize,
) -> Result<TempoSpan, String> {
    if lo >= hi || hi > samples.len() {
        return Err(format!("Invalid tempo span bounds [{lo}..{hi}) for len={}", samples.len()));
    }
    let slice = &samples[lo..hi];
    let mut sum_a = 0.0_f64;
    let mut peak_a = 0.0_f64;
    for row in slice {
        sum_a += row.3;
        peak_a = peak_a.max(row.3);
    }
    let start_sec = (slice[0].0 - 0.2).max(0.0);
    let end_sec = slice[slice.len() - 1].0;
    Ok(TempoSpan {
        start_sec,
        end_sec,
        first_frame: slice[0].1,
        last_frame: slice[slice.len() - 1].2,
        mean_area: sum_a / slice.len().max(1) as f64,
        peak_area: peak_a,
    })
}

/// @outputs: 1
pub fn extract_quiet_runs(samples: &[(f64, usize, usize, f64, f64, f64)]) -> Vec<TempoSpan> {
    let n = samples.len();
    let base: Vec<bool> = samples
        .iter()
        .map(|r| r.3 < TEMPO_QUIET_AREA_MAX && r.4 < TEMPO_QUIET_CENTER_MAX)
        .collect();
    let mut quiet = base.clone();
    for i in 1..n.saturating_sub(1) {
        if base[i - 1] && base[i + 1] && samples[i].3 < TEMPO_BRIDGE_AREA_MAX {
            quiet[i] = true;
        }
    }
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut start: Option<usize> = None;
    for (i, &q) in quiet.iter().enumerate() {
        if q {
            start.get_or_insert(i);
            continue;
        }
        if let Some(s) = start.take().filter(|&s| i - s >= TEMPO_MIN_QUIET_SAMPLES) {
            runs.push((s, i));
        }
    }
    if let Some(s) = start.take().filter(|&s| n - s >= TEMPO_MIN_QUIET_SAMPLES) {
        runs.push((s, n));
    }
    runs.sort_by(|a, b| (b.1 - b.0).cmp(&(a.1 - a.0)));
    runs.into_iter().filter_map(|(lo, hi)| build_tempo_span(samples, lo, hi).ok()).collect()
}

/// @outputs: 1
/// @domain: window_sec [0.4..5.0]
pub fn extract_inspect_and_strongest(
    samples: &[(f64, usize, usize, f64, f64, f64)],
    window_sec: f64,
) -> Result<(Vec<TempoSpan>, Option<TempoSpan>), String> {
    if !window_sec.is_finite() || !(0.4..=5.0).contains(&window_sec) {
        return Err(format!("window_sec out of domain [0.4..5.0]: {window_sec}"));
    }
    let n = samples.len();
    if n == 0 {
        return Ok((Vec::new(), None));
    }
    let w = ((10.0 * window_sec).round() as usize).saturating_sub(1).clamp(1, n);
    let mut costs: Vec<(usize, f64)> = Vec::with_capacity(n - w + 1);
    for i in 0..=(n - w) {
        let mut acc = 0.0_f64;
        for row in &samples[i..i + w] {
            acc += 0.72 * row.3 + 0.28 * row.4;
        }
        costs.push((i, acc / w as f64));
    }
    let mut order = costs.clone();
    order.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    let mut picked: Vec<usize> = Vec::new();
    for (idx, _) in &order {
        if picked.iter().all(|k| idx.abs_diff(*k) >= w + 1) {
            picked.push(*idx);
        }
        if picked.len() >= 3 {
            break;
        }
    }
    let inspect: Vec<TempoSpan> = picked
        .into_iter()
        .filter_map(|i| build_tempo_span(samples, i, i + w).ok())
        .collect();
    let best = costs
        .iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .and_then(|(i, _)| build_tempo_span(samples, *i, *i + w).ok());
    Ok((inspect, best))
}

/// @outputs: 1
/// @domain: n_frames [3..2400]
/// @domain: fps [1.0..240.0]
/// @domain: body_sec [0.1..2400.0]
fn collect_tempo_samples(
    buf: &[u8],
    n_frames: usize,
    fps: f64,
    body_sec: f64,
) -> Result<Vec<(f64, usize, usize, f64, f64, f64)>, String> {
    if !fps.is_finite() || !(MIN_FPS..=MAX_FPS).contains(&fps) {
        return Err(format!("fps out of domain [{MIN_FPS}..{MAX_FPS}]: {fps}"));
    }
    if !body_sec.is_finite() || !(0.1..=2400.0).contains(&body_sec) {
        return Err(format!("body_sec out of domain [0.1..2400.0]: {body_sec}"));
    }
    if !(3..=MAX_FRAMES).contains(&n_frames) || buf.len() < n_frames * TEMPO_GRAY_BYTES {
        return Err(format!("Insufficient decoded frame buffer: n_frames={n_frames}"));
    }
    let mut samples: Vec<(f64, usize, usize, f64, f64, f64)> = Vec::new();
    let mut step_k = 2_usize;
    while samples.len() < TEMPO_MAX_SAMPLES {
        let t = step_k as f64 * 0.1;
        if t > body_sec + 1e-6 {
            break;
        }
        let cur_idx = ((t * fps).round() as usize).min(n_frames - 1);
        let prev_idx = (((t - 0.2).max(0.0) * fps).round() as usize).min(cur_idx.saturating_sub(1));
        let prev = &buf[prev_idx * TEMPO_GRAY_BYTES..(prev_idx + 1) * TEMPO_GRAY_BYTES];
        let cur = &buf[cur_idx * TEMPO_GRAY_BYTES..(cur_idx + 1) * TEMPO_GRAY_BYTES];
        let (area, center, outer) = measure_center_outer_diff(prev, cur)?;
        samples.push((t, prev_idx, cur_idx, area, center, outer));
        step_k += 1;
    }
    Ok(samples)
}

/// @outputs: 1
/// @domain: n_frames [3..2400]
/// @domain: fps [1.0..240.0]
/// @domain: tail_sec [0.0..10.0]
/// @domain: window_sec [0.4..5.0]
pub fn analyze_tempo_frames(
    buf: &[u8],
    n_frames: usize,
    fps: f64,
    tail_sec: f64,
    window_sec: f64,
) -> Result<TempoReport, String> {
    if !fps.is_finite() || !(MIN_FPS..=MAX_FPS).contains(&fps) {
        return Err(format!("fps out of domain [{MIN_FPS}..{MAX_FPS}]: {fps}"));
    }
    if !tail_sec.is_finite() || !(0.0..=10.0).contains(&tail_sec) {
        return Err(format!("tail_sec out of domain [0.0..10.0]: {tail_sec}"));
    }
    if !window_sec.is_finite() || !(0.4..=5.0).contains(&window_sec) {
        return Err(format!("window_sec out of domain [0.4..5.0]: {window_sec}"));
    }
    if !(3..=MAX_FRAMES).contains(&n_frames) || buf.len() < n_frames * TEMPO_GRAY_BYTES {
        return Err(format!("Insufficient decoded frame buffer for tempo analysis: n_frames={n_frames}"));
    }
    let dur = n_frames as f64 / fps;
    let eff_tail = if dur > tail_sec + 0.5 { tail_sec } else { 0.0 };
    let body_sec = (dur - eff_tail).max(0.2);
    let samples = collect_tempo_samples(buf, n_frames, fps, body_sec)?;
    if samples.is_empty() {
        return Err("No 100ms tempo samples generated".to_string());
    }
    let areas: Vec<f64> = samples.iter().map(|r| r.3).collect();
    let centers: Vec<f64> = samples.iter().map(|r| r.4).collect();
    let outers: Vec<f64> = samples.iter().map(|r| r.5).collect();
    let loc_frac = areas.iter().filter(|&&a| a < 0.01).count() as f64 / areas.len() as f64;
    let broad_frac = areas.iter().filter(|&&a| a >= 0.08).count() as f64 / areas.len() as f64;
    let quiet_runs = extract_quiet_runs(&samples);
    let (inspect_windows, strongest) = extract_inspect_and_strongest(&samples, window_sec)?;
    Ok(TempoReport {
        body_sec,
        tail_ignored_sec: eff_tail,
        sample_count: samples.len(),
        median_area: median_sorted(&areas),
        median_center: median_sorted(&centers),
        median_outer: median_sorted(&outers),
        localized_fraction: loc_frac,
        broad_fraction: broad_frac,
        quiet_runs,
        inspect_windows,
        strongest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_motion_series_and_ken_burns() {
        let mads = [2.5, 2.2, 0.0, 0.0, 0.0, 2.1, 2.4];
        // @safety-proof: unit test fail-fast on golden valid input
        let st = analyze_frame_motion_series(&mads, 24.0, 0.25).expect("valid");
        assert!(st.frozen_ratio > 0.40);
        assert_eq!(st.frozen_segments.len(), 1);
        let dx = [2.0_f64; 16];
        let dy = [1.0_f64; 16];
        // @safety-proof: unit test fail-fast on golden valid input
        let nr = compute_non_rigid_motion_score(&dx, &dy).expect("rigid");
        assert!(nr.is_ken_burns_suspect);
        let mut dx2 = [0.0_f64; 16];
        dx2[5] = 4.0;
        dx2[10] = -4.0;
        // @safety-proof: unit test fail-fast on golden valid input
        let nr2 = compute_non_rigid_motion_score(&dx2, &dy).expect("non-rigid");
        assert!(!nr2.is_ken_burns_suspect);
    }

    /// @outputs: 1
    #[test]
    fn test_waiver_rbac_and_prompt_lint() {
        assert!(validate_hold_waiver_policy("lead_director", "storyboard_lock", "DEADPAN_BEAT", 1.2, 1.22, 0.08).is_ok());
        assert!(validate_hold_waiver_policy("worker", "storyboard_lock", "DEADPAN_BEAT", 1.2, 1.0, 0.05).is_err());
        assert!(validate_hold_waiver_policy("human_director", "post_render", "DEADPAN_BEAT", 1.2, 1.0, 0.05).is_err());
        assert!(validate_hold_waiver_policy("lead_director", "storyboard_lock", "DEADPAN_BEAT", 1.0, 1.5, 0.05).is_err());
        assert!(validate_hold_waiver_policy("lead_director", "storyboard_lock", "DEADPAN_BEAT", 1.0, 1.0, 0.20).is_err());
        assert!(evaluate_shot_cadence("action", 2.5).is_ok());
        assert!(evaluate_shot_cadence("action", 9.0).is_err());
        assert!(evaluate_loudness_spec(-14.1, -1.5).is_ok());
        assert!(evaluate_loudness_spec(-9.0, -0.2).is_err());
        // @safety-proof: unit test fail-fast on golden valid input
        let bad = lint_kinetic_prompt("masterpiece wallpaper portrait of bird", "action").expect("lint");
        assert!(bad.len() >= 3);
        // @safety-proof: unit test fail-fast on golden valid input
        let good = lint_kinetic_prompt("whip-pan close-up, vulture dives, parrot glances up, feathers burst, dust motes float", "action").expect("lint");
        assert!(good.is_empty());
        // @safety-proof: unit test fail-fast on golden valid input
        let lit = genre_ruler_spec("literary_drama").expect("literary");
        assert!(!lit.allowed_intents.contains(&"IMPACT_HITSTOP"));
        assert!((lit.max_shot_sec - 7.0).abs() < 1e-6);
        // @safety-proof: unit test fail-fast on golden valid input
        let lfr = compute_long_freeze_ratio(&[(0.0, 0.042), (0.1, 0.142), (1.0, 2.0)], 4.0, 0.25).expect("lfr");
        assert!((lfr - 0.25).abs() < 1e-6);
    }

    /// @outputs: 0
    fn fill_odd_rect(buf: &mut [u8], n_frames: usize, x0: usize, x1: usize, y0: usize, y1: usize, val: u8) {
        let mut f = 1_usize;
        while f < n_frames {
            let base = f * TEMPO_GRAY_BYTES;
            for y in y0..y1 {
                let row = base + y * TEMPO_GRAY_W;
                buf[row + x0..row + x1].fill(val);
            }
            f += 2;
        }
    }

    /// @outputs: 1
    #[test]
    fn test_tempo_active_and_center_lull() {
        let n_frames = 45_usize;
        let mut active = vec![0_u8; n_frames * TEMPO_GRAY_BYTES];
        fill_odd_rect(&mut active, n_frames, 45, 115, 25, 65, 200);
        // @safety-proof: unit test fail-fast on golden valid input
        let r_active = analyze_tempo_frames(&active, n_frames, 15.0, 0.0, 1.0).expect("active");
        assert!(r_active.quiet_runs.is_empty());
        assert!(r_active.median_center > 0.05);

        let mut lull = vec![0_u8; n_frames * TEMPO_GRAY_BYTES];
        fill_odd_rect(&mut lull, n_frames, 0, 10, 0, 10, 200);
        // @safety-proof: unit test fail-fast on golden valid input
        let r_lull = analyze_tempo_frames(&lull, n_frames, 15.0, 0.0, 1.0).expect("lull");
        assert!(!r_lull.quiet_runs.is_empty());
        assert!(r_lull.median_center < 0.01);
        assert!(r_lull.median_outer > 0.0);

        assert!(analyze_tempo_frames(&lull, n_frames, 0.0, 0.0, 1.0).is_err());
        assert!(analyze_tempo_frames(&lull, n_frames, 15.0, 0.0, 9.0).is_err());
        assert!(analyze_tempo_frames(&[0_u8; 10], 3, 15.0, 0.0, 1.0).is_err());
    }
}
