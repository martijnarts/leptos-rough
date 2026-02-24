//! Core algorithms for sketchy line rendering.
//!
//! Ported from rough.js renderer.ts

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::RoughOptions;

/// Random number generator that can be seeded for reproducibility.
struct RoughRng {
    rng: StdRng,
}

impl RoughRng {
    fn new(seed: Option<u64>) -> Self {
        let rng = match seed {
            Some(s) => StdRng::seed_from_u64(s),
            None => StdRng::from_entropy(),
        };
        Self { rng }
    }

    /// Generate a random f64 between 0 and 1.
    fn random(&mut self) -> f64 {
        self.rng.r#gen::<f64>()
    }
}

/// Calculate the Euclidean distance between two points.
fn line_length(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt()
}

/// Generate a random offset scaled by roughness.
fn offset(min: f64, max: f64, opts: &RoughOptions, roughness_gain: f64, rng: &mut RoughRng) -> f64 {
    opts.roughness * roughness_gain * (rng.random() * (max - min) + min)
}

/// Generate a symmetric random offset.
fn offset_opt(x: f64, opts: &RoughOptions, roughness_gain: f64, rng: &mut RoughRng) -> f64 {
    offset(-x, x, opts, roughness_gain, rng)
}

/// Generate SVG path operations for a single sketchy line stroke.
///
/// This creates a bezier curve instead of a straight line, with control points
/// offset by bowing (perpendicular displacement) and roughness (random jitter).
fn line_ops(
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    opts: &RoughOptions,
    is_overlay: bool,
    rng: &mut RoughRng,
) -> String {
    let length = line_length(x1, y1, x2, y2);

    // Roughness gain decreases for longer lines to prevent excessive jitter
    let roughness_gain = if length < 200.0 {
        1.0
    } else if length > 500.0 {
        0.4
    } else {
        // Linear interpolation between 1.0 and 0.4
        1.0 - 0.6 * ((length - 200.0) / 300.0)
    };

    let offset_scale = if is_overlay { 0.5 } else { 1.0 };
    let max_offset = opts.max_randomness_offset * offset_scale;

    // Calculate bowing offset (perpendicular to the line)
    let bowing_offset = opts.bowing * opts.max_randomness_offset * (y2 - y1) / 200.0;
    let bowing_offset_x = opts.bowing * opts.max_randomness_offset * (x2 - x1) / 200.0;

    // Divergence point determines where control points split from the straight path
    let diverge_point = 0.2 + rng.random() * 0.2;

    // Calculate midpoint with bowing
    let mid_x = x1 + (x2 - x1) * diverge_point + offset_opt(max_offset, opts, roughness_gain, rng);
    let mid_y = y1 + (y2 - y1) * diverge_point + offset_opt(max_offset, opts, roughness_gain, rng);

    // Control points for the bezier curve
    let cp1x = mid_x + bowing_offset + offset_opt(max_offset, opts, roughness_gain, rng);
    let cp1y = mid_y - bowing_offset_x + offset_opt(max_offset, opts, roughness_gain, rng);

    let cp2_diverge = 0.6 + rng.random() * 0.2;
    let cp2x = x1
        + (x2 - x1) * cp2_diverge
        + bowing_offset
        + offset_opt(max_offset, opts, roughness_gain, rng);
    let cp2y = y1 + (y2 - y1) * cp2_diverge - bowing_offset_x
        + offset_opt(max_offset, opts, roughness_gain, rng);

    // End point with slight randomization
    let end_x = x2 + offset_opt(max_offset, opts, roughness_gain, rng);
    let end_y = y2 + offset_opt(max_offset, opts, roughness_gain, rng);

    // Generate bezier curve command
    format!("C {cp1x:.2} {cp1y:.2}, {cp2x:.2} {cp2y:.2}, {end_x:.2} {end_y:.2}")
}

/// Generate SVG path data for a sketchy line.
///
/// The line is rendered as two overlapping bezier curves with different
/// randomization to create a hand-drawn effect.
pub fn line_path(x1: f64, y1: f64, x2: f64, y2: f64, opts: &RoughOptions) -> String {
    let mut rng = RoughRng::new(opts.seed);

    // Starting point with slight offset
    let start_x = x1 + offset_opt(opts.max_randomness_offset, opts, 1.0, &mut rng);
    let start_y = y1 + offset_opt(opts.max_randomness_offset, opts, 1.0, &mut rng);

    // First stroke (main line)
    let stroke1 = line_ops(x1, y1, x2, y2, opts, false, &mut rng);

    // Second stroke (overlay with less randomization)
    let start2_x = x1 + offset_opt(opts.max_randomness_offset * 0.5, opts, 1.0, &mut rng);
    let start2_y = y1 + offset_opt(opts.max_randomness_offset * 0.5, opts, 1.0, &mut rng);
    let stroke2 = line_ops(x1, y1, x2, y2, opts, true, &mut rng);

    format!("M {start_x:.2} {start_y:.2} {stroke1} M {start2_x:.2} {start2_y:.2} {stroke2}")
}

/// Generate SVG path data for a sketchy rectangle.
///
/// Renders four sketchy lines forming the rectangle edges.
pub fn rect_paths(x: f64, y: f64, width: f64, height: f64, opts: &RoughOptions) -> Vec<String> {
    // Use sequential seeds if a seed is provided, so each side is reproducible
    // but different from each other
    let make_opts = |offset: u64| -> RoughOptions {
        let mut o = opts.clone();
        o.seed = opts.seed.map(|s| s.wrapping_add(offset));
        o
    };

    vec![
        line_path(x, y, x + width, y, &make_opts(0)), // top
        line_path(x + width, y, x + width, y + height, &make_opts(1)), // right
        line_path(x + width, y + height, x, y + height, &make_opts(2)), // bottom
        line_path(x, y + height, x, y, &make_opts(3)), // left
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_length() {
        assert!((line_length(0.0, 0.0, 3.0, 4.0) - 5.0).abs() < 0.001);
    }

    #[test]
    fn test_line_path_with_seed_is_reproducible() {
        let opts = RoughOptions::default().with_seed(42);
        let path1 = line_path(0.0, 0.0, 100.0, 100.0, &opts);
        let path2 = line_path(0.0, 0.0, 100.0, 100.0, &opts);
        assert_eq!(path1, path2);
    }

    #[test]
    fn test_line_path_without_seed_varies() {
        let opts = RoughOptions::default();
        let path1 = line_path(0.0, 0.0, 100.0, 100.0, &opts);
        let path2 = line_path(0.0, 0.0, 100.0, 100.0, &opts);
        // Without seed, paths should differ (very high probability)
        assert_ne!(path1, path2);
    }

    #[test]
    fn test_rect_paths_returns_four_paths() {
        let opts = RoughOptions::default().with_seed(42);
        let paths = rect_paths(0.0, 0.0, 100.0, 50.0, &opts);
        assert_eq!(paths.len(), 4);
    }
}
