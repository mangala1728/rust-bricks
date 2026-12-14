//! ## Map
//! - Role: Stage 2 P0.5 storyboard ID validators, Stage 5 blackboard continuity checker, and Climax Camera Hook.
//! - Inputs: Board/shot/clip IDs, adjacent shot blackboard states, and shot action/camera descriptions.
//! - Outputs: Validation booleans, continuity violation messages, and climax camera yellow-warning flags.
//! - Invariants: Zero external dependencies; zero unwrap; nesting <= 2.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlackboardChar {
    pub character_id: String,
    pub position: String,
    pub pose: String,
    pub gaze: String,
    pub emotion: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlackboardProp {
    pub name: String,
    pub holder: String,
    pub position: String,
}

const CLIMAX_KEYWORDS: [&str; 12] = [
    "反轉",
    "必殺",
    "高潮",
    "追逐",
    "衝擊",
    "impact",
    "climax",
    "finisher",
    "chase",
    "reversal",
    "explosion",
    "clash",
];

const PLAIN_CAMERAS: [&str; 10] = [
    "",
    "static",
    "fixed",
    "locked",
    "none",
    "still",
    "tripod",
    "static_wide",
    "static_medium",
    "locked_tripod",
];

/// @outputs: 1
pub fn is_valid_board_id(s: &str) -> bool {
    (16..=32).contains(&s.len())
        && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// @outputs: 1
pub fn is_valid_shot_id(s: &str) -> bool {
    let b = s.as_bytes();
    (3..=7).contains(&b.len()) && b[0] == b'S' && b[1..].iter().all(u8::is_ascii_digit)
}

/// @outputs: 1
pub fn is_valid_clip_id(s: &str) -> bool {
    let b = s.as_bytes();
    (3..=7).contains(&b.len()) && b[0] == b'C' && b[1..].iter().all(u8::is_ascii_digit)
}

/// @outputs: 1
fn norm_eq(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// @outputs: 1
pub fn check_blackboard_continuity(
    transition_type: &str,
    prev_chars: &[BlackboardChar],
    next_chars: &[BlackboardChar],
    prev_props: &[BlackboardProp],
    next_props: &[BlackboardProp],
) -> Vec<String> {
    if transition_type != "CONTINUOUS" {
        return Vec::new();
    }
    let mut errs = Vec::new();
    for pc in prev_chars {
        if !next_chars.iter().any(|nc| norm_eq(&pc.character_id, &nc.character_id)) {
            errs.push(format!("Character '{}' vanished under CONTINUOUS transition", pc.character_id));
        }
    }
    for nc in next_chars {
        let bad = prev_chars
            .iter()
            .find(|pc| norm_eq(&pc.character_id, &nc.character_id))
            .is_some_and(|pc| !norm_eq(&pc.position, &nc.position));
        if bad {
            errs.push(format!("Character '{}' position teleported to '{}'", nc.character_id, nc.position));
        }
    }
    for pp in prev_props {
        if !next_props.iter().any(|np| norm_eq(&pp.name, &np.name)) {
            errs.push(format!("Prop '{}' vanished under CONTINUOUS transition", pp.name));
        }
    }
    for np in next_props {
        let bad = prev_props
            .iter()
            .find(|pp| norm_eq(&pp.name, &np.name))
            .is_some_and(|pp| !norm_eq(&pp.holder, &np.holder) || !norm_eq(&pp.position, &np.position));
        if bad {
            errs.push(format!("Prop '{}' broke conservation: ({}, {})", np.name, np.holder, np.position));
        }
    }
    errs
}

/// @outputs: 2
pub fn check_climax_camera_hook(
    shot_texts: &[&str],
    camera_movements: &[&str],
) -> (bool, Vec<usize>) {
    let n = shot_texts.len().min(camera_movements.len());
    let mut plain_climax = Vec::new();
    for i in 0..n {
        let low = shot_texts[i].to_ascii_lowercase();
        let is_climax = CLIMAX_KEYWORDS.iter().any(|kw| low.contains(&kw.to_ascii_lowercase()));
        if !is_climax {
            continue;
        }
        let cam = camera_movements[i].trim().to_ascii_lowercase();
        if PLAIN_CAMERAS.iter().any(|p| cam == *p) {
            plain_climax.push(i);
        }
    }
    (!plain_climax.is_empty(), plain_climax)
}

/// @outputs: 1
pub fn parse_http_request_line(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
    let mut parts = trimmed.split(' ');
    let method = parts.next()?;
    let target = parts.next()?;
    let version = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    if !matches!(method, "GET" | "POST") || !matches!(version, "HTTP/1.0" | "HTTP/1.1") {
        return None;
    }
    if target.is_empty() || target.len() > 512 || !target.starts_with('/') {
        return None;
    }
    if target.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return None;
    }
    let path = target.split_once('?').map_or(target, |(p, _)| p);
    Some((method, path))
}

/// @outputs: 1
fn is_safe_segment(seg: &str) -> bool {
    !seg.is_empty()
        && !seg.starts_with('.')
        && !seg.contains("..")
        && !seg.contains('/')
        && !seg.contains('\\')
        && !seg.contains('%')
}

/// @outputs: 1
pub fn parse_evidence_rel_path(url_path: &str) -> Option<(&str, &str)> {
    let rest = url_path.strip_prefix("/api/evidence/")?;
    let (run_id, file) = rest.split_once('/')?;
    if !is_safe_segment(run_id) || !is_safe_segment(file) {
        return None;
    }
    let low = file.to_ascii_lowercase();
    let ok_ext = [".png", ".jpg", ".jpeg", ".webp"].iter().any(|ext| low.ends_with(ext));
    if !ok_ext {
        return None;
    }
    Some((run_id, file))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_p05_blackboard_and_climax_hook() {
        assert!(is_valid_board_id("a1b2c3d4e5f60708"));
        assert!(!is_valid_board_id("A1B2"));
        assert!(is_valid_shot_id("S01"));
        assert!(!is_valid_shot_id("S1"));
        assert!(is_valid_clip_id("C001"));
        assert!(!is_valid_clip_id("C1"));

        let pc = vec![BlackboardChar {
            character_id: "hero".into(),
            position: "left_foreground".into(),
            pose: "ready".into(),
            gaze: "right".into(),
            emotion: "focused".into(),
        }];
        let nc_bad = vec![BlackboardChar {
            character_id: "hero".into(),
            position: "roof_top".into(),
            pose: "punch".into(),
            gaze: "down".into(),
            emotion: "focused".into(),
        }];
        let pp = vec![BlackboardProp {
            name: "katana".into(),
            holder: "hero".into(),
            position: "right_hand".into(),
        }];
        let np_bad = vec![BlackboardProp {
            name: "katana".into(),
            holder: "villain".into(),
            position: "scabbard".into(),
        }];

        assert_eq!(check_blackboard_continuity("CONTINUOUS", &pc, &nc_bad, &pp, &np_bad).len(), 2);
        assert!(check_blackboard_continuity("TIME_SKIP", &pc, &nc_bad, &pp, &np_bad).is_empty());
        assert!(check_blackboard_continuity("MONTAGE", &pc, &nc_bad, &pp, &np_bad).is_empty());

        let (warn1, idx1) = check_climax_camera_hook(
            &["walk in", "必殺技 impact finisher"],
            &["static_wide", "static_medium"],
        );
        assert!(warn1);
        assert_eq!(idx1, vec![1]);

        let (warn2, _) = check_climax_camera_hook(
            &["walk in", "必殺技 impact finisher"],
            &["static_wide", "orbit_360"],
        );
        assert!(!warn2);

        let (warn3, idx3) = check_climax_camera_hook(
            &["climax punch", "final explosion"],
            &["orbit_360", "static"],
        );
        assert!(warn3);
        assert_eq!(idx3, vec![1]);

        assert_eq!(parse_http_request_line("GET /api/board?v=1 HTTP/1.1\r\n"), Some(("GET", "/api/board")));
        assert_eq!(parse_http_request_line("DELETE /api/board HTTP/1.1"), None);
        let long_uri = format!("GET /{} HTTP/1.1", "a".repeat(520));
        assert_eq!(parse_http_request_line(&long_uri), None);

        assert_eq!(parse_evidence_rel_path("/api/evidence/run_01/grid.png"), Some(("run_01", "grid.png")));
        assert_eq!(parse_evidence_rel_path("/api/evidence/../../etc/passwd"), None);
        assert_eq!(parse_evidence_rel_path("/api/evidence/run1/%2e%2e/secret.png"), None);
        assert_eq!(parse_evidence_rel_path("/api/evidence/run1/.hidden.png"), None);
        assert_eq!(parse_evidence_rel_path("/api/evidence/run1/shell.sh"), None);
    }
}
