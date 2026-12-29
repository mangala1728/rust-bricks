//! ## Map
//! - Role: Pure 09-contract 3D staging geometry helpers (line-segment vs AABB occlusion raycast, XY/Z elevation conflict detection, and 180-degree axis side-flip counter).
//! - Inputs: `Vec3` coordinates, `Aabb` bounding boxes, XY tolerance & minimum Z clearance (meters), and previous/current signed actor-side slices (`-1..=1`).
//! - Outputs: Optional clamped overlap entry parameter `t_entry = t_min.max(0.02)` when `[t_min, t_max]` overlaps `(0.02, 0.98)`, elevation conflict boolean, and axis side-flip count.
//! - Invariants: Zero external deps; zero unsafe; zero unwrap; zero recursion; nesting <= 2; bounded loops; rejects inverted AABBs, NaN/Inf, out-of-range coordinates, and invalid side codes.

const MAX_COORD_ABS: f64 = 1e9;
const MIN_T_HIT: f64 = 0.02;
const MAX_T_HIT: f64 = 0.98;
const PARALLEL_EPS: f64 = 1e-12;
const MIN_ELEVATION_DELTA_M: f64 = 0.15;
const MIN_POSITIVE_TOL: f64 = 1e-6;
const MAX_XY_TOL_M: f64 = 1000.0;
const MAX_CLEARANCE_M: f64 = 100.0;
const MAX_AXIS_ACTORS: usize = 4096;

/// 3D Cartesian position or vector in meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// Axis-aligned bounding box defined by minimum and maximum corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

/// Validates that all components of a `Vec3` are finite and within `[-1e9..1e9]`.
/// @outputs: 1
fn validate_vec3(name: &str, v: Vec3) -> Result<(), String> {
    if !v.x.is_finite() || !v.y.is_finite() || !v.z.is_finite() {
        return Err(format!("{name} contains non-finite coordinate"));
    }
    if v.x.abs() > MAX_COORD_ABS || v.y.abs() > MAX_COORD_ABS || v.z.abs() > MAX_COORD_ABS {
        return Err(format!("{name} coordinate exceeds [-1e9..1e9]"));
    }
    Ok(())
}

/// Validates finite bounded corners and enforces `min <= max` on every axis.
/// @outputs: 1
fn validate_aabb(box_aabb: &Aabb) -> Result<(), String> {
    validate_vec3("aabb.min", box_aabb.min)?;
    validate_vec3("aabb.max", box_aabb.max)?;
    if box_aabb.min.x > box_aabb.max.x
        || box_aabb.min.y > box_aabb.max.y
        || box_aabb.min.z > box_aabb.max.z
    {
        return Err("Inverted AABB: min corner exceeds max corner".to_string());
    }
    Ok(())
}

/// Clips the active segment interval `[t_min, t_max]` against one axis slab.
/// @outputs: 1
/// @domain: origin [-1e9..1e9]
/// @domain: dir [-2e9..2e9]
/// @domain: bmin [-1e9..1e9]
/// @domain: bmax [-1e9..1e9]
/// @domain: t_min [0.0..1.0]
/// @domain: t_max [0.0..1.0]
fn slab_axis_clip(
    origin: f64,
    dir: f64,
    bmin: f64,
    bmax: f64,
    t_min: f64,
    t_max: f64,
) -> Option<(f64, f64)> {
    if !origin.is_finite() || origin.abs() > MAX_COORD_ABS {
        return None;
    }
    if !dir.is_finite() || dir.abs() > 2.0 * MAX_COORD_ABS {
        return None;
    }
    if !bmin.is_finite() || !bmax.is_finite() || bmin > bmax || bmin.abs() > MAX_COORD_ABS || bmax.abs() > MAX_COORD_ABS {
        return None;
    }
    if !t_min.is_finite() || !t_max.is_finite() || !(0.0..=1.0).contains(&t_min) || !(0.0..=1.0).contains(&t_max) || t_min > t_max {
        return None;
    }
    if dir.abs() < PARALLEL_EPS {
        if origin < bmin || origin > bmax {
            return None;
        }
        return Some((t_min, t_max));
    }
    let inv_d = 1.0 / dir;
    let raw_a = (bmin - origin) * inv_d;
    let raw_b = (bmax - origin) * inv_d;
    if !raw_a.is_finite() || !raw_b.is_finite() {
        return None;
    }
    let (near, far) = if raw_a <= raw_b {
        (raw_a, raw_b)
    } else {
        (raw_b, raw_a)
    };
    let next_min = t_min.max(near);
    let next_max = t_max.min(far);
    if next_min > next_max {
        return None;
    }
    Some((next_min, next_max))
}

