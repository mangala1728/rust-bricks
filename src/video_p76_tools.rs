// ## Map
// Role: core/video_p76_tools — Zero-dependency pure algorithm bricks extracted from line-mv, vertical-slicer, and cad-diff.
// Inputs: Complex/PCM audio buffers, SRT subtitle text, silence intervals, RMS curves, ASCII DXF text, and RGB24 frame buffers.
// Outputs: FFT spectra, BeatGrid, SrtCue slices, HighlightWindow picks, DxfEntity records with canonical JSON signatures, and redline RGB diffs.
// Invariants: Zero external deps, zero unsafe, zero unwrap/expect/panic, zero static mut, zero recursion, nesting <= 2, fn lines <= 60, Rule R09 @outputs/@domain.

use std::f64::consts::PI;

const MAX_FFT_LEN: usize = 65_536;
const MAX_AUDIO_SAMPLES: usize = 28_800_000;
const MAX_SRT_BYTES: usize = 4_194_304;
const MAX_HIGHLIGHT_ITEMS: usize = 50_000;
const MAX_DXF_LINES: usize = 500_000;
const MAX_REDLINE_DIM: usize = 8_192;

/// Parsed beat grid summary produced by `analyze_beat_samples`.
#[derive(Debug, Clone, PartialEq)]
pub struct BeatGrid {
    pub bpm: f64,
    pub beat_period_sec: f64,
    pub beats_sec: Vec<f64>,
    pub strong_beats_sec: Vec<f64>,
    pub energy_curve: Vec<(f64, f64)>,
}

/// Parsed SRT subtitle cue.
#[derive(Debug, Clone, PartialEq)]
pub struct SrtCue {
    pub start_sec: f64,
    pub end_sec: f64,
    pub text: String,
}

/// Selected non-overlapping highlight window.
#[derive(Debug, Clone, PartialEq)]
pub struct HighlightWindow {
    pub start_sec: f64,
    pub end_sec: f64,
    pub dur_sec: f64,
    pub silence_trimmed_sec: f64,
    pub speech_active_ratio: f64,
    pub avg_rms: f64,
    pub score: f64,
    pub excerpt: String,
    pub title: String,
}

/// Normalized ASCII DXF entity record with deterministic JSON signature.
#[derive(Debug, Clone, PartialEq)]
pub struct DxfEntity {
    pub etype: String,
    pub handle: String,
    pub layer: String,
    pub block: String,
    pub text: String,
    pub coords: Vec<(i32, f64)>,
    pub verts: Vec<Vec<(i32, f64)>>,
    pub sig: String,
}

/// @outputs: 1
/// @domain: v [-1000000000.0..1000000000.0]
/// @domain: scale [1.0..1000000.0]
fn round_n(v: f64, scale: f64) -> f64 {
    (v * scale).round() / scale
}

/// @outputs: 1
fn fft_bit_reverse(buf: &mut [(f64, f64)]) {
    let n = buf.len();
    let mut j = 0_usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            buf.swap(i, j);
        }
    }
}

/// @outputs: 1
/// @domain: size [2..65536]
fn fft_stage(buf: &mut [(f64, f64)], size: usize) {
    let half = size / 2;
    let angle = -2.0 * PI / size as f64;
    let (wr_step, wi_step) = (angle.cos(), angle.sin());
    let mut start = 0_usize;
    while start < buf.len() {
        let (mut wr, mut wi) = (1.0_f64, 0.0_f64);
        for k in 0..half {
            let (ur, ui) = buf[start + k];
            let (tr, ti) = buf[start + k + half];
            let vr = tr * wr - ti * wi;
            let vi = tr * wi + ti * wr;
            buf[start + k] = (ur + vr, ui + vi);
            buf[start + k + half] = (ur - vr, ui - vi);
            let nwr = wr * wr_step - wi * wi_step;
            wi = wr * wi_step + wi * wr_step;
            wr = nwr;
        }
        start += size;
    }
}

/// In-place iterative Cooley-Tukey radix-2 FFT over complex `f64` slices.
/// @outputs: 1
/// @domain: buf_len [2..65536]
pub fn fft_radix2(buf: &mut [(f64, f64)]) -> Result<(), String> {
    let n = buf.len();
    if !(2..=MAX_FFT_LEN).contains(&n) || !n.is_power_of_two() {
        return Err(format!("FFT length must be power of two in [2..{MAX_FFT_LEN}]: {n}"));
    }
    if buf.iter().any(|&(re, im)| !re.is_finite() || !im.is_finite()) {
        return Err("FFT input contains non-finite value".to_string());
    }
    fft_bit_reverse(buf);
    let mut size = 2_usize;
    while size <= n {
        fft_stage(buf, size);
        size <<= 1;
    }
    Ok(())
}

/// @outputs: 1
fn frame_positive_flux(frame: &[(f64, f64)], prev_mag: &mut [f64], record: bool) -> f64 {
    let mut cur_flux = 0.0_f64;
    for (b, slot) in prev_mag.iter_mut().enumerate() {
        let mag = (frame[b].0 * frame[b].0 + frame[b].1 * frame[b].1).sqrt();
        let delta = mag - *slot;
        if record && delta > 0.0 {
            cur_flux += delta;
        }
        *slot = mag;
    }
    cur_flux
}

/// @outputs: 1
/// @domain: n_fft [2..65536]
/// @domain: hop [1..65536]
fn compute_spectral_flux(samples: &[f32], n_fft: usize, hop: usize) -> Result<Vec<f64>, String> {
    if samples.len() < n_fft || n_fft < 2 || hop == 0 {
        return Err("Audio shorter than STFT window".to_string());
    }
    let denom = (n_fft - 1) as f64;
    let window: Vec<f64> = (0..n_fft).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / denom).cos()).collect();
    let n_bins = n_fft / 2 + 1;
    let n_frames = 1 + (samples.len() - n_fft) / hop;
    let mut prev_mag = vec![0.0_f64; n_bins];
    let mut flux = Vec::with_capacity(n_frames.saturating_sub(1));
    let mut frame = vec![(0.0_f64, 0.0_f64); n_fft];
    for i in 0..n_frames {
        let off = i * hop;
        for k in 0..n_fft {
            frame[k] = (f64::from(samples[off + k]) * window[k], 0.0);
        }
        fft_radix2(&mut frame)?;
        let cur_flux = frame_positive_flux(&frame, &mut prev_mag, i > 0);
        if i > 0 {
            flux.push(cur_flux);
        }
    }
    Ok(flux)
}

