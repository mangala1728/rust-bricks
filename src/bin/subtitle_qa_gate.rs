// ## Map
// Role: bin/subtitle_qa_gate — 影視字幕 CPS 閱讀速度、殘留英文字與 VAD 邊界同步驗收原生 CLI。
// Inputs: subcommand (cps / vad-qa / check-eng)、SRT 字幕路徑、boundaries.json 路徑與門檻選項。
// Outputs: 終端審查報告、JSON 輸出、貼合修正後 SRT、剛性退出碼 (0 = PASS, 1 = FAIL)。
// Invariants: 零外部依賴、零全域可變狀態、禁止 unsafe 代碼、遵守 09 號合約、函式 <= 100 行、巢狀 <= 2。

#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::io::Read;
use std::process;

use rust_bricks::subtitle_qa_audit::{
    audit_srt_cps, evaluate_raw_vad_consistency, evaluate_vad_boundaries,
    find_residual_english_lines, format_srt_timestamp_ms, parse_raw_vad_timestamps_json,
    parse_speech_boundaries_json, parse_srt_content, snap_subtitles_to_vad_boundaries,
    CpsAuditReport, SrtEntry, VadErrorKind,
};
use rust_bricks::subtitle_rsvp_splitter::{optimize_and_split_srt_entries, render_srt_entries};
use rust_bricks::subtitle_vtt_export::{convert_srt_to_webvtt, normalize_utf8_no_bom};

/// 列印使用說明
/// @outputs: 1
fn print_usage() {
    eprintln!(r#"
subtitle_qa_gate — 影視字幕多模態 QA 與處理統一入口 (Rust 原生版)

用法:
  subtitle_qa_gate cps <srt_file> [--red N] [--orange N] [--json] [--strict] [--warn-only]
  subtitle_qa_gate check-eng <srt_file> [--allow NAME,...] [--json]
  subtitle_qa_gate vad-qa <boundaries.json> <srt_file> [--tol-ms N] [--fix-out <out.srt>] [--json]
  subtitle_qa_gate vad-raw-qa <vad_speech_timestamps.json> <srt_file> [--tol-ms N] [--max-leak-ms N] [--json]
  subtitle_qa_gate rsvp-split <in.srt> <out.srt> [--target-cps N] [--max-cps N] [--min-dur-ms N] [--no-bom]
  subtitle_qa_gate export-yt <in.srt> <out_prefix> [--lang zh-TW] [--force]
  subtitle_qa_gate align-pipeline <in.srt> <out.srt> [--name NAME]
  subtitle_qa_gate hook-post-edit
"#);
}

struct CpsCliOpts<'a> {
    srt_path: &'a str,
    red_tenths: u32,
    orange_tenths: u32,
    as_json: bool,
    strict: bool,
}

/// 解析 cps 子指令參數
/// @outputs: 1
fn parse_cps_opts<'a>(args: &'a [String]) -> CpsCliOpts<'a> {
    let mut red_tenths: u32 = 120;
    let mut orange_tenths: u32 = 90;
    let mut as_json = false;
    let mut strict = true;
    let mut i = 3;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--red" && i + 1 < args.len() {
            red_tenths = args[i + 1].parse::<f64>().map(|v| (v * 10.0).round() as u32).unwrap_or(120);
            i += 2;
        } else if arg == "--orange" && i + 1 < args.len() {
            orange_tenths = args[i + 1].parse::<f64>().map(|v| (v * 10.0).round() as u32).unwrap_or(90);
            i += 2;
        } else if arg == "--json" {
            as_json = true;
            i += 1;
        } else if arg == "--strict" {
            strict = true;
            i += 1;
        } else if arg == "--warn-only" {
            strict = false;
            i += 1;
        } else {
            i += 1;
        }
    }
    CpsCliOpts { srt_path: &args[2], red_tenths, orange_tenths, as_json, strict }
}