/// Tests whether segment `start -> end` intersects `box_aabb` over the open interior window `(0.02, 0.98)`.
///
/// Uses the Slab method clipped to `[0.0, 1.0]`. Checks true interval overlap
/// (`t_max > 0.02 && t_min < 0.98`) so wide obstacles spanning the endpoints or enclosing
/// the entire segment are never missed, returning `Some(t_min.max(0.02))`, else `None`.
/// @outputs: 1
pub fn ray_segment_hits_aabb(
    start: Vec3,
    end: Vec3,
    box_aabb: &Aabb,
) -> Result<Option<f64>, String> {
    validate_vec3("start", start)?;
    validate_vec3("end", end)?;
    validate_aabb(box_aabb)?;

    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let dz = end.z - start.z;
    if !dx.is_finite() || !dy.is_finite() || !dz.is_finite() {
        return Err("Segment direction vector is not finite".to_string());
    }
    let len_sq = dx * dx + dy * dy + dz * dz;
    if !len_sq.is_finite() {
        return Err("Segment length squared is not finite".to_string());
    }
    if len_sq <= 1e-24 {
        return Ok(None);
    }

    let (t_min, t_max) = match slab_axis_clip(start.x, dx, box_aabb.min.x, box_aabb.max.x, 0.0, 1.0) {
        Some(pair) => pair,
        None => return Ok(None),
    };
    let (t_min, t_max) = match slab_axis_clip(start.y, dy, box_aabb.min.y, box_aabb.max.y, t_min, t_max) {
        Some(pair) => pair,
        None => return Ok(None),
    };
    let (t_min, t_max) = match slab_axis_clip(start.z, dz, box_aabb.min.z, box_aabb.max.z, t_min, t_max) {
        Some(pair) => pair,
        None => return Ok(None),
    };

    if t_max > MIN_T_HIT && t_min < MAX_T_HIT {
        return Ok(Some(t_min.max(MIN_T_HIT)));
    }
    Ok(None)
}

/// Checks if two 3D staging points overlap within radial XY distance `xy_tol_m`
/// and have vertical separation strictly inside `(0.15, min_clearance_m)`.
/// `min_clearance_m` must be strictly greater than `0.15` (upper bound `100.0`).
/// @outputs: 1
/// @domain: xy_tol_m [1e-6..1000.0]
/// @domain: min_clearance_m [0.15..100.0]
pub fn check_elevation_conflict(
    a: Vec3,
    b: Vec3,
    xy_tol_m: f64,
    min_clearance_m: f64,
) -> Result<bool, String> {
    validate_vec3("a", a)?;
    validate_vec3("b", b)?;
    if !xy_tol_m.is_finite() || !(MIN_POSITIVE_TOL..=MAX_XY_TOL_M).contains(&xy_tol_m) {
        return Err(format!(
            "xy_tol_m={xy_tol_m} out of domain [{MIN_POSITIVE_TOL}..{MAX_XY_TOL_M}]"
        ));
    }
    if !min_clearance_m.is_finite()
        || min_clearance_m <= MIN_ELEVATION_DELTA_M
        || min_clearance_m > MAX_CLEARANCE_M
    {
        return Err(format!(
            "min_clearance_m={min_clearance_m} must be in ({MIN_ELEVATION_DELTA_M}..={MAX_CLEARANCE_M}]"
        ));
    }
    let xy_dist = (a.x - b.x).hypot(a.y - b.y);
    let dz = (a.z - b.z).abs();
    if !xy_dist.is_finite() || !dz.is_finite() {
        return Err("Elevation distance computation overflowed".to_string());
    }
    Ok(xy_dist <= xy_tol_m && dz > MIN_ELEVATION_DELTA_M && dz < min_clearance_m)
}

