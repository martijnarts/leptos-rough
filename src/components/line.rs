use leptos::prelude::*;

use crate::RoughOptions;
use crate::core::line_path;

/// A sketchy/hand-drawn line rendered as SVG.
///
/// This component renders a line between two points with a hand-drawn effect
/// using bezier curves and randomized control points.
///
/// # Example
///
/// ```rust
/// view! {
///     <svg width="200" height="200">
///         <RoughLine x1=10.0 y1=10.0 x2=190.0 y2=190.0 />
///     </svg>
/// }
/// ```
#[component]
pub fn RoughLine(
    /// Starting x coordinate
    x1: f64,
    /// Starting y coordinate
    y1: f64,
    /// Ending x coordinate
    x2: f64,
    /// Ending y coordinate
    y2: f64,
    /// Roughness multiplier. Higher = more irregular. Default: 1.0
    #[prop(default = 1.0)]
    roughness: f64,
    /// Bowing amount. Controls midpoint perpendicular displacement. Default: 1.0
    #[prop(default = 1.0)]
    bowing: f64,
    /// Stroke color. Default: "currentColor"
    #[prop(into, default = "currentColor".to_string())]
    stroke: String,
    /// Stroke width in pixels. Default: 1.0
    #[prop(default = 1.0)]
    stroke_width: f64,
    /// Optional seed for reproducible randomness
    #[prop(optional)]
    seed: Option<u64>,
) -> impl IntoView {
    let opts = RoughOptions {
        roughness,
        bowing,
        seed,
        ..Default::default()
    };

    let path_data = line_path(x1, y1, x2, y2, &opts);

    view! {
        <path
            d=path_data
            stroke=stroke
            stroke-width=stroke_width
            fill="none"
            stroke-linecap="round"
        />
    }
}