/// 輸出 CPS 檢查報告
/// @outputs: 1
fn print_cps_report(opts: &CpsCliOpts<'_>, rep: &CpsAuditReport) {
    if opts.as_json {
        println!(
            r#"{{"file":{:?},"total":{},"red":{},"orange":{},"green":{},"inverted":{},"dummy":{},"overlaps":{},"token_tears":{}}}"#,
            opts.srt_path, rep.total, rep.red, rep.orange, rep.green, rep.inverted, rep.dummy_half_sec, rep.overlaps, rep.token_tears
        );
        return;
    }
    println!("=== [SUBTITLE QA GATE: CPS (RUST)] {} ===", opts.srt_path);
    println!("總字幕數: {} 句", rep.total);
    println!("🔴 紅色危險區 (CPS > {:.1}): {} 句", opts.red_tenths as f64 / 10.0, rep.red);
    println!("🟡 黃色偏快區 (CPS > {:.1}): {} 句", opts.orange_tenths as f64 / 10.0, rep.orange);
    println!("🟢 綠色舒適區: {} 句", rep.green);
    println!("⚠️ 異常殘缺短幀 (<= 0.55s 且 >= 8 字): {} 處", rep.dummy_half_sec);
    println!("⛔ 時間倒錯/零時長: {} 處", rep.inverted);
    println!("🔀 時間軸重疊 (Overlap): {} 處", rep.overlaps);
    println!("✂️ 詞元攔腰截斷 (Token Tear): {} 處", rep.token_tears);
}

/// 處理 cps 子指令
/// @outputs: 2
fn handle_cps(args: &[String]) {
    if args.len() < 3 {
        eprintln!("INPUT-ERROR: cps 需要 <srt_file>");
        process::exit(2);
    }
    let opts = parse_cps_opts(args);
    let content = match fs::read_to_string(opts.srt_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("INPUT-ERROR: 無法讀取 SRT '{}': {e}", opts.srt_path);
            process::exit(2);
        }
    };
    let subs = parse_srt_content(&content);
    if subs.is_empty() {
        eprintln!("INPUT-ERROR: '{}' 未解析出任何有效 SRT 字幕（Fail-Closed）", opts.srt_path);
        process::exit(2);
    }
    let Some(rep) = audit_srt_cps(&subs, opts.red_tenths, opts.orange_tenths) else {
        eprintln!("INPUT-ERROR: 門檻數值超出合法範圍 [1.0..50.0]");
        process::exit(2);
    };
    print_cps_report(&opts, &rep);
    let has_fail = rep.red > 0 || rep.inverted > 0 || rep.dummy_half_sec > 0 || rep.overlaps > 0 || rep.token_tears > 0;
    if opts.strict && has_fail {
        process::exit(1);
    }
    process::exit(0);
}

/// 切分 --allow 逗號清單
/// @outputs: 1
fn push_allow_csv(csv: &str, out: &mut Vec<String>) {
    for item in csv.split(',') {
        let t = item.trim();
        if !t.is_empty() {
            out.push(t.to_string());
        }
    }
}

/// 處理 check-eng 子指令
/// @outputs: 2
fn handle_check_eng(args: &[String]) {
    if args.len() < 3 {
        eprintln!("❌ 錯誤: check-eng 需要 <srt_file>");
        process::exit(1);
    }
    let srt_path = &args[2];
    let mut allow_owned: Vec<String> = Vec::new();
    let mut as_json = false;

    let mut i = 3;
    while i < args.len() {
        if args[i] == "--allow" && i + 1 < args.len() {
            push_allow_csv(&args[i + 1], &mut allow_owned);
            i += 2;
        } else if args[i] == "--json" {
            as_json = true;
            i += 1;
        } else {
            i += 1;
        }
    }

    let content = match fs::read_to_string(srt_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ 無法讀取 SRT '{}': {e}", srt_path);
            process::exit(1);
        }
    };
    let subs = parse_srt_content(&content);
    let allow_refs: Vec<&str> = allow_owned.iter().map(|s| s.as_str()).collect();
    let hits = find_residual_english_lines(&subs, &allow_refs);

    if as_json {
        println!(r#"{{"file":{:?},"residual_count":{},"indices":{:?}}}"#, srt_path, hits.len(), hits.iter().map(|h| h.idx).collect::<Vec<_>>());
        process::exit(if hits.is_empty() { 0 } else { 1 });
    }
    println!("Checking lines with special / untranslated terms: {srt_path}");
    for h in &hits {
        println!(
            "[{}] {} --> {}: {:?} -> {}",
            h.idx,
            format_srt_timestamp_ms(h.start_ms),
            format_srt_timestamp_ms(h.end_ms),
            h.words,
            h.text.replace('\n', " ")
        );
    }
    println!("殘留未譯英文字行數: {}", hits.len());
    process::exit(if hits.is_empty() { 0 } else { 1 });
}

