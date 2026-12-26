//! Quipu encoding for tile compression — encode tile values as hierarchical knot sequences.
//! Inspired by Incan quipu: data as knotted cords with checksum validation.

/// A single knot in a quipu cord.
#[derive(Debug, Clone, PartialEq)]
pub enum Knot {
    /// Single knot representing a digit 0-9
    Digit(u8),
    /// A branch point leading to sub-cords
    Branch(CordTree),
    /// Marks a negative value; first knot of a branch.
    Minus,
}

/// A cord tree: hierarchical representation of tile values.
#[derive(Debug, Clone, PartialEq)]
pub struct CordTree {
    /// The knots on this cord (in order)
    pub knots: Vec<Knot>,
    /// Checksum for corruption detection
    pub checksum: u64,
}

impl CordTree {
    pub fn new(knots: Vec<Knot>) -> Self {
        let mut cord = Self { knots, checksum: 0 };
        cord.checksum = cord.compute_checksum();
        cord
    }

    /// FNV-1a over every knot in order, with branch starts and ends.
    fn compute_checksum(&self) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mix = |byte: u8| hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        // An explicit stack, so that deep nesting cannot overflow the call stack.
        let mut stack = vec![self.knots.iter()];
        while let Some(top) = stack.last_mut() {
            match top.next() {
                Some(Knot::Digit(d)) => {
                    mix(1);
                    mix(*d);
                }
                Some(Knot::Minus) => mix(2),
                Some(Knot::Branch(sub)) => {
                    mix(3);
                    stack.push(sub.knots.iter());
                }
                None => {
                    mix(4);
                    stack.pop();
                }
            }
        }
        hash
    }

    /// Validate the cord tree against its checksum.
    pub fn validate(&self) -> bool {
        self.compute_checksum() == self.checksum
    }

    /// Count total knots including branches.
    pub fn knot_count(&self) -> usize {
        let mut count = 0;
        let mut stack = vec![self];
        while let Some(cord) = stack.pop() {
            count += cord.knots.len();
            stack.extend(cord.knots.iter().filter_map(|k| match k {
                Knot::Branch(sub) => Some(sub),
                _ => None,
            }));
        }
        count
    }
}

/// Quipu tile encoder/decoder.
#[derive(Debug, Clone)]
pub struct QuipuTile {
    precision: u8, // decimal places to encode
}

impl QuipuTile {
    pub fn new(precision: u8) -> Self {
        Self { precision }
    }

    /// Encode each value, rounded to the chosen number of decimal places.
    ///
    /// # Errors
    ///
    /// A value that is not finite, or too large to keep every digit at this
    /// precision (more than 2^53 when scaled).
    pub fn encode_tiles(&self, tiles: &[f64]) -> Result<CordTree, String> {
        let scale = 10f64.powi(i32::from(self.precision));
        let mut knots = Vec::with_capacity(tiles.len());
        for &value in tiles {
            let scaled = (value * scale).round();
            if !(scaled.is_finite() && scaled.abs() <= 9_007_199_254_740_992.0) {
                return Err(format!("cannot encode {value} exactly"));
            }
            let mut digits: Vec<Knot> = (scaled.abs() as u64)
                .to_string()
                .bytes()
                .map(|b| Knot::Digit(b - b'0'))
                .collect();
            if scaled < 0.0 {
                digits.insert(0, Knot::Minus);
            }
            knots.push(if digits.len() == 1 {
                digits.remove(0)
            } else {
                Knot::Branch(CordTree::new(digits))
            });
        }
        Ok(CordTree::new(knots))
    }

    /// Decode a cord made by [`QuipuTile::encode_tiles`] with the same precision.
    ///
    /// # Errors
    ///
    /// A checksum that does not match, or a shape that `encode_tiles` does not make.
    pub fn decode_tiles(&self, cord: &CordTree) -> Result<Vec<f64>, String> {
        if !cord.validate() {
            return Err("Checksum mismatch: cord tree is corrupted".into());
        }
        cord.knots.iter().map(|k| self.knot_to_value(k)).collect()
    }

    fn knot_to_value(&self, knot: &Knot) -> Result<f64, String> {
        let digits = match knot {
            Knot::Branch(sub) => sub.knots.as_slice(),
            single => std::slice::from_ref(single),
        };
        let (sign, digits) = match digits {
            [Knot::Minus, rest @ ..] => (-1.0, rest),
            _ => (1.0, digits),
        };
        if digits.is_empty() {
            return Err("A value has no digits".into());
        }
        let mut value = 0.0;
        for knot in digits {
            match knot {
                Knot::Digit(d) if *d <= 9 => value = value * 10.0 + f64::from(*d),
                _ => return Err("A value holds something other than digits".into()),
            }
        }
        Ok(sign * value / 10f64.powi(i32::from(self.precision)))
    }
}

impl Default for QuipuTile {
    fn default() -> Self {
        Self::new(1)
    }
}
