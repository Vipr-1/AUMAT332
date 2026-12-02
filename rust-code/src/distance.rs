use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Default, Copy, serde::Serialize, serde::Deserialize)]
pub struct Distance {
    /// Horizontal Distance in meters
    pub horizontal: f64,
    /// Height in meters
    pub height: f64,
}

impl Distance {
    pub fn new(horizontal: f64, height: f64) -> Self {
        Self { horizontal, height }
    }

    pub fn with_horizontal(horizontal: f64) -> Self {
        Self {
            horizontal,
            ..Default::default()
        }
    }

    pub fn with_height(height: f64) -> Self {
        Self {
            height,
            ..Default::default()
        }
    }

    /// Returns self + other * dt
    pub fn scale_add(&self, deriv: Distance, dt: f64) -> Self {
        self + deriv * dt
    }
}

impl Mul<f64> for Distance {
    type Output = Distance;

    fn mul(self, rhs: f64) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal * rhs,
            height: self.height * rhs,
        }
    }
}

impl Mul<f64> for &Distance {
    type Output = Distance;

    fn mul(self, rhs: f64) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal * rhs,
            height: self.height * rhs,
        }
    }
}

impl Add<Distance> for &Distance {
    type Output = Distance;

    fn add(self, other: Distance) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal + other.horizontal,
            height: self.height + other.height,
        }
    }
}

impl Add<Distance> for Distance {
    type Output = Distance;

    fn add(self, other: Distance) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal + other.horizontal,
            height: self.height + other.height,
        }
    }
}

impl Add<&Distance> for Distance {
    type Output = Distance;

    fn add(self, other: &Self) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal + other.horizontal,
            height: self.height + other.height,
        }
    }
}

impl Add<&Distance> for &Distance {
    type Output = Distance;

    fn add(self, other: &Distance) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal + other.horizontal,
            height: self.height + other.height,
        }
    }
}

impl Sub<Distance> for &Distance {
    type Output = Distance;

    fn sub(self, other: Distance) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal - other.horizontal,
            height: self.height - other.height,
        }
    }
}

impl Sub<Distance> for Distance {
    type Output = Distance;

    fn sub(self, other: Distance) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal - other.horizontal,
            height: self.height - other.height,
        }
    }
}

impl Sub<&Distance> for Distance {
    type Output = Distance;

    fn sub(self, other: &Self) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal - other.horizontal,
            height: self.height - other.height,
        }
    }
}

impl Sub<&Distance> for &Distance {
    type Output = Distance;

    fn sub(self, other: &Distance) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal - other.horizontal,
            height: self.height - other.height,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-10;

    fn assert_close(a: f64, b: f64) {
        assert!((a - b).abs() < EPS, "expected {b}, got {a}");
    }

    #[test]
    fn distance_operations() {
        let pos = Distance::new(10.0, 2.5);
        let vel = Distance::new(20.0, -5.0);

        let next = pos.scale_add(vel, 0.5);
        assert_close(next.horizontal, 20.0);
        assert_close(next.height, 0.0);

        let diff = next - pos;
        assert_close(diff.horizontal, 10.0);
        assert_close(diff.height, -2.5);
    }
}