/// 寫出修正後之 SRT 檔案
/// @outputs: 2
fn write_fixed_srt_file(out_path: &str, fixed: &[SrtEntry]) {
    let mut buf = String::from("\u{FEFF}");
    for s in fixed {
        buf.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            s.idx,
            format_srt_timestamp_ms(s.start_ms),
            format_srt_timestamp_ms(s.end_ms),
            s.text
        ));
    }
    if let Err(e) = fs::write(out_path, buf) {
        eprintln!("❌ 寫出修正 SRT 失敗: {e}");
        process::exit(1);
    }
}

/// 處理 vad-qa 子指令
/// @outputs: 2
fn handle_vad_qa(args: &[String]) {
    if args.len() < 4 {
        eprintln!("❌ 錯誤: vad-qa 需要 <boundaries.json> <srt_file>");
        process::exit(1);
    }
    let boundaries_path = &args[2];
    let srt_path = &args[3];
    let mut tol_ms: u32 = 100;
    let mut fix_out: Option<&str> = None;
    let mut as_json = false;

    let mut i = 4;
    while i < args.len() {
        if args[i] == "--tol-ms" && i + 1 < args.len() {
            tol_ms = args[i + 1].parse().unwrap_or(100);
            i += 2;
        } else if args[i] == "--fix-out" && i + 1 < args.len() {
            fix_out = Some(&args[i + 1]);
            i += 2;
        } else if args[i] == "--json" {
            as_json = true;
            i += 1;
        } else {
            i += 1;
        }
    }

    let b_json = match fs::read_to_string(boundaries_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ 無法讀取邊界檔案 '{boundaries_path}': {e}");
            process::exit(1);
        }
    };
    let srt_str = match fs::read_to_string(srt_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ 無法讀取 SRT 檔案 '{srt_path}': {e}");
            process::exit(1);
        }
    };

    let boundaries = parse_speech_boundaries_json(&b_json);
    let subs = parse_srt_content(&srt_str);
    let Some(rep) = evaluate_vad_boundaries(&boundaries, &subs, tol_ms) else {
        eprintln!("❌ tol_ms 超出合法範圍 [1..5000]");
        process::exit(1);
    };

    let mut fixed_written = false;
    if let Some(out_path) = fix_out {
        if let Some(fixed) = snap_subtitles_to_vad_boundaries(&boundaries, &subs, tol_ms) {
            write_fixed_srt_file(out_path, &fixed);
            fixed_written = true;
        }
    }

    if as_json {
        println!(
            r#"{{"turns":{},"subs":{},"start_pass":{},"end_pass":{},"discrepancies":{}}}"#,
            rep.total_turns, rep.total_subs, rep.turn_start_pass, rep.turn_end_pass, rep.discrepancies.len()
        );
        let ok = !subs.is_empty() && (rep.discrepancies.is_empty() || fixed_written);
        process::exit(if ok { 0 } else { 1 });
    }
    println!("=== [SUBTITLE QA GATE: VAD HOOK (RUST)] ===");
    println!("語音句段數: {} | 字幕總數: {} | 容差 <= {}ms", rep.total_turns, rep.total_subs, tol_ms);
    println!("出現時間合格: {} | 消失時間合格: {} | 超標項數: {}", rep.turn_start_pass, rep.turn_end_pass, rep.discrepancies.len());
    for d in rep.discrepancies.iter().take(10) {
        let tag = match d.kind {
            VadErrorKind::StartError => "START_ERROR",
            VadErrorKind::EndError => "END_ERROR",
        };
        println!("  • [{tag}] group={} #{} err={}ms", d.group_id, d.sub_idx, d.error_ms);
    }
    let ok = !subs.is_empty() && (rep.discrepancies.is_empty() || fixed_written);
    process::exit(if ok { 0 } else { 1 });
}