/// Counts 180-degree axis side flips across matched actor arrays (`prev != 0 && curr != 0 && prev != curr`).
/// @outputs: 1
pub fn count_axis_side_flips(prev_sides: &[i8], curr_sides: &[i8]) -> Result<usize, String> {
    if prev_sides.len() != curr_sides.len() {
        return Err(format!(
            "Slice length mismatch: prev={} curr={}",
            prev_sides.len(),
            curr_sides.len()
        ));
    }
    if prev_sides.len() > MAX_AXIS_ACTORS {
        return Err(format!(
            "Actor count {} exceeds bound {MAX_AXIS_ACTORS}",
            prev_sides.len()
        ));
    }
    let mut flips = 0_usize;
    for idx in 0..prev_sides.len() {
        let prev = prev_sides[idx];
        let curr = curr_sides[idx];
        if !(-1..=1).contains(&prev) || !(-1..=1).contains(&curr) {
            return Err(format!(
                "Side value out of domain [-1..=1] at index {idx}: prev={prev} curr={curr}"
            ));
        }
        if prev != 0 && curr != 0 && prev != curr {
            flips += 1;
        }
    }
    Ok(flips)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    fn v3(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3 { x, y, z }
    }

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
    fn test_ray_segment_hits_and_misses() {
        let box_aabb = Aabb {
            min: v3(4.0, -1.0, 0.0),
            max: v3(6.0, 1.0, 2.0),
        };
        // Direct hit through center from x=0 to x=10: enters at x=4 -> t=0.4.
        let hit = ray_segment_hits_aabb(v3(0.0, 0.0, 1.0), v3(10.0, 0.0, 1.0), &box_aabb);
        assert!(matches!(hit, Ok(Some(_))));
        if let Ok(Some(t)) = hit {
            assert_close(t, 0.4, 1e-12);
        }

        // Clear miss above box.
        let miss = ray_segment_hits_aabb(v3(0.0, 0.0, 3.0), v3(10.0, 0.0, 3.0), &box_aabb);
        assert_eq!(miss, Ok(None));

        // Start inside box exiting at x=6 from x=5 toward x=10 -> overlap [0.0, 0.2] -> clamped entry 0.02.
        let inside_exit = ray_segment_hits_aabb(v3(5.0, 0.0, 1.0), v3(10.0, 0.0, 1.0), &box_aabb);
        assert!(matches!(inside_exit, Ok(Some(_))));
        if let Ok(Some(t)) = inside_exit {
            assert_close(t, 0.02, 1e-12);
        }

        // Red-team shell S3: segment completely inside box overlaps (0.02, 0.98) -> Some(0.02).
        let fully_inside = ray_segment_hits_aabb(v3(4.5, 0.0, 1.0), v3(5.5, 0.0, 1.0), &box_aabb);
        assert_eq!(fully_inside, Ok(Some(0.02)));

        // Red-team shell S3 Case A: wall covering t=[0.01, 0.99] must report hit Some(0.02).
        let wide_wall = Aabb {
            min: v3(0.1, -1.0, 0.0),
            max: v3(9.9, 1.0, 2.0),
        };
        let span_hit = ray_segment_hits_aabb(v3(0.0, 0.0, 1.0), v3(10.0, 0.0, 1.0), &wide_wall);
        assert_eq!(span_hit, Ok(Some(0.02)));

        // Red-team shell S3 Case B: segment endpoints lying exactly on box faces t=[0.0, 1.0].
        let face_to_face = ray_segment_hits_aabb(v3(4.0, 0.0, 1.0), v3(6.0, 0.0, 1.0), &box_aabb);
        assert_eq!(face_to_face, Ok(Some(0.02)));

        // Parallel segment outside y-slab vs inside y-slab.
        let par_miss = ray_segment_hits_aabb(v3(0.0, 2.0, 1.0), v3(10.0, 2.0, 1.0), &box_aabb);
        assert_eq!(par_miss, Ok(None));
        let par_hit = ray_segment_hits_aabb(v3(0.0, 0.5, 1.0), v3(10.0, 0.5, 1.0), &box_aabb);
        assert!(matches!(par_hit, Ok(Some(_))));
        if let Ok(Some(t)) = par_hit {
            assert_close(t, 0.4, 1e-12);
        }

        // Endpoint exclusion window (0.02, 0.98): grazing at t=0.99 is ignored.
        let near_end = ray_segment_hits_aabb(v3(0.0, 0.0, 1.0), v3(4.04, 0.0, 1.0), &box_aabb);
        assert_eq!(near_end, Ok(None));

        // Red-team shell S7: zero-length segment lying on box face x=4.0 returns None.
        let zero_len_face = ray_segment_hits_aabb(v3(4.0, 0.0, 1.0), v3(4.0, 0.0, 1.0), &box_aabb);
        assert_eq!(zero_len_face, Ok(None));
    }

    /// @outputs: 1
    #[test]
    fn test_ray_segment_rejections() {
        let inverted = Aabb {
            min: v3(2.0, 0.0, 0.0),
            max: v3(1.0, 1.0, 1.0),
        };
        assert!(ray_segment_hits_aabb(v3(0.0, 0.0, 0.0), v3(5.0, 0.0, 0.0), &inverted).is_err());

        let valid = Aabb {
            min: v3(0.0, 0.0, 0.0),
            max: v3(1.0, 1.0, 1.0),
        };
        assert!(ray_segment_hits_aabb(v3(f64::NAN, 0.0, 0.0), v3(2.0, 0.0, 0.0), &valid).is_err());
        assert!(
            ray_segment_hits_aabb(v3(0.0, 0.0, 0.0), v3(f64::INFINITY, 0.0, 0.0), &valid).is_err()
        );
        let nan_box = Aabb {
            min: v3(0.0, f64::NAN, 0.0),
            max: v3(1.0, 1.0, 1.0),
        };
        assert!(ray_segment_hits_aabb(v3(0.0, 0.0, 0.0), v3(2.0, 0.0, 0.0), &nan_box).is_err());
    }

    /// @outputs: 1
    #[test]
    fn test_elevation_conflict() {
        // Overlapping in XY and 0.15 < |dz|=1.0 < 1.8 -> conflict.
        assert_eq!(
            check_elevation_conflict(v3(1.0, 1.0, 0.0), v3(1.2, 1.2, 1.0), 0.5, 1.8),
            Ok(true)
        );
        // Same floor (|dz| = 0.10 <= 0.15) -> no elevation conflict.
        assert_eq!(
            check_elevation_conflict(v3(1.0, 1.0, 0.0), v3(1.0, 1.0, 0.10), 0.5, 1.8),
            Ok(false)
        );
        // Sufficient vertical clearance (|dz| = 2.0 >= 1.8) -> no conflict.
        assert_eq!(
            check_elevation_conflict(v3(1.0, 1.0, 0.0), v3(1.0, 1.0, 2.0), 0.5, 1.8),
            Ok(false)
        );
        // Separated radially in XY (hypot(0.4, 0.4) = 0.5657 > 0.5) -> no conflict.
        assert_eq!(
            check_elevation_conflict(v3(0.0, 0.0, 0.0), v3(0.4, 0.4, 1.0), 0.5, 1.8),
            Ok(false)
        );
        // Invalid tolerance / clearance / non-finite coordinates.
        assert!(check_elevation_conflict(v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), 0.0, 1.8).is_err());
        assert!(check_elevation_conflict(v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), 0.5, -1.0).is_err());
        // Red-team shell S6: reject dead-zone min_clearance_m <= 0.15.
        assert!(check_elevation_conflict(v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 0.2), 0.5, 0.15).is_err());
        assert!(check_elevation_conflict(v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 0.2), 0.5, 0.10).is_err());
        // Tight valid min_clearance_m > 0.15 still works.
        assert_eq!(
            check_elevation_conflict(v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 0.155), 0.5, 0.16),
            Ok(true)
        );
        assert!(
            check_elevation_conflict(v3(f64::NAN, 0.0, 0.0), v3(0.0, 0.0, 1.0), 0.5, 1.8).is_err()
        );
        assert!(
            check_elevation_conflict(v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), f64::INFINITY, 1.8)
                .is_err()
        );
    }

    /// @outputs: 1
    #[test]
    fn test_count_axis_side_flips() {
        assert_eq!(count_axis_side_flips(&[-1, 0, 1, -1], &[1, 1, 1, -1]), Ok(1));
        assert_eq!(count_axis_side_flips(&[-1, 1, 0], &[1, -1, 0]), Ok(2));
        assert_eq!(count_axis_side_flips(&[-1, 0, 1], &[-1, -1, 0]), Ok(0));
        assert_eq!(count_axis_side_flips(&[], &[]), Ok(0));
        // Length mismatch and invalid side code rejected.
        assert!(count_axis_side_flips(&[-1, 1], &[-1]).is_err());
        assert!(count_axis_side_flips(&[2], &[1]).is_err());
        assert!(count_axis_side_flips(&[-1], &[-2]).is_err());
    }
}
