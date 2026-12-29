//! ## Map
//! - Role: Pure 09-contract camera optics calculator (HFoV/VFoV, hyperfocal distance, depth of field, EV shutter speed, bokeh tier, lens role, shutter label).
//! - Inputs: Focal length (mm), aperture f-number, focus distance (m), sensor width (mm), exposure value EV (ISO 100 base).
//! - Outputs: `CameraOpticsResult` struct, bokeh tier label, 35mm-equivalent lens role label, and formatted shutter label.
//! - Invariants: Zero external deps; zero unsafe; zero unwrap; zero recursion; nesting <= 2; bounded pure math; strict finiteness & domain guards; assumes 3:2 sensor aspect ratio, Zeiss CoC = diag / 1500, and ISO 100 EV baseline.

const MIN_FOCAL_MM: f64 = 12.0;
const MAX_FOCAL_MM: f64 = 400.0;
const MIN_APERTURE_F: f64 = 1.0;
const MAX_APERTURE_F: f64 = 32.0;
const MIN_DISTANCE_M: f64 = 0.3;
const MAX_DISTANCE_M: f64 = 100.0;
const MIN_SENSOR_WIDTH_MM: f64 = 12.0;
const MAX_SENSOR_WIDTH_MM: f64 = 70.0;
const MIN_EV: f64 = -4.0;
const MAX_EV: f64 = 20.0;
const FULL_FRAME_WIDTH_MM: f64 = 36.0;
const ASPECT_HEIGHT_RATIO: f64 = 2.0 / 3.0;
const ZEISS_COC_DIVISOR: f64 = 1500.0;
const MIN_SHUTTER_SEC: f64 = 1e-7;
const MAX_SHUTTER_SEC: f64 = 32_768.0;

/// Computed optical geometry and exposure metadata for a single camera setup.
#[derive(Debug, Clone, PartialEq)]
pub struct CameraOpticsResult {
    pub hfov_deg: f64,
    pub vfov_deg: f64,
    pub hyperfocal_m: f64,
    pub dof_near_m: f64,
    pub dof_far_m: Option<f64>,
    pub shutter_sec: f64,
    pub bokeh_tier: &'static str,
    pub lens_role: &'static str,
}

/// Validates a finite `f64` scalar lies within `[lo..=hi]`.
/// @outputs: 1
/// @domain: value [-1e12..1e12]
/// @domain: lo [-1e12..1e12]
/// @domain: hi [-1e12..1e12]
fn require_in_range(name: &str, value: f64, lo: f64, hi: f64) -> Result<(), String> {
    if !value.is_finite() || !lo.is_finite() || !hi.is_finite() || lo > hi {
        return Err(format!("{name} has non-finite value or invalid domain bounds"));
    }
    if value < lo || value > hi {
        return Err(format!("{name}={value} out of domain [{lo}..{hi}]"));
    }
    Ok(())
}

/// Classifies depth-of-field bokeh character from the lens aperture f-number.
/// @outputs: 1
/// @domain: aperture_f [1.0..32.0]
pub fn classify_bokeh_tier(aperture_f: f64) -> Result<&'static str, String> {
    if !aperture_f.is_finite() || !(MIN_APERTURE_F..=MAX_APERTURE_F).contains(&aperture_f) {
        return Err(format!("aperture_f={aperture_f} out of domain [1.0..32.0]"));
    }
    let tier = if aperture_f <= 1.8 {
        "ultra_shallow"
    } else if aperture_f <= 2.8 {
        "shallow"
    } else if aperture_f <= 5.6 {
        "medium"
    } else if aperture_f <= 11.0 {
        "deep"
    } else {
        "pan_focus"
    };
    Ok(tier)
}