/// 處理 vad-raw-qa 子指令（以原始 vad_speech_timestamps.json 進行獨立防自評驗收）
/// @outputs: 2
fn handle_vad_raw_qa(args: &[String]) {
    if args.len() < 4 {
        eprintln!("❌ 錯誤: vad-raw-qa 需要 <vad_speech_timestamps.json> <srt_file>");
        process::exit(1);
    }
    let raw_vad_path = &args[2];
    let srt_path = &args[3];
    let mut tol_ms: u32 = 150;
    let mut max_leak_ms: u32 = 300;
    let mut as_json = false;

    let mut i = 4;
    while i < args.len() {
        if args[i] == "--tol-ms" && i + 1 < args.len() {
            tol_ms = args[i + 1].parse().unwrap_or(150);
            i += 2;
        } else if args[i] == "--max-leak-ms" && i + 1 < args.len() {
            max_leak_ms = args[i + 1].parse().unwrap_or(300);
            i += 2;
        } else if args[i] == "--json" {
            as_json = true;
            i += 1;
        } else {
            i += 1;
        }
    }

    let raw_json = match fs::read_to_string(raw_vad_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ 無法讀取原始 VAD 檔案 '{raw_vad_path}': {e}");
            process::exit(1);
        }
    };
    let srt_str = match fs::read_to_string(srt_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ 無法讀取 SRT 檔案 '{srt_path}': {e}");
            process::exit(1);
        }
    };
    let spans = parse_raw_vad_timestamps_json(&raw_json);
    let subs = parse_srt_content(&srt_str);
    if subs.is_empty() {
        eprintln!("❌ 錯誤: '{srt_path}' 未解析出任何有效 SRT 字幕（Fail-Closed）");
        process::exit(1);
    }
    let Some(rep) = evaluate_raw_vad_consistency(&spans, &subs, tol_ms, max_leak_ms) else {
        eprintln!("❌ 參數超出合法範圍 (tol_ms [1..5000], max_leak_ms [0..10000])");
        process::exit(1);
    };

    if as_json {
        println!(
            r#"{{"spans":{},"total_subs":{},"onset_fail":{},"offset_fail":{},"silent_leak_subs":{},"max_leak_ms":{}}}"#,
            spans.len(), rep.total_subs, rep.onset_fail, rep.offset_fail, rep.silent_leak_subs, rep.max_leak_ms
        );
    } else {
        println!("=== [SUBTITLE QA GATE: RAW VAD CONSISTENCY (RUST)] ===");
        println!("原始人聲區段數: {} | 字幕總數: {} | tol={}ms | max_leak={}ms", spans.len(), rep.total_subs, tol_ms, max_leak_ms);
        println!("起音超標 (Onset Fail): {} | 收尾超標 (Offset Fail): {} | 靜音洩漏句數: {} | 最大靜音洩漏: {}ms",
            rep.onset_fail, rep.offset_fail, rep.silent_leak_subs, rep.max_leak_ms);
    }
    let ok = rep.onset_fail == 0 && rep.offset_fail == 0 && rep.silent_leak_subs == 0;
    process::exit(if ok { 0 } else { 1 });
}

/// 處理 rsvp-split 子指令
/// @outputs: 2
fn handle_rsvp_split(args: &[String]) {
    if args.len() < 4 {
        eprintln!("❌ 錯誤: rsvp-split 需要 <in.srt> <out.srt>");
        process::exit(1);
    }
    let in_path = &args[2];
    let out_path = &args[3];
    let mut target_tenths: u32 = 75;
    let mut max_tenths: u32 = 110;
    let mut min_dur_ms: u32 = 850;
    let mut with_bom = true;
    let mut i = 4;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--target-cps" && i + 1 < args.len() {
            target_tenths = args[i + 1].parse::<f64>().map(|v| (v * 10.0).round() as u32).unwrap_or(75);
            i += 2;
        } else if a == "--max-cps" && i + 1 < args.len() {
            max_tenths = args[i + 1].parse::<f64>().map(|v| (v * 10.0).round() as u32).unwrap_or(110);
            i += 2;
        } else if a == "--min-dur" && i + 1 < args.len() {
            min_dur_ms = args[i + 1].parse::<f64>().map(|v| (v * 1000.0).round() as u32).unwrap_or(850);
            i += 2;
        } else if a == "--min-dur-ms" && i + 1 < args.len() {
            min_dur_ms = args[i + 1].parse().unwrap_or(850);
            i += 2;
        } else if a == "--no-bom" {
            with_bom = false;
            i += 1;
        } else {
            i += 1;
        }
    }
    let Ok(content) = fs::read_to_string(in_path) else {
        eprintln!("❌ 無法讀取輸入 SRT '{in_path}'");
        process::exit(1);
    };
    let subs = parse_srt_content(&content);
    if subs.is_empty() {
        eprintln!("❌ 錯誤: '{in_path}' 未解析出任何有效 SRT 字幕（Fail-Closed）");
        process::exit(1);
    }
    let Some(new_subs) = optimize_and_split_srt_entries(&subs, target_tenths, max_tenths, min_dur_ms) else {
        eprintln!("❌ RSVP 參數超出合法範圍");
        process::exit(1);
    };
    let rendered = render_srt_entries(&new_subs, with_bom);
    if let Err(e) = fs::write(out_path, rendered) {
        eprintln!("❌ 寫出 '{out_path}' 失敗: {e}");
        process::exit(1);
    }
    println!("成功輸出優化拆句字幕：{out_path}");
    println!("原字幕數: {} 句 -> 拆句優化後字幕數: {} 句", subs.len(), new_subs.len());
    process::exit(0);
}

