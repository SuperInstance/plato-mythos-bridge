//! Symmetry detection in metric patterns.
//! Symmetry is a pattern in the numbers; it does not show that a system is healthy.

/// Longest series examined; the search takes time in the square of the length.
pub const MAX_SERIES: usize = 10_000;

fn usable(data: &[f64]) -> bool {
    (4..=MAX_SERIES).contains(&data.len()) && data.iter().all(|x| x.is_finite())
}

/// 0 for equal values, up to 1 for values of opposite sign.
fn difference(a: f64, b: f64) -> f64 {
    let scale = a.abs().max(b.abs());
    if scale == 0.0 {
        return 0.0;
    }
    let (a, b) = (a / scale, b / scale);
    (a - b).abs() / (a.abs() + b.abs())
}

/// A detected symmetry group in time series data.
#[derive(Debug, Clone, PartialEq)]
pub enum SymmetryGroup {
    /// No symmetry detected
    None,
    /// Mirror symmetry: pattern reflects around a center point
    Mirror { center_index: usize, strength: f64 },
    /// Translational symmetry: pattern repeats at intervals
    Translational { period: usize, strength: f64 },
    /// Rotational symmetry: values rotate with a shift
    Rotational { shift: usize, strength: f64 },
    /// Combined symmetries
    Combined {
        groups: Vec<Box<SymmetryGroup>>,
        overall_strength: f64,
    },
}

impl SymmetryGroup {
    /// How strong is the symmetry (0.0 = none, 1.0 = perfect).
    pub fn strength(&self) -> f64 {
        match self {
            SymmetryGroup::None => 0.0,
            SymmetryGroup::Mirror { strength, .. } => *strength,
            SymmetryGroup::Translational { strength, .. } => *strength,
            SymmetryGroup::Rotational { strength, .. } => *strength,
            SymmetryGroup::Combined {
                overall_strength, ..
            } => *overall_strength,
        }
    }

    /// Is this a meaningful symmetry (above noise threshold)?
    pub fn reaches(&self, threshold: f64) -> bool {
        self.strength() >= threshold
    }
}

/// Symmetry detector for metric time series.
#[derive(Debug, Clone)]
pub struct SymmetryDetection {
    /// Threshold below which symmetry is considered noise
    noise_threshold: f64,
}

impl SymmetryDetection {
    pub fn new(noise_threshold: f64) -> Self {
        Self { noise_threshold }
    }

    /// Detect symmetry in a time series.
    pub fn detect_metric_symmetry(&self, time_series: &[f64]) -> SymmetryGroup {
        if !usable(time_series) {
            return SymmetryGroup::None;
        }

        let mirror = self.detect_mirror(time_series);
        let translational = self.detect_translational(time_series);
        let rotational = self.detect_rotational(time_series);

        let mirror_str = mirror.strength();
        let trans_str = translational.strength();
        let rot_str = rotational.strength();

        let max_str = mirror_str.max(trans_str).max(rot_str);

        if max_str < self.noise_threshold {
            return SymmetryGroup::None;
        }

        // If multiple strong symmetries, return combined
        let strong: Vec<Box<SymmetryGroup>> = [&mirror, &translational, &rotational]
            .iter()
            .filter(|s| s.strength() >= self.noise_threshold)
            .map(|s| Box::new((*s).clone()))
            .collect();

        if strong.len() > 1 {
            SymmetryGroup::Combined {
                overall_strength: max_str,
                groups: strong,
            }
        } else if mirror_str >= trans_str && mirror_str >= rot_str {
            mirror
        } else if trans_str >= rot_str {
            translational
        } else {
            rotational
        }
    }

    fn detect_mirror(&self, data: &[f64]) -> SymmetryGroup {
        let half = data.len() / 2;
        let total: f64 = (0..half)
            .map(|i| difference(data[i], data[data.len() - 1 - i]))
            .sum();
        SymmetryGroup::Mirror {
            center_index: half,
            strength: 1.0 - total / half as f64,
        }
    }

    fn detect_translational(&self, data: &[f64]) -> SymmetryGroup {
        let len = data.len();
        let mut best = (2, 0.0);
        for period in 2..=len / 2 {
            let total: f64 = (0..len - period)
                .map(|i| difference(data[i], data[i + period]))
                .sum();
            let strength = 1.0 - total / (len - period) as f64;
            if strength > best.1 {
                best = (period, strength);
            }
        }
        SymmetryGroup::Translational {
            period: best.0,
            strength: best.1,
        }
    }

    /// How closely the series matches itself when turned round by `shift`.
    fn detect_rotational(&self, data: &[f64]) -> SymmetryGroup {
        let len = data.len();
        let mut best = (1, 0.0);
        for shift in 1..=len / 2 {
            let total: f64 = (0..len)
                .map(|i| difference(data[i], data[(i + shift) % len]))
                .sum();
            let strength = 1.0 - total / len as f64;
            if strength > best.1 {
                best = (shift, strength);
            }
        }
        SymmetryGroup::Rotational {
            shift: best.0,
            strength: best.1,
        }
    }

    /// The strength of the best symmetry found, or `None` for a series that
    /// cannot be examined: fewer than 4 or more than [`MAX_SERIES`] points, or
    /// any value that is not finite.
    pub fn symmetry_health_score(&self, time_series: &[f64]) -> Option<f64> {
        usable(time_series).then(|| self.detect_metric_symmetry(time_series).strength())
    }
}

impl Default for SymmetryDetection {
    fn default() -> Self {
        Self::new(0.3)
    }
}