/// @outputs: 1
/// @domain: dt [0.0001..10.0]
fn normalize_odf(flux: &[f64], dt: f64) -> Result<Vec<f64>, String> {
    if !dt.is_finite() || dt <= 0.0 {
        return Err(format!("Invalid frame step dt: {dt}"));
    }
    let win_k = ((0.32 / dt).round() as usize).max(3);
    let half_k = win_k / 2;
    let n = flux.len();
    let mut odf = Vec::with_capacity(n);
    let mut max_v = 0.0_f64;
    for i in 0..n {
        let lo = i.saturating_sub(half_k);
        let hi = (i + half_k + 1).min(n);
        let lm: f64 = flux[lo..hi].iter().sum::<f64>() / (hi - lo).max(1) as f64;
        let v = (flux[i] - lm).max(0.0);
        max_v = max_v.max(v);
        odf.push(v);
    }
    if max_v <= 1e-6 || !max_v.is_finite() {
        return Err("HOOK1_SILENT_AUDIO: audio track has zero spectral onset energy".to_string());
    }
    for v in &mut odf {
        *v /= max_v;
    }
    Ok(odf)
}

/// @outputs: 1
/// @domain: dt [0.0001..10.0]
fn find_best_lag(odf: &[f64], dt: f64) -> Result<usize, String> {
    if !dt.is_finite() || dt <= 0.0 {
        return Err(format!("Invalid autocorrelation dt: {dt}"));
    }
    let min_lag = ((60.0 / 170.0) / dt).round().max(1.0) as usize;
    let max_lag = (((60.0 / 70.0) / dt).round() as usize).min(odf.len().saturating_sub(1));
    if max_lag <= min_lag {
        return Err("Audio too short for BPM autocorrelation".to_string());
    }
    let mut best_lag = min_lag;
    let mut best_ac = -1.0_f64;
    for lag in min_lag..=max_lag {
        let val: f64 = (0..(odf.len() - lag)).map(|i| odf[i] * odf[i + lag]).sum();
        if val > best_ac {
            best_ac = val;
            best_lag = lag;
        }
    }
    Ok(best_lag)
}

/// @outputs: 1
fn insert_odf_peak(peaks: &mut Vec<(usize, f64)>, i: usize, val: f64, min_sep: usize) {
    let close = peaks.last().is_some_and(|(pi, _)| i.saturating_sub(*pi) < min_sep);
    if !close {
        peaks.push((i, val));
        return;
    }
    let better = peaks.last().is_some_and(|(_, pv)| val > *pv);
    if better {
        let last_idx = peaks.len() - 1;
        peaks[last_idx] = (i, val);
    }
}

/// @outputs: 1
/// @domain: min_sep [1..65536]
fn pick_odf_peaks(odf: &[f64], min_sep: usize) -> Vec<(usize, f64)> {
    let mut sorted = odf.to_vec();
    sorted.sort_by(f64::total_cmp);
    let p70 = sorted.get((sorted.len().saturating_sub(1) * 70) / 100).copied().unwrap_or(0.0);
    let thresh = p70.max(0.12);
    let mut peaks: Vec<(usize, f64)> = Vec::new();
    for i in 1..odf.len().saturating_sub(1) {
        if odf[i] >= thresh && odf[i] >= odf[i - 1] && odf[i] >= odf[i + 1] {
            insert_odf_peak(&mut peaks, i, odf[i], min_sep);
        }
    }
    peaks
}

/// @outputs: 1
/// @domain: dt [0.0001..10.0]
/// @domain: duration_sec [0.5..600.0]
/// @domain: beat_period [0.1..5.0]
fn find_best_phase(odf: &[f64], dt: f64, duration_sec: f64, beat_period: f64) -> f64 {
    let mut best_phase = 0.0_f64;
    let mut best_score = -1.0_f64;
    for p_idx in 0..24 {
        let ph = (p_idx as f64 / 24.0) * beat_period;
        let mut score = 0.0_f64;
        let mut t = ph;
        while t < duration_sec {
            let fi = ((t / dt).round() as usize).min(odf.len().saturating_sub(1));
            let lo = fi.saturating_sub(2);
            let hi = (fi + 3).min(odf.len());
            score += odf[lo..hi].iter().copied().fold(0.0_f64, f64::max);
            t += beat_period;
        }
        if score > best_score {
            best_score = score;
            best_phase = ph;
        }
    }
    best_phase
}

/// @outputs: 1
/// @domain: sr [8000..48000]
fn compute_rms_energy_curve(samples: &[f32], sr: u32) -> Vec<(f64, f64)> {
    let rms_hop = ((sr / 10) as usize).max(1);
    let n_rms = (samples.len() / rms_hop).max(1);
    let mut energy_curve = Vec::with_capacity(n_rms);
    for i in 0..n_rms {
        let off = i * rms_hop;
        let end = (off + rms_hop).min(samples.len());
        let sum_sq: f64 = samples[off..end].iter().map(|&s| f64::from(s) * f64::from(s)).sum();
        let rms = (sum_sq / (end - off).max(1) as f64).sqrt();
        energy_curve.push((round_n(i as f64 * 0.1, 100.0), round_n(rms, 100_000.0)));
    }
    energy_curve
}

/// @outputs: 1
/// @domain: best_phase [0.0..5.0]
/// @domain: duration_sec [0.5..600.0]
/// @domain: beat_period [0.1..5.0]
fn build_beat_lists(peak_times: &[f64], best_phase: f64, duration_sec: f64, beat_period: f64) -> (Vec<f64>, Vec<f64>) {
    let mut beats_sec = Vec::new();
    let mut t = best_phase;
    while t < duration_sec - 0.02 {
        let nearest = peak_times.iter().copied().min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs()));
        let snapped = nearest.filter(|pt| (pt - t).abs() <= 0.06).unwrap_or(t);
        beats_sec.push(round_n(snapped, 10_000.0));
        t += beat_period;
    }
    let mut merged = beats_sec.clone();
    merged.extend(peak_times.iter().copied());
    merged.sort_by(f64::total_cmp);
    let mut strong_beats_sec: Vec<f64> = Vec::new();
    for bt in merged {
        let keep = bt >= 0.0 && bt <= duration_sec && strong_beats_sec.last().is_none_or(|p| bt - *p >= 0.16);
        if keep {
            strong_beats_sec.push(round_n(bt, 10_000.0));
        }
    }
    (beats_sec, strong_beats_sec)
}