/// 處理 export-yt 子指令（匯出 UTF-8 無 BOM 之繁體中文 SRT 與 WebVTT）
/// @outputs: 2
fn handle_export_yt(args: &[String]) {
    if args.len() < 4 {
        eprintln!("❌ 錯誤: export-yt 需要 <in.srt> <out_prefix>");
        process::exit(1);
    }
    let in_path = &args[2];
    let prefix = &args[3];
    let mut lang = "zh-TW";
    let mut force = false;
    let mut i = 4;
    while i < args.len() {
        if args[i] == "--lang" && i + 1 < args.len() {
            lang = &args[i + 1];
            i += 2;
        } else if args[i] == "--force" {
            force = true;
            i += 1;
        } else {
            i += 1;
        }
    }
    let Ok(content) = fs::read_to_string(in_path) else {
        eprintln!("❌ 找不到輸入字幕檔: {in_path}");
        process::exit(1);
    };
    let subs = parse_srt_content(&content);
    if !force && subs.is_empty() {
        eprintln!("❌ 錯誤: '{in_path}' 未解析出任何有效 SRT 字幕，拒絕匯出 YouTube 字幕");
        process::exit(1);
    }
    let Some(rep) = audit_srt_cps(&subs, 120, 90) else {
        process::exit(1);
    };
    let has_fail = rep.red > 0 || rep.inverted > 0 || rep.dummy_half_sec > 0 || rep.overlaps > 0 || rep.token_tears > 0;
    if !force && has_fail {
        eprintln!("❌ QA 門禁未通過 (red={}, overlaps={}, tears={})，拒絕匯出 YouTube 字幕", rep.red, rep.overlaps, rep.token_tears);
        process::exit(1);
    }
    let tc_srt = normalize_utf8_no_bom(&content);
    let tc_vtt = convert_srt_to_webvtt(&tc_srt, lang);
    let srt_out = format!("{prefix}_繁體中文.srt");
    let vtt_out = format!("{prefix}_繁體中文.vtt");
    if fs::write(&srt_out, tc_srt).is_err() || fs::write(&vtt_out, tc_vtt).is_err() {
        eprintln!("❌ 寫出 YouTube 字幕檔案失敗");
        process::exit(1);
    }
    println!("✅ 已匯出 YouTube (UTF-8 無 BOM): {srt_out}");
    println!("✅ 已匯出 YouTube WebVTT: {vtt_out}");
    process::exit(0);
}

/// 處理 align-pipeline 子指令（前置審核 -> RSVP 拆句 -> 後置嚴格複審）
/// @outputs: 2
fn handle_align_pipeline(args: &[String]) {
    if args.len() < 4 {
        eprintln!("❌ 錯誤: align-pipeline 需要 <in.srt> <out.srt>");
        process::exit(1);
    }
    let in_path = &args[2];
    let out_path = &args[3];
    let Ok(content) = fs::read_to_string(in_path) else {
        eprintln!("❌ 無法讀取輸入 SRT '{in_path}'");
        process::exit(1);
    };
    let subs = parse_srt_content(&content);
    if subs.is_empty() {
        eprintln!("❌ 錯誤: '{in_path}' 未解析出任何有效 SRT 字幕（Fail-Closed）");
        process::exit(1);
    }
    let before = audit_srt_cps(&subs, 120, 90);
    let Some(new_subs) = optimize_and_split_srt_entries(&subs, 75, 110, 850) else {
        process::exit(1);
    };
    if fs::write(out_path, render_srt_entries(&new_subs, true)).is_err() {
        eprintln!("❌ 寫出 '{out_path}' 失敗");
        process::exit(1);
    }
    let Some(after) = audit_srt_cps(&new_subs, 120, 90) else {
        process::exit(1);
    };
    if let Some(b) = before {
        println!("總句數變化：{} -> {} | 紅色區：{} -> {} | 重疊：{} | 斷詞：{}", b.total, after.total, b.red, after.red, after.overlaps, after.token_tears);
    }
    let ok = after.red == 0 && after.inverted == 0 && after.dummy_half_sec == 0 && after.overlaps == 0 && after.token_tears == 0;
    process::exit(if ok { 0 } else { 1 });
}

