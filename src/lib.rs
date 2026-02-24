//! Sketchy/hand-drawn SVG rendering for Leptos.
//!
//! Port of the core line/rectangle algorithms from rough.js.

mod components;
mod core;
mod options;

pub use components::{RoughLine, RoughRect};
pub use options::RoughOptions;