/// Computes BPM, beat grid, strong onsets, and 10Hz RMS energy curve from mono PCM samples.
/// @outputs: 1
/// @domain: sr [8000..48000]
/// @domain: duration_sec [1.0..600.0]
pub fn analyze_beat_samples(samples: &[f32], sr: u32, duration_sec: f64) -> Result<BeatGrid, String> {
    if !(8000..=48_000).contains(&sr) || !duration_sec.is_finite() || !(1.0..=600.0).contains(&duration_sec) {
        return Err(format!("Beat analysis parameter out of domain: sr={sr} dur={duration_sec}"));
    }
    if samples.len() < sr as usize || samples.len() > MAX_AUDIO_SAMPLES {
        return Err(format!("Decoded audio length out of domain: {} samples", samples.len()));
    }
    if samples.iter().any(|s| !s.is_finite()) {
        return Err("Decoded audio contains non-finite sample".to_string());
    }
    let actual_dur = samples.len() as f64 / sr as f64;
    if duration_sec > actual_dur + 0.5 {
        return Err(format!("duration_sec {duration_sec:.2} exceeds decoded audio length {actual_dur:.2}"));
    }
    let eff_dur = duration_sec.min(actual_dur);
    let (n_fft, hop) = (1024_usize, 256_usize);
    let dt = hop as f64 / sr as f64;
    let flux = compute_spectral_flux(samples, n_fft, hop)?;
    let odf = normalize_odf(&flux, dt)?;
    let beat_period = find_best_lag(&odf, dt)? as f64 * dt;
    let bpm = 60.0 / beat_period;
    let min_sep = ((0.45 * beat_period) / dt).round().max(1.0) as usize;
    let peak_times: Vec<f64> = pick_odf_peaks(&odf, min_sep).into_iter().map(|(i, _)| round_n((i + 1) as f64 * dt, 10_000.0)).collect();
    let best_phase = find_best_phase(&odf, dt, eff_dur, beat_period);
    let (beats_sec, strong_beats_sec) = build_beat_lists(&peak_times, best_phase, eff_dur, beat_period);
    let energy_curve = compute_rms_energy_curve(samples, sr);
    Ok(BeatGrid { bpm: round_n(bpm, 100.0), beat_period_sec: round_n(beat_period, 10_000.0), beats_sec, strong_beats_sec, energy_curve })
}

/// @outputs: 1
/// @domain: min_digits [1..20]
/// @domain: max_digits [1..20]
fn parse_ascii_u64(s: &str, min_digits: usize, max_digits: usize, label: &str) -> Result<u64, String> {
    let ok = (min_digits..=max_digits).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    if !ok {
        return Err(format!("Malformed SRT {label}: {s}"));
    }
    s.parse::<u64>().map_err(|_| format!("Malformed SRT {label}: {s}"))
}

/// @outputs: 1
fn parse_hms_ms(s: &str) -> Result<f64, String> {
    let trimmed = s.trim();
    let (hms, ms_str) = match trimmed.split_once(',') {
        Some(pair) => pair,
        None => trimmed.split_once('.').ok_or_else(|| format!("Malformed SRT timestamp: {s}"))?,
    };
    let parts: Vec<&str> = hms.split(':').collect();
    if parts.len() != 3 {
        return Err(format!("Malformed SRT timestamp: {s}"));
    }
    let hh = parse_ascii_u64(parts[0], 1, 5, "hour")?;
    let mm = parse_ascii_u64(parts[1], 2, 2, "min")?;
    let ss = parse_ascii_u64(parts[2], 2, 2, "sec")?;
    let ms = parse_ascii_u64(ms_str, 3, 3, "ms")?;
    if mm >= 60 || ss >= 60 {
        return Err(format!("Out-of-range SRT timestamp: {s}"));
    }
    let total = hh as f64 * 3600.0 + mm as f64 * 60.0 + ss as f64 + ms as f64 / 1000.0;
    if !total.is_finite() || total < 0.0 {
        return Err(format!("Invalid SRT timestamp value: {s}"));
    }
    Ok(total)
}

/// @outputs: 1
fn split_srt_blocks(cleaned: &str) -> Vec<Vec<&str>> {
    let mut blocks: Vec<Vec<&str>> = Vec::new();
    let mut cur: Vec<&str> = Vec::new();
    for line in cleaned.lines() {
        let t = line.trim();
        if t.is_empty() && !cur.is_empty() {
            blocks.push(std::mem::take(&mut cur));
        }
        if t.is_empty() {
            continue;
        }
        cur.push(t);
    }
    if !cur.is_empty() {
        blocks.push(cur);
    }
    blocks
}

/// Parses UTF-8 SRT subtitle text (with optional BOM / CRLF) into time-sorted cues.
/// @outputs: 1
/// @domain: raw_bytes [0..4194304]
pub fn parse_srt_text(raw: &str) -> Result<Vec<SrtCue>, String> {
    if raw.len() > MAX_SRT_BYTES {
        return Err(format!("SRT text exceeds byte cap ({MAX_SRT_BYTES}): {}", raw.len()));
    }
    let cleaned = raw.strip_prefix('\u{feff}').unwrap_or(raw).replace("\r\n", "\n");
    let mut cues = Vec::new();
    for lines in split_srt_blocks(&cleaned) {
        let ts_idx = usize::from(lines.len() >= 2 && lines[0].chars().all(|c| c.is_ascii_digit()));
        let ts_line = lines.get(ts_idx).ok_or_else(|| format!("Malformed SRT block: {}", lines[0]))?;
        let Some((lhs, rhs)) = ts_line.split_once("-->") else {
            return Err(format!("Malformed SRT timestamp line: {ts_line}"));
        };
        let start = parse_hms_ms(lhs)?;
        let end = parse_hms_ms(rhs.split_whitespace().next().unwrap_or(rhs))?;
        if end <= start {
            return Err(format!("Invalid SRT time range: [{start}..{end}]"));
        }
        let text = lines[(ts_idx + 1)..].join(" ").trim().to_string();
        if !text.is_empty() {
            cues.push(SrtCue { start_sec: start, end_sec: end, text });
        }
    }
    cues.sort_by(|a, b| a.start_sec.total_cmp(&b.start_sec));
    Ok(cues)
}