/// 從位元組切片指定引號位置解析 JSON 雙引號字串與結束索引
/// @outputs: 2
/// @domain: start_quote [0..10000000]
fn parse_json_string_at(bytes: &[u8], start_quote: usize) -> Option<(String, usize)> {
    if start_quote > 10_000_000 || start_quote >= bytes.len() || bytes[start_quote] != b'"' {
        return None;
    }
    let mut i = start_quote + 1;
    let mut out = Vec::new();
    let mut esc = false;
    while i < bytes.len() {
        let b = bytes[i];
        if esc {
            out.push(b);
            esc = false;
            i += 1;
            continue;
        }
        if b == b'\\' {
            esc = true;
            i += 1;
            continue;
        }
        if b == b'"' {
            let s = String::from_utf8_lossy(&out).into_owned();
            return Some((s, i + 1));
        }
        out.push(b);
        i += 1;
    }
    None
}

/// 從 JSON 字串內以狀態機逐字掃描鍵名並擷取對應雙引號字串欄位（防字串內字面碰撞繞過）
/// @outputs: 2
fn extract_hook_path_field(json_str: &str, key: &str) -> Option<String> {
    let bytes = json_str.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'"' {
            i += 1;
            continue;
        }
        let Some((token, next_i)) = parse_json_string_at(bytes, i) else {
            return None;
        };
        i = next_i;
        if token != key {
            continue;
        }
        let rest = json_str[i..].trim_start();
        if !rest.starts_with(':') {
            continue;
        }
        let val_part = rest[1..].trim_start();
        let val_offset = json_str.len() - val_part.len();
        if let Some((val, _)) = parse_json_string_at(bytes, val_offset) {
            return Some(val);
        }
    }
    None
}

/// 處理 hook-post-edit 子指令（原生 Rust PostToolUse Hook）
/// @outputs: 2
fn handle_hook_post_edit() {
    let mut buf = String::new();
    if std::io::stdin().read_to_string(&mut buf).is_err() || buf.trim().is_empty() {
        process::exit(0);
    }
    let target = extract_hook_path_field(&buf, "file_path")
        .or_else(|| extract_hook_path_field(&buf, "Path"))
        .or_else(|| extract_hook_path_field(&buf, "TargetFile"));
    let Some(path) = target else {
        process::exit(0);
    };
    if !path.to_ascii_lowercase().ends_with(".srt") {
        process::exit(0);
    }
    let Ok(content) = fs::read_to_string(&path) else {
        eprintln!("INPUT-ERROR: subtitle-cps-and-vad-guard 無法讀取 '{path}'（Fail-Closed）");
        process::exit(2);
    };
    let subs = parse_srt_content(&content);
    if subs.is_empty() {
        eprintln!("INPUT-ERROR: subtitle-cps-and-vad-guard 擋下 ({path}): 未解析出任何有效 SRT 字幕（Fail-Closed）");
        process::exit(2);
    }
    let Some(rep) = audit_srt_cps(&subs, 120, 90) else {
        process::exit(0);
    };
    let bad = rep.red > 0 || rep.inverted > 0 || rep.dummy_half_sec > 0 || rep.overlaps > 0 || rep.token_tears > 0;
    if bad {
        eprintln!(
            "❌ subtitle-cps-and-vad-guard 擋下 ({path}): red={}, dummy={}, inverted={}, overlaps={}, token_tears={}",
            rep.red, rep.dummy_half_sec, rep.inverted, rep.overlaps, rep.token_tears
        );
        process::exit(2);
    }
    process::exit(0);
}

/// 主入口點
/// @outputs: 2
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        process::exit(1);
    }

    match args[1].as_str() {
        "cps" => handle_cps(&args),
        "check-eng" => handle_check_eng(&args),
        "vad-qa" => handle_vad_qa(&args),
        "vad-raw-qa" => handle_vad_raw_qa(&args),
        "rsvp-split" => handle_rsvp_split(&args),
        "export-yt" => handle_export_yt(&args),
        "align-pipeline" => handle_align_pipeline(&args),
        "hook-post-edit" => handle_hook_post_edit(),
        "-h" | "--help" | "help" => print_usage(),
        other => {
            eprintln!("❌ 未知指令: {other}");
            print_usage();
            process::exit(1);
        }
    }
}
