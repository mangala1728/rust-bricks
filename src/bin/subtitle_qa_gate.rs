// ## Map
// Role: bin/subtitle_qa_gate — 影視字幕 CPS 閱讀速度、殘留英文字與 VAD 邊界同步驗收原生 CLI。
// Inputs: subcommand (cps / vad-qa / check-eng)、SRT 字幕路徑、boundaries.json 路徑與門檻選項。
// Outputs: 終端審查報告、JSON 輸出、貼合修正後 SRT、剛性退出碼 (0 = PASS, 1 = FAIL)。
// Invariants: 零外部依賴、零全域可變狀態、禁止 unsafe 代碼、遵守 09 號合約、函式 <= 100 行、巢狀 <= 2。

#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::process;

use rust_bricks::subtitle_qa_audit::{
    audit_srt_cps, evaluate_raw_vad_consistency, evaluate_vad_boundaries,
    find_residual_english_lines, format_srt_timestamp_ms, parse_raw_vad_timestamps_json,
    parse_speech_boundaries_json, parse_srt_content, snap_subtitles_to_vad_boundaries,
    CpsAuditReport, SrtEntry, VadErrorKind,
};

/// 列印使用說明
/// @outputs: 1
fn print_usage() {
    eprintln!(r#"
subtitle_qa_gate — 影視字幕多模態 QA 門禁統一入口 (Rust 原生版)

用法:
  subtitle_qa_gate cps <srt_file> [--red N] [--orange N] [--json] [--strict] [--warn-only]
      檢驗 SRT 字幕每秒字數 (CPS)、重疊、詞元攔腰截斷、異常 <=0.55s 短幀與時間倒錯
  subtitle_qa_gate check-eng <srt_file> [--allow NAME,...] [--json]
      掃描尚未翻譯的殘留英文詞句（預設放行 Krishna, Balarama, KRISHNA）
  subtitle_qa_gate vad-qa <boundaries.json> <srt_file> [--tol-ms N] [--fix-out <out.srt>] [--json]
      檢驗字幕起訖時間與語音活動偵測邊界誤差是否 <= 100ms，並可選填輸出修正檔
  subtitle_qa_gate vad-raw-qa <vad_speech_timestamps.json> <srt_file> [--tol-ms N] [--max-leak-ms N] [--json]
      以原始純人聲時間戳檢驗每條字幕之無聲洩漏與起訖邊界對齊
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
        eprintln!("❌ 錯誤: cps 需要 <srt_file>");
        process::exit(1);
    }
    let opts = parse_cps_opts(args);
    let content = match fs::read_to_string(opts.srt_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ 無法讀取 SRT '{}': {e}", opts.srt_path);
            process::exit(1);
        }
    };
    let subs = parse_srt_content(&content);
    let Some(rep) = audit_srt_cps(&subs, opts.red_tenths, opts.orange_tenths) else {
        eprintln!("❌ 門檻數值超出合法範圍 [1.0..50.0]");
        process::exit(1);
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
/// @outputs: 1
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

    if let Some(out_path) = fix_out {
        if let Some(fixed) = snap_subtitles_to_vad_boundaries(&boundaries, &subs, tol_ms) {
            write_fixed_srt_file(out_path, &fixed);
        }
    }

    if as_json {
        println!(
            r#"{{"turns":{},"subs":{},"start_pass":{},"end_pass":{},"discrepancies":{}}}"#,
            rep.total_turns, rep.total_subs, rep.turn_start_pass, rep.turn_end_pass, rep.discrepancies.len()
        );
        let ok = rep.discrepancies.is_empty() || fix_out.is_some();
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
    let ok = rep.discrepancies.is_empty() || fix_out.is_some();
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
        "-h" | "--help" | "help" => print_usage(),
        other => {
            eprintln!("❌ 未知指令: {other}");
            print_usage();
            process::exit(1);
        }
    }
}