/// @outputs: 1
/// @domain: total_dur [0.1..86400.0]
/// @domain: top_k [1..10]
/// @domain: min_sec [2.0..90.0]
/// @domain: max_sec [2.0..90.0]
fn validate_highlight_inputs(total_dur: f64, cues: &[SrtCue], silences: &[(f64, f64)], rms: &[f64], top_k: usize, min_sec: f64, max_sec: f64) -> Result<(), String> {
    if !total_dur.is_finite() || !(0.1..=86_400.0).contains(&total_dur) {
        return Err(format!("total_dur out of domain [0.1..86400.0]: {total_dur}"));
    }
    if !(1..=10).contains(&top_k) || !min_sec.is_finite() || !max_sec.is_finite() || !(2.0..=90.0).contains(&min_sec) || min_sec > max_sec || max_sec > 90.0 {
        return Err(format!("Invalid selection bounds: top_k={top_k} [{min_sec}..{max_sec}]"));
    }
    if cues.len() > MAX_HIGHLIGHT_ITEMS || silences.len() > MAX_HIGHLIGHT_ITEMS {
        return Err("Highlight input slices exceed cap".to_string());
    }
    if cues.iter().any(|c| !c.start_sec.is_finite() || !c.end_sec.is_finite() || c.start_sec < 0.0 || c.end_sec <= c.start_sec || c.end_sec > total_dur) {
        return Err("Cue contains invalid, non-finite, or out-of-bounds time range".to_string());
    }
    if silences.iter().any(|&(s, e)| !s.is_finite() || !e.is_finite() || s < 0.0 || e < s) {
        return Err("Silence interval contains invalid or non-finite bounds".to_string());
    }
    if rms.iter().any(|r| !r.is_finite() || *r < 0.0) {
        return Err("RMS profile contains negative or non-finite value".to_string());
    }
    Ok(())
}

/// @outputs: 1
/// @domain: start [0.0..86400.0]
/// @domain: end [0.0..86400.0]
/// @domain: min_sec [2.0..90.0]
fn trim_edge_silence(start: f64, end: f64, silences: &[(f64, f64)], min_sec: f64) -> (f64, f64, f64) {
    let (orig, mut ns, mut ne) = (end - start, start, end);
    for &(s0, s1) in silences {
        if s0 <= ns + 0.15 && s1 > ns && (ne - s1) >= min_sec {
            ns = s1;
        }
        if s1 >= ne - 0.15 && s0 < ne && (s0 - ns) >= min_sec {
            ne = s0;
        }
    }
    (round_n(ns, 1000.0), round_n(ne, 1000.0), round_n((orig - (ne - ns)).max(0.0), 1000.0))
}

/// @outputs: 1
/// @domain: total_dur [0.1..86400.0]
/// @domain: min_sec [2.0..90.0]
/// @domain: max_sec [2.0..90.0]
fn build_candidate_windows(total_dur: f64, cues: &[SrtCue], min_sec: f64, max_sec: f64) -> Vec<(f64, f64, String)> {
    let mut cands = Vec::new();
    if cues.is_empty() {
        let win = max_sec.min(min_sec.max(10.0));
        let mut t = 0.0_f64;
        while t + min_sec <= total_dur {
            cands.push((t, (t + win).min(total_dur), String::new()));
            t += win;
        }
        return cands;
    }
    let mut sorted = cues.to_vec();
    sorted.sort_by(|a, b| a.start_sec.total_cmp(&b.start_sec));
    let mut i = 0_usize;
    while i < sorted.len() {
        let mut start = (sorted[i].start_sec - 0.15).max(0.0);
        let mut end = (sorted[i].end_sec + 0.15).min(total_dur).min(start + max_sec);
        let mut j = i;
        let mut texts = vec![sorted[i].text.as_str()];
        while j + 1 < sorted.len() && ((sorted[j + 1].end_sec + 0.15).min(total_dur) - start) <= max_sec {
            j += 1;
            end = end.max((sorted[j].end_sec + 0.15).min(total_dur));
            texts.push(sorted[j].text.as_str());
        }
        if end - start < min_sec {
            end = (start + min_sec).min(total_dur);
        }
        if end - start < min_sec {
            start = (end - min_sec).max(0.0);
        }
        if end - start >= min_sec {
            cands.push((start, end, texts.join(" ")));
        }
        i = (i + 1).max(j + 1);
    }
    cands
}

/// @outputs: 1
/// @domain: win_s [0.0..86400.0]
/// @domain: win_e [0.0..86400.0]
fn merged_silence_overlap(win_s: f64, win_e: f64, silences: &[(f64, f64)]) -> f64 {
    let mut clipped: Vec<(f64, f64)> = silences
        .iter()
        .filter_map(|&(a, b)| {
            let s = win_s.max(a);
            let e = win_e.min(b);
            if e > s { Some((s, e)) } else { None }
        })
        .collect();
    clipped.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut total = 0.0_f64;
    let mut cur: Option<(f64, f64)> = None;
    for (s, e) in clipped {
        match cur {
            Some((cs, ce)) if s <= ce => cur = Some((cs, ce.max(e))),
            Some((cs, ce)) => {
                total += ce - cs;
                cur = Some((s, e));
            }
            None => cur = Some((s, e)),
        }
    }
    if let Some((cs, ce)) = cur {
        total += ce - cs;
    }
    total
}