/// Classifies cinematic lens storytelling role using 36mm full-frame equivalent focal length.
/// @outputs: 1
/// @domain: focal_mm [12.0..400.0]
/// @domain: sensor_width_mm [12.0..70.0]
pub fn classify_lens_role(focal_mm: f64, sensor_width_mm: f64) -> Result<&'static str, String> {
    if !focal_mm.is_finite() || !(MIN_FOCAL_MM..=MAX_FOCAL_MM).contains(&focal_mm) {
        return Err(format!("focal_mm={focal_mm} out of domain [12.0..400.0]"));
    }
    if !sensor_width_mm.is_finite()
        || !(MIN_SENSOR_WIDTH_MM..=MAX_SENSOR_WIDTH_MM).contains(&sensor_width_mm)
    {
        return Err(format!(
            "sensor_width_mm={sensor_width_mm} out of domain [12.0..70.0]"
        ));
    }
    let eq_focal_mm = focal_mm * (FULL_FRAME_WIDTH_MM / sensor_width_mm);
    if !eq_focal_mm.is_finite() {
        return Err("Equivalent focal length is not finite".to_string());
    }
    let role = if eq_focal_mm < 24.0 {
        "ultra_wide_establishing"
    } else if eq_focal_mm < 35.0 {
        "wide_environmental"
    } else if eq_focal_mm < 60.0 {
        "standard_narrative"
    } else if eq_focal_mm < 105.0 {
        "medium_tele_portrait"
    } else {
        "telephoto_compression"
    };
    Ok(role)
}

/// Formats exposure duration in seconds as a human-readable shutter label (e.g. `1/125s`, `2.0s`).
/// @outputs: 1
/// @domain: shutter_sec [1e-7..32768.0]
pub fn format_shutter_label(shutter_sec: f64) -> Result<String, String> {
    if !shutter_sec.is_finite() || !(MIN_SHUTTER_SEC..=MAX_SHUTTER_SEC).contains(&shutter_sec) {
        return Err(format!(
            "shutter_sec={shutter_sec} out of domain [{MIN_SHUTTER_SEC}..{MAX_SHUTTER_SEC}]"
        ));
    }
    if shutter_sec < 0.5 {
        let denom = (1.0 / shutter_sec).round().max(1.0) as u64;
        return Ok(format!("1/{denom}s"));
    }
    Ok(format!("{shutter_sec:.1}s"))
}

/// Computes hyperfocal distance and DoF near/far bounds in meters.
/// @outputs: 1
/// @domain: focal_mm [12.0..400.0]
/// @domain: aperture_f [1.0..32.0]
/// @domain: distance_mm [300.0..100000.0]
/// @domain: coc_mm [0.001..1.0]
fn compute_dof_bounds(
    focal_mm: f64,
    aperture_f: f64,
    distance_mm: f64,
    coc_mm: f64,
) -> Result<(f64, f64, Option<f64>), String> {
    require_in_range("focal_mm", focal_mm, MIN_FOCAL_MM, MAX_FOCAL_MM)?;
    require_in_range("aperture_f", aperture_f, MIN_APERTURE_F, MAX_APERTURE_F)?;
    require_in_range(
        "distance_mm",
        distance_mm,
        MIN_DISTANCE_M * 1000.0,
        MAX_DISTANCE_M * 1000.0,
    )?;
    require_in_range("coc_mm", coc_mm, 0.001, 1.0)?;

    let h_minus_f_mm = (focal_mm * focal_mm) / (aperture_f * coc_mm);
    let hyperfocal_mm = h_minus_f_mm + focal_mm;
    let near_denom = h_minus_f_mm + (distance_mm - focal_mm);
    if near_denom <= 0.0 || !near_denom.is_finite() {
        return Err("Invalid DoF near denominator".to_string());
    }
    let dof_near_m = (h_minus_f_mm * distance_mm / near_denom) / 1000.0;
    let far_denom = h_minus_f_mm - (distance_mm - focal_mm);
    let dof_far_m = if distance_mm >= hyperfocal_mm
        || far_denom <= hyperfocal_mm * 1e-12
        || !far_denom.is_finite()
    {
        None
    } else {
        Some((h_minus_f_mm * distance_mm / far_denom) / 1000.0)
    };
    Ok((hyperfocal_mm / 1000.0, dof_near_m, dof_far_m))
}

