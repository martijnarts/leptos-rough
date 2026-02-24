//! Configuration options for rough rendering.

/// Options controlling the sketchy rendering effect.
#[derive(Debug, Clone)]
pub struct RoughOptions {
    /// Multiplier for all randomization. Higher = more irregular. Default: 1.0
    pub roughness: f64,
    /// Controls midpoint perpendicular displacement. Default: 1.0
    pub bowing: f64,
    /// Maximum random offset in pixels. Default: 2.0
    pub max_randomness_offset: f64,
    /// Optional seed for reproducible randomness.
    pub seed: Option<u64>,
}

impl Default for RoughOptions {
    fn default() -> Self {
        Self {
            roughness: 1.0,
            bowing: 1.0,
            max_randomness_offset: 2.0,
            seed: None,
        }
    }
}

impl RoughOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_roughness(mut self, roughness: f64) -> Self {
        self.roughness = roughness;
        self
    }

    pub fn with_bowing(mut self, bowing: f64) -> Self {
        self.bowing = bowing;
        self
    }

    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = Some(seed);
        self
    }
}