/// @outputs: 1
/// @domain: cs [0.0..86400.0]
/// @domain: ce [0.0..86400.0]
/// @domain: min_sec [2.0..90.0]
fn score_candidate_window(cs: f64, ce: f64, excerpt: String, silences: &[(f64, f64)], rms: &[f64], min_sec: f64) -> HighlightWindow {
    let (s, e, trimmed) = trim_edge_silence(cs, ce, silences, min_sec);
    let dur = (e - s).max(0.1);
    let sil_ov = merged_silence_overlap(s, e, silences);
    let active = (1.0 - sil_ov / dur).max(0.0);
    let b0 = (s / 0.5).max(0.0) as usize;
    let b1 = ((e / 0.5).ceil() as usize).max(b0 + 1).min(rms.len().max(1));
    let avg_rms = if b0 < rms.len() { rms[b0..b1].iter().sum::<f64>() / (b1 - b0).max(1) as f64 } else { 0.0 };
    let density = excerpt.chars().filter(|c| !c.is_whitespace()).count() as f64 / dur;
    let score = active * 2.0 + (density * 0.18).min(1.5) + (avg_rms * 8.0).min(1.5);
    let short_t: String = excerpt.chars().take(14).collect();
    let title = if excerpt.is_empty() { format!("精華片段 {s:.1}s") } else if excerpt.chars().count() > 14 { format!("{short_t}…") } else { short_t };
    HighlightWindow { start_sec: s, end_sec: e, dur_sec: round_n(dur, 1000.0), silence_trimmed_sec: trimmed, speech_active_ratio: round_n(active, 1000.0), avg_rms: round_n(avg_rms, 100_000.0), score: round_n(score, 1000.0), excerpt, title }
}

/// @outputs: 1
/// @domain: top_k [1..10]
fn pick_disjoint_windows(mut scored: Vec<HighlightWindow>, top_k: usize) -> Vec<HighlightWindow> {
    scored.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut picked: Vec<HighlightWindow> = Vec::new();
    for cand in scored {
        let disjoint = picked.iter().all(|p| cand.end_sec <= p.start_sec || cand.start_sec >= p.end_sec);
        if disjoint {
            picked.push(cand);
        }
        if picked.len() >= top_k {
            break;
        }
    }
    picked.sort_by(|a, b| a.start_sec.total_cmp(&b.start_sec));
    picked
}

/// Selects up to `top_k` disjoint highlight windows scored by speech activity, text density, and RMS energy.
/// @outputs: 1
/// @domain: total_dur [0.1..86400.0]
/// @domain: top_k [1..10]
/// @domain: min_sec [2.0..90.0]
/// @domain: max_sec [2.0..90.0]
pub fn select_highlight_windows(total_dur: f64, cues: &[SrtCue], silences: &[(f64, f64)], rms: &[f64], top_k: usize, min_sec: f64, max_sec: f64) -> Result<Vec<HighlightWindow>, String> {
    validate_highlight_inputs(total_dur, cues, silences, rms, top_k, min_sec, max_sec)?;
    let cands = build_candidate_windows(total_dur, cues, min_sec, max_sec);
    if cands.is_empty() {
        return Err(format!("No valid highlight windows in [{min_sec}..{max_sec}]s for duration {total_dur:.2}s"));
    }
    let scored: Vec<HighlightWindow> = cands.into_iter().map(|(cs, ce, ex)| score_candidate_window(cs, ce, ex, silences, rms, min_sec)).collect();
    Ok(pick_disjoint_windows(scored, top_k))
}

/// @outputs: 1
/// @domain: tol [0.000001..10.0]
fn round_tol(raw: &str, tol: f64) -> Option<f64> {
    let f: f64 = raw.parse().ok()?;
    if !f.is_finite() {
        return None;
    }
    let scaled = f / tol;
    if !scaled.is_finite() {
        return None;
    }
    let r = scaled.round() * tol;
    let out = (r * 1_000_000.0).round() / 1_000_000.0;
    if !out.is_finite() {
        return None;
    }
    Some(if out == 0.0 { 0.0 } else { out })
}

/// @outputs: 1
fn push_escaped_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// @outputs: 1
fn push_pairs_sig(out: &mut String, pairs: &[(i32, f64)]) {
    out.push('[');
    for (i, &(c, v)) in pairs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!("[{c},{v}]"));
    }
    out.push(']');
}

/// @outputs: 1
fn finalize_entity(mut e: DxfEntity) -> DxfEntity {
    e.text = e.text.trim().to_string();
    let mut sig = String::from("{\"t\":");
    push_escaped_str(&mut sig, &e.etype);
    sig.push_str(",\"l\":");
    push_escaped_str(&mut sig, &e.layer);
    sig.push_str(",\"b\":");
    push_escaped_str(&mut sig, &e.block);
    sig.push_str(",\"g\":");
    push_pairs_sig(&mut sig, &e.coords);
    sig.push_str(",\"v\":[");
    for (i, vt) in e.verts.iter().enumerate() {
        if i > 0 {
            sig.push(',');
        }
        push_pairs_sig(&mut sig, vt);
    }
    sig.push_str("],\"x\":");
    push_escaped_str(&mut sig, &e.text);
    sig.push('}');
    e.sig = sig;
    e
}

/// @outputs: 1
fn close_active_poly(active_poly: &mut Option<DxfEntity>, out: &mut Vec<DxfEntity>) {
    if let Some(poly) = active_poly.take() {
        out.push(finalize_entity(poly));
    }
}

/// @outputs: 1
fn flush_entity(cur: &mut Option<DxfEntity>, active_poly: &mut Option<DxfEntity>, out: &mut Vec<DxfEntity>) {
    let Some(ent) = cur.take() else { return; };
    if ent.etype == "VERTEX" {
        if let Some(poly) = active_poly.as_mut() {
            let vpts: Vec<(i32, f64)> = ent.coords.iter().copied().filter(|(c, _)| matches!(c, 10 | 20 | 30 | 42)).collect();
            poly.verts.push(vpts);
        }
        return;
    }
    if ent.etype == "SEQEND" {
        close_active_poly(active_poly, out);
        return;
    }
    close_active_poly(active_poly, out);
    if ent.etype == "POLYLINE" {
        *active_poly = Some(ent);
    } else {
        out.push(finalize_entity(ent));
    }
}