/// Computes FOV, hyperfocal distance, DoF near/far bounds, EV shutter speed, bokeh tier, and lens role.
/// @outputs: 1
/// @domain: focal_mm [12.0..400.0]
/// @domain: aperture_f [1.0..32.0]
/// @domain: distance_m [0.3..100.0]
/// @domain: sensor_width_mm [12.0..70.0]
/// @domain: ev [-4.0..20.0]
pub fn compute_camera_optics(
    focal_mm: f64,
    aperture_f: f64,
    distance_m: f64,
    sensor_width_mm: f64,
    ev: f64,
) -> Result<CameraOpticsResult, String> {
    require_in_range("focal_mm", focal_mm, MIN_FOCAL_MM, MAX_FOCAL_MM)?;
    require_in_range("aperture_f", aperture_f, MIN_APERTURE_F, MAX_APERTURE_F)?;
    require_in_range("distance_m", distance_m, MIN_DISTANCE_M, MAX_DISTANCE_M)?;
    require_in_range("sensor_width_mm", sensor_width_mm, MIN_SENSOR_WIDTH_MM, MAX_SENSOR_WIDTH_MM)?;
    require_in_range("ev", ev, MIN_EV, MAX_EV)?;

    let distance_mm = distance_m * 1000.0;
    if distance_mm <= focal_mm {
        return Err(format!("distance_m={distance_m} must exceed focal length ({focal_mm}mm)"));
    }

    let sensor_height_mm = sensor_width_mm * ASPECT_HEIGHT_RATIO;
    let coc_mm = sensor_width_mm.hypot(sensor_height_mm) / ZEISS_COC_DIVISOR;
    let hfov_deg = 2.0 * (sensor_width_mm / (2.0 * focal_mm)).atan().to_degrees();
    let vfov_deg = 2.0 * (sensor_height_mm / (2.0 * focal_mm)).atan().to_degrees();
    let (hyperfocal_m, dof_near_m, dof_far_m) =
        compute_dof_bounds(focal_mm, aperture_f, distance_mm, coc_mm)?;
    let shutter_sec = (aperture_f * aperture_f) / 2.0_f64.powf(ev);
    let all_finite = hfov_deg.is_finite()
        && vfov_deg.is_finite()
        && hyperfocal_m.is_finite()
        && dof_near_m.is_finite()
        && shutter_sec.is_finite();
    if !all_finite {
        return Err("Computed optics produced non-finite value".to_string());
    }

    Ok(CameraOpticsResult {
        hfov_deg,
        vfov_deg,
        hyperfocal_m,
        dof_near_m,
        dof_far_m,
        shutter_sec,
        bokeh_tier: classify_bokeh_tier(aperture_f)?,
        lens_role: classify_lens_role(focal_mm, sensor_width_mm)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    /// @domain: actual [-1e12..1e12]
    /// @domain: expected [-1e12..1e12]
    /// @domain: eps [0.0..1.0]
    fn assert_close(actual: f64, expected: f64, eps: f64) {
        assert!(
            actual.is_finite() && expected.is_finite() && eps.is_finite() && eps >= 0.0,
            "invalid assert_close inputs"
        );
        assert!(
            (actual - expected).abs() <= eps,
            "actual={actual} expected={expected} eps={eps}"
        );
    }

    /// @outputs: 1
    #[test]
    fn test_golden_50mm_f2_full_frame_ev14() {
        let res = compute_camera_optics(50.0, 2.0, 3.0, 36.0, 14.0);
        assert!(res.is_ok());
        let r = match res {
            Ok(v) => v,
            Err(_) => return,
        };
        assert_close(r.hfov_deg, 39.5977527090, 1e-9);
        assert_close(r.vfov_deg, 26.9914665616, 1e-9);
        assert_close(r.hyperfocal_m, 43.385952830096, 1e-9);
        assert_close(r.dof_near_m, 2.8087972817, 1e-9);
        assert!(r.dof_far_m.is_some());
        if let Some(far) = r.dof_far_m {
            assert_close(far, 3.2191355999, 1e-9);
        }
        assert_close(r.shutter_sec, 1.0 / 4096.0, 1e-12);
        assert_eq!(r.bokeh_tier, "shallow");
        assert_eq!(r.lens_role, "standard_narrative");
        assert_eq!(format_shutter_label(r.shutter_sec), Ok("1/4096s".to_string()));
    }

    /// @outputs: 1
    #[test]
    fn test_hyperfocal_infinity_branch() {
        // 50mm f/2.0 @ 50m > H (~43.386m) -> dof_far_m is None
        let beyond = compute_camera_optics(50.0, 2.0, 50.0, 36.0, 12.0);
        assert!(beyond.is_ok());
        if let Ok(r) = beyond {
            assert_eq!(r.dof_far_m, None);
            assert_close(r.shutter_sec, 1.0 / 1024.0, 1e-12);
        }
        // Focused exactly at hyperfocal distance H -> dof_near = H / 2, dof_far = None
        let h_m = 43.385952830096_f64;
        let at_h = compute_camera_optics(50.0, 2.0, h_m, 36.0, 12.0);
        assert!(at_h.is_ok());
        if let Ok(r) = at_h {
            assert_eq!(r.dof_far_m, None);
            assert_close(r.dof_near_m, h_m / 2.0, 1e-9);
        }
    }

    /// @outputs: 1
    #[test]
    fn test_helpers_and_shutter_extreme_corners() {
        assert_eq!(classify_bokeh_tier(1.4), Ok("ultra_shallow"));
        assert_eq!(classify_bokeh_tier(2.0), Ok("shallow"));
        assert_eq!(classify_bokeh_tier(4.0), Ok("medium"));
        assert_eq!(classify_bokeh_tier(8.0), Ok("deep"));
        assert_eq!(classify_bokeh_tier(16.0), Ok("pan_focus"));

        assert_eq!(classify_lens_role(16.0, 36.0), Ok("ultra_wide_establishing"));
        assert_eq!(classify_lens_role(24.0, 36.0), Ok("wide_environmental"));
        assert_eq!(classify_lens_role(35.0, 24.0), Ok("standard_narrative"));
        assert_eq!(classify_lens_role(85.0, 36.0), Ok("medium_tele_portrait"));
        assert_eq!(classify_lens_role(135.0, 36.0), Ok("telephoto_compression"));

        assert_eq!(format_shutter_label(0.008), Ok("1/125s".to_string()));
        assert_eq!(format_shutter_label(0.5), Ok("0.5s".to_string()));
        assert_eq!(format_shutter_label(2.5), Ok("2.5s".to_string()));

        // Extreme valid EV/aperture corners must format cleanly.
        let fast = compute_camera_optics(24.0, 1.0, 2.0, 36.0, 20.0);
        assert!(fast.is_ok());
        if let Ok(r) = fast {
            assert_eq!(format_shutter_label(r.shutter_sec), Ok("1/1048576s".to_string()));
        }
        let slow = compute_camera_optics(24.0, 32.0, 2.0, 36.0, -4.0);
        assert!(slow.is_ok());
        if let Ok(r) = slow {
            assert_eq!(format_shutter_label(r.shutter_sec), Ok("16384.0s".to_string()));
        }
    }

    /// @outputs: 1
    #[test]
    fn test_domain_and_non_finite_rejections() {
        assert!(compute_camera_optics(11.9, 2.0, 3.0, 36.0, 14.0).is_err());
        assert!(compute_camera_optics(400.1, 2.0, 3.0, 36.0, 14.0).is_err());
        assert!(compute_camera_optics(50.0, 0.9, 3.0, 36.0, 14.0).is_err());
        assert!(compute_camera_optics(50.0, 32.1, 3.0, 36.0, 14.0).is_err());
        assert!(compute_camera_optics(50.0, 2.0, 0.29, 36.0, 14.0).is_err());
        assert!(compute_camera_optics(50.0, 2.0, 100.1, 36.0, 14.0).is_err());
        assert!(compute_camera_optics(50.0, 2.0, 3.0, 11.9, 14.0).is_err());
        assert!(compute_camera_optics(50.0, 2.0, 3.0, 70.1, 14.0).is_err());
        assert!(compute_camera_optics(50.0, 2.0, 3.0, 36.0, -4.1).is_err());
        assert!(compute_camera_optics(50.0, 2.0, 3.0, 36.0, 20.1).is_err());
        // Cannot focus closer than or equal to focal length.
        assert!(compute_camera_optics(400.0, 4.0, 0.3, 36.0, 14.0).is_err());
        assert!(compute_camera_optics(300.0, 4.0, 0.3, 36.0, 14.0).is_err());

        assert!(compute_camera_optics(f64::NAN, 2.0, 3.0, 36.0, 14.0).is_err());
        assert!(compute_camera_optics(50.0, f64::INFINITY, 3.0, 36.0, 14.0).is_err());
        assert!(compute_camera_optics(50.0, 2.0, f64::NEG_INFINITY, 36.0, 14.0).is_err());
        assert!(compute_camera_optics(50.0, 2.0, 3.0, f64::NAN, 14.0).is_err());
        assert!(compute_camera_optics(50.0, 2.0, 3.0, 36.0, f64::INFINITY).is_err());

        assert!(classify_bokeh_tier(f64::NAN).is_err());
        assert!(classify_bokeh_tier(0.5).is_err());
        assert!(classify_lens_role(f64::INFINITY, 36.0).is_err());
        assert!(classify_lens_role(50.0, 10.0).is_err());
        assert!(format_shutter_label(0.0).is_err());
        assert!(format_shutter_label(f64::NAN).is_err());
        assert!(format_shutter_label(40_000.0).is_err());
    }
}
