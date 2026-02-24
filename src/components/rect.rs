use leptos::prelude::*;

use crate::RoughOptions;
use crate::core::rect_paths;

/// A sketchy/hand-drawn rectangle rendered as SVG.
///
/// This component renders a rectangle with a hand-drawn effect by drawing
/// four sketchy lines for each edge.
///
/// # Example
///
/// ```rust
/// view! {
///     <svg width="200" height="200">
///         <RoughRect x=10.0 y=10.0 width=180.0 height=80.0 />
///     </svg>
/// }
/// ```
#[component]
pub fn RoughRect(
    /// Top-left x coordinate
    x: f64,
    /// Top-left y coordinate
    y: f64,
    /// Rectangle width
    width: f64,
    /// Rectangle height
    height: f64,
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
    /// Fill color. Default: "none"
    #[prop(into, default = "none".to_string())]
    fill: String,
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

    let paths = rect_paths(x, y, width, height, &opts);
    let has_fill = fill != "none";

    view! {
        <g>
            // Background fill (solid rect behind the rough strokes)
            {has_fill
                .then(|| view! { <rect x=x y=y width=width height=height fill=fill.clone() /> })}
            // Rough strokes
            {paths
                .into_iter()
                .map(|path_data| {
                    view! {
                        <path
                            d=path_data
                            stroke=stroke.clone()
                            stroke-width=stroke_width
                            fill="none"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                        />
                    }
                })
                .collect_view()}
        </g>
    }
}