/// @outputs: 1
/// @domain: code [-1000..10000]
/// @domain: tol [0.000001..10.0]
fn apply_group_field(ent: &mut DxfEntity, code: i32, val: &str, tol: f64) {
    match code {
        5 => ent.handle = val.to_string(),
        8 => ent.layer = val.to_string(),
        2 => ent.block = val.to_string(),
        1 | 3 => ent.text.push_str(val),
        10 | 20 | 30 | 11 | 21 | 31 | 40 | 41 | 42 | 50 | 51 | 62 | 70 => {
            if let Some(rv) = round_tol(val, tol) {
                ent.coords.push((code, rv));
            }
        }
        _ => {}
    }
}

/// @outputs: 1
/// @domain: code [-1000..10000]
/// @domain: tol [0.000001..10.0]
fn process_dxf_pair(
    code: i32,
    val: &str,
    tol: f64,
    in_ent: &mut bool,
    expect_sec: &mut bool,
    cur: &mut Option<DxfEntity>,
    active_poly: &mut Option<DxfEntity>,
    out: &mut Vec<DxfEntity>,
) {
    if code == 0 && val.eq_ignore_ascii_case("SECTION") {
        flush_entity(cur, active_poly, out);
        close_active_poly(active_poly, out);
        *in_ent = false;
        *expect_sec = true;
        return;
    }
    if *expect_sec && code == 2 {
        *expect_sec = false;
        *in_ent = val.eq_ignore_ascii_case("ENTITIES");
        return;
    }
    *expect_sec = false;
    if !*in_ent {
        return;
    }
    if code == 0 && val.eq_ignore_ascii_case("ENDSEC") {
        flush_entity(cur, active_poly, out);
        close_active_poly(active_poly, out);
        *in_ent = false;
        return;
    }
    if code == 0 {
        flush_entity(cur, active_poly, out);
        *cur = Some(DxfEntity { etype: val.to_ascii_uppercase(), handle: String::new(), layer: "0".into(), block: String::new(), text: String::new(), coords: Vec::new(), verts: Vec::new(), sig: String::new() });
        return;
    }
    if let Some(ent) = cur.as_mut() {
        apply_group_field(ent, code, val, tol);
    }
}

/// Parses ASCII DXF `ENTITIES` section into normalized `DxfEntity` records rounded to `tol`.
/// @outputs: 1
/// @domain: tol [0.000001..10.0]
pub fn parse_dxf_entities_str(raw: &str, tol: f64) -> Result<Vec<DxfEntity>, String> {
    if !tol.is_finite() || !(1e-6..=10.0).contains(&tol) {
        return Err(format!("tol out of domain [1e-6..10.0]: {tol}"));
    }
    let lines: Vec<&str> = raw.lines().collect();
    if lines.len() > MAX_DXF_LINES {
        return Err(format!("DXF exceeds line cap ({MAX_DXF_LINES})"));
    }
    let mut out = Vec::new();
    let (mut in_ent, mut expect_sec) = (false, false);
    let mut cur: Option<DxfEntity> = None;
    let mut active_poly: Option<DxfEntity> = None;
    let mut i = 0_usize;
    while i + 1 < lines.len() {
        let code_res = lines[i].trim().parse::<i32>();
        let val = lines[i + 1].trim();
        i += 2;
        if let Ok(code) = code_res {
            process_dxf_pair(code, val, tol, &mut in_ent, &mut expect_sec, &mut cur, &mut active_poly, &mut out);
        }
    }
    flush_entity(&mut cur, &mut active_poly, &mut out);
    close_active_poly(&mut active_poly, &mut out);
    Ok(out)
}

/// @outputs: 1
/// @domain: w [1..8192]
/// @domain: h [1..8192]
fn sample_bg_median(buf: &[u8], w: usize, h: usize) -> [u8; 3] {
    let pts = [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)];
    let (mut rs, mut gs, mut bs) = ([0_u8; 4], [0_u8; 4], [0_u8; 4]);
    for (i, &(x, y)) in pts.iter().enumerate() {
        let o = (y * w + x) * 3;
        rs[i] = buf[o];
        gs[i] = buf[o + 1];
        bs[i] = buf[o + 2];
    }
    rs.sort_unstable();
    gs.sort_unstable();
    bs.sort_unstable();
    [rs[1], gs[1], bs[1]]
}

/// @outputs: 1
fn classify_redline_pixel(old_px: [u8; 3], new_px: [u8; 3], bg_o: [u8; 3], bg_n: [u8; 3]) -> ([u8; 3], bool) {
    let thresh = 18_u8;
    let ink_o = old_px[0].abs_diff(bg_o[0]).max(old_px[1].abs_diff(bg_o[1])).max(old_px[2].abs_diff(bg_o[2])) > thresh;
    let ink_n = new_px[0].abs_diff(bg_n[0]).max(new_px[1].abs_diff(bg_n[1])).max(new_px[2].abs_diff(bg_n[2])) > thresh;
    let delta = old_px[0].abs_diff(new_px[0]).max(old_px[1].abs_diff(new_px[1])).max(old_px[2].abs_diff(new_px[2]));
    match (ink_o, ink_n) {
        (true, true) if delta > thresh => ([0xd9, 0x77, 0x06], true),
        (true, true) => ([0x6e, 0x78, 0x86], false),
        (true, false) => ([0xdc, 0x26, 0x26], true),
        (false, true) => ([0x16, 0xa3, 0x4a], true),
        (false, false) => ([0xf8, 0xfa, 0xfc], false),
    }
}

