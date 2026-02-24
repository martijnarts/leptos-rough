# leptos-rough

Sketchy/hand-drawn SVG rendering components for
[Leptos](https://github.com/leptos-rs/leptos).

A partial port of [rough.js](https://roughjs.com/) line and rectangle
algorithms, providing Leptos components that render SVG elements with a
hand-drawn aesthetic using randomized bezier curves.

## Usage

```rust
use leptos::prelude::*;
use leptos_rough::{RoughLine, RoughRect};

#[component]
fn App() -> impl IntoView {
    view! {
        <svg width="300" height="200">
            <RoughLine x1=10.0 y1=10.0 x2=290.0 y2=10.0 stroke="black" />
            <RoughRect x=20.0 y=40.0 width=260.0 height=140.0
                stroke="black" fill="#e8e8e8" seed=42 />
        </svg>
    }
}
```

## Components

- **`RoughLine`** — A sketchy line between two points
- **`RoughRect`** — A sketchy rectangle with optional fill

Both components accept `roughness`, `bowing`, `stroke`, `stroke_width`, and an
optional `seed` for reproducible output.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT) at your option.