/// Computes a coordinate-locked redline RGB24 diff image (red=removed, green=added, amber=modified) and changed pixel percentage.
/// @outputs: 1
/// @domain: w [1..8192]
/// @domain: h [1..8192]
pub fn compute_redline_rgb(old_rgb: &[u8], new_rgb: &[u8], w: usize, h: usize) -> (Vec<u8>, f64) {
    let Some(pixels) = w.checked_mul(h) else { return (Vec::new(), 0.0); };
    let Some(needed) = pixels.checked_mul(3) else { return (Vec::new(), 0.0); };
    if w == 0 || h == 0 || w > MAX_REDLINE_DIM || h > MAX_REDLINE_DIM || old_rgb.len() < needed || new_rgb.len() < needed {
        return (Vec::new(), 0.0);
    }
    let (bg_o, bg_n) = (sample_bg_median(old_rgb, w, h), sample_bg_median(new_rgb, w, h));
    let mut out = vec![0_u8; needed];
    let mut changed = 0_usize;
    for px in 0..pixels {
        let o = px * 3;
        let old_px = [old_rgb[o], old_rgb[o + 1], old_rgb[o + 2]];
        let new_px = [new_rgb[o], new_rgb[o + 1], new_rgb[o + 2]];
        let (col, is_chg) = classify_redline_pixel(old_px, new_px, bg_o, bg_n);
        if is_chg {
            changed += 1;
        }
        out[o..o + 3].copy_from_slice(&col);
    }
    let pct = ((changed as f64 / pixels.max(1) as f64) * 100.0 * 10_000.0).round() / 10_000.0;
    (out, pct)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_fft_radix2_impulse_and_guards() {
        let mut buf = vec![(1.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0)];
        assert!(fft_radix2(&mut buf).is_ok());
        for &(re, im) in &buf {
            assert!((re - 1.0).abs() < 1e-9 && im.abs() < 1e-9);
        }
        let mut bad_len = vec![(1.0, 0.0); 3];
        assert!(fft_radix2(&mut bad_len).is_err());
        let mut bad_nan = vec![(f64::NAN, 0.0), (0.0, 0.0)];
        assert!(fft_radix2(&mut bad_nan).is_err());
    }

    /// @outputs: 1
    #[test]
    fn test_analyze_beat_samples_pulse_and_guards() {
        let sr = 8000_u32;
        let dur = 4.0_f64;
        let mut pcm = vec![0.0_f32; (sr as usize) * 4];
        for beat in 0..8 {
            let start = beat * 4000;
            let end = (start + 240).min(pcm.len());
            for (k, slot) in pcm[start..end].iter_mut().enumerate() {
                *slot = (2.0 * PI * 440.0 * k as f64 / sr as f64).sin() as f32;
            }
        }
        let Ok(grid) = analyze_beat_samples(&pcm, sr, dur) else {
            assert!(false, "expected valid beat grid");
            return;
        };
        assert!((grid.bpm - 120.0).abs() < 6.0);
        assert!(!grid.beats_sec.is_empty());
        assert!(analyze_beat_samples(&vec![0.0_f32; 8000], sr, 1.0).is_err());
        assert!(analyze_beat_samples(&pcm, 4000, dur).is_err());
        assert!(analyze_beat_samples(&pcm, sr, 0.2).is_err());
    }

    /// @outputs: 1
    #[test]
    fn test_parse_srt_text_bom_crlf_and_guards() {
        let raw = "\u{feff}2\r\n00:00:05,000 --> 00:00:08,500\r\nSecond\r\n\r\n1\r\n00:00:01,000 --> 00:00:03,250\r\nFirst line\r\n";
        let Ok(cues) = parse_srt_text(raw) else {
            assert!(false, "expected valid SRT cues");
            return;
        };
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].text, "First line");
        assert!((cues[0].start_sec - 1.0).abs() < 1e-6);
        assert!(parse_srt_text("1\n00:00:05,000 --> 00:00:02,000\nInverted").is_err());
        assert!(parse_srt_text("1\n00:65:00,000 --> 00:66:00,000\nBadMin").is_err());
        assert!(parse_srt_text("1\n-01:00:00,000 --> 00:00:02,000\nNeg").is_err());
    }

    /// @outputs: 1
    #[test]
    fn test_select_highlight_windows_disjoint_and_trim() {
        let cues = vec![
            SrtCue { start_sec: 0.5, end_sec: 4.5, text: "Hello world opening".into() },
            SrtCue { start_sec: 6.0, end_sec: 11.0, text: "Core action beat here".into() },
            SrtCue { start_sec: 12.0, end_sec: 16.0, text: "Closing line".into() },
        ];
        let silences = vec![(0.0, 1.0)];
        let rms = vec![0.25_f64; 40];
        let Ok(wins) = select_highlight_windows(18.0, &cues, &silences, &rms, 2, 2.5, 6.0) else {
            assert!(false, "expected valid highlight windows");
            return;
        };
        assert_eq!(wins.len(), 2);
        assert!(wins[0].end_sec <= wins[1].start_sec);
        assert!(select_highlight_windows(18.0, &cues, &silences, &rms, 0, 2.5, 6.0).is_err());
        assert!(select_highlight_windows(18.0, &cues, &silences, &rms, 2, 8.0, 4.0).is_err());
    }

    /// @outputs: 1
    #[test]
    fn test_parse_dxf_entities_str_poly_insert_and_tol_guard() {
        let dxf = "0\nsection\n2\nentities\n0\nPOLYLINE\n5\nA1\n8\nWALL\n0\nVERTEX\n10\n0.0\n20\n0.0\n0\nVERTEX\n10\n10.004\n20\n5.0\n0\nSEQEND\n0\nINSERT\n5\nB2\n2\nDOOR\n1\nNote \"1\"\n0\nENDSEC\n0\nEOF\n";
        let Ok(ents) = parse_dxf_entities_str(dxf, 0.01) else {
            assert!(false, "expected valid DXF entities");
            return;
        };
        assert_eq!(ents.len(), 2);
        assert_eq!(ents[0].etype, "POLYLINE");
        assert_eq!(ents[0].verts.len(), 2);
        assert_eq!(ents[1].block, "DOOR");
        assert!(ents[1].sig.contains("\\\"1\\\""));
        assert!(parse_dxf_entities_str(dxf, 0.0).is_err());
        assert!(parse_dxf_entities_str(dxf, f64::NAN).is_err());
    }

    /// @outputs: 1
    #[test]
    fn test_compute_redline_rgb_colors_and_bounds() {
        let (w, h) = (4_usize, 4_usize);
        let white = [0xff_u8, 0xff, 0xff];
        let mut old_buf = white.repeat(w * h);
        let mut new_buf = white.repeat(w * h);
        // (1,1) removed, (2,1) added, (1,2) modified
        old_buf[(5) * 3..(5) * 3 + 3].copy_from_slice(&[0x00, 0x00, 0x00]);
        new_buf[(6) * 3..(6) * 3 + 3].copy_from_slice(&[0x00, 0x00, 0x00]);
        old_buf[(9) * 3..(9) * 3 + 3].copy_from_slice(&[0x10, 0x10, 0x10]);
        new_buf[(9) * 3..(9) * 3 + 3].copy_from_slice(&[0x40, 0x40, 0x40]);
        let (out, pct) = compute_redline_rgb(&old_buf, &new_buf, w, h);
        assert_eq!(&out[(5) * 3..(5) * 3 + 3], &[0xdc, 0x26, 0x26]);
        assert_eq!(&out[(6) * 3..(6) * 3 + 3], &[0x16, 0xa3, 0x4a]);
        assert_eq!(&out[(9) * 3..(9) * 3 + 3], &[0xd9, 0x77, 0x06]);
        assert!((pct - 18.75).abs() < 1e-4);
        assert_eq!(compute_redline_rgb(&old_buf, &new_buf, 0, 4).0, Vec::<u8>::new());
        assert_eq!(compute_redline_rgb(&old_buf[..6], &new_buf, w, h).0, Vec::<u8>::new());
    }

    /// @outputs: 1
    #[test]
    fn test_redteam_dxf_shells_s01_to_s03() {
        // S01: 1e305 / 1e-6 overflow and literal NaN/inf must omit coord, never map to 0.0 or "inf"
        let s1 = "0\nSECTION\n2\nENTITIES\n0\nLINE\n10\n1e305\n20\nNaN\n11\ninf\n21\n-inf\n0\nENDSEC\n";
        let Ok(e1) = parse_dxf_entities_str(s1, 1e-6) else {
            assert!(false, "expected ok on overflow/non-finite coord skip");
            return;
        };
        assert_eq!(e1.len(), 1);
        assert!(!e1[0].sig.contains("inf"));
        assert!(e1[0].coords.is_empty());

        // S02: -0.0 and +0.0 must produce identical canonical sig
        let sa = "0\nSECTION\n2\nENTITIES\n0\nPOINT\n10\n-1e-9\n0\nENDSEC\n";
        let sb = "0\nSECTION\n2\nENTITIES\n0\nPOINT\n10\n0.0\n0\nENDSEC\n";
        let (Ok(ea), Ok(eb)) = (parse_dxf_entities_str(sa, 1.0), parse_dxf_entities_str(sb, 1.0)) else {
            assert!(false, "expected ok on zero-norm points");
            return;
        };
        assert_eq!(ea[0].sig, eb[0].sig);
        assert!(!ea[0].sig.contains("-0"));

        // S03: open POLYLINE must be closed at 0/SECTION boundary
        let s3 = "0\nSECTION\n2\nENTITIES\n0\nPOLYLINE\n0\nVERTEX\n10\n1\n20\n2\n0\nSECTION\n2\nBLOCKS\n0\nLINE\n10\n9\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n0\nVERTEX\n10\n3\n20\n4\n0\nSEQEND\n0\nENDSEC\n";
        let Ok(e3) = parse_dxf_entities_str(s3, 0.01) else {
            assert!(false, "expected ok on unclosed section polyline");
            return;
        };
        assert_eq!(e3[0].etype, "POLYLINE");
        assert_eq!(e3[0].verts.len(), 1);
    }

    /// @outputs: 1
    #[test]
    fn test_redteam_srt_hl_beat_shells_s04_to_s08() {
        // S04: out-of-bounds cue end_sec > total_dur rejected
        let bad_cues = vec![
            SrtCue { start_sec: 100.0, end_sec: 102.0, text: "A".into() },
            SrtCue { start_sec: 103.0, end_sec: 105.0, text: "B".into() },
        ];
        assert!(select_highlight_windows(10.0, &bad_cues, &[], &[], 3, 2.0, 5.0).is_err());

        // S05: duplicate overlapping silences are unioned, not double-counted
        let c5 = vec![SrtCue { start_sec: 0.0, end_sec: 2.0, text: "hi".into() }];
        let sil5 = vec![(0.0, 1.0), (0.0, 1.0)];
        let Ok(w5) = select_highlight_windows(2.0, &c5, &sil5, &[], 1, 2.0, 5.0) else {
            assert!(false, "expected ok on overlapping silences");
            return;
        };
        assert!((w5[0].speech_active_ratio - 0.5).abs() < 1e-6);
        assert!(select_highlight_windows(2.0, &c5, &[], &[], 1, 2.0000005, 5.0).is_err());

        // S06: whitespace-only blank line separates SRT cues
        let s6 = "1\n00:00:01,000 --> 00:00:02,000\nHello\n \n2\n00:00:03,000 --> 00:00:04,000\nWorld";
        let Ok(c6) = parse_srt_text(s6) else {
            assert!(false, "expected 2 cues separated by space line");
            return;
        };
        assert_eq!(c6.len(), 2);
        assert_eq!(c6[0].text, "Hello");
        assert_eq!(c6[1].text, "World");

        // S07: strict HH:MM:SS,mmm rejects malformed negative/float/exp timestamps
        assert!(parse_srt_text("1\n-0:00.5:01,5e1 --> 00:01:00,000\nBad").is_err());

        // S08: duration_sec mismatch and <1.0s min duration rejected
        let pcm1s = vec![0.1_f32; 8000];
        assert!(analyze_beat_samples(&pcm1s, 8000, 600.0).is_err());
        assert!(analyze_beat_samples(&pcm1s[..4000], 8000, 0.5).is_err());

        // Arbiter P2: nested short cue must not shrink parent window end
        let nested = vec![
            SrtCue { start_sec: 0.0, end_sec: 20.0, text: "long".into() },
            SrtCue { start_sec: 1.0, end_sec: 2.0, text: "nested".into() },
        ];
        let Ok(wn) = select_highlight_windows(30.0, &nested, &[], &[], 1, 3.0, 10.0) else {
            assert!(false, "expected valid nested window");
            return;
        };
        assert!((wn[0].end_sec - 10.0).abs() < 1e-6);
    }
}
