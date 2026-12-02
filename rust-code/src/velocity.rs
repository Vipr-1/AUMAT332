use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Default, Copy, serde::Serialize, serde::Deserialize)]
pub struct Velocity {
    pub horizontal: f64,
    pub vertical: f64,
}

impl Velocity {
    pub fn new(horizontal: f64, vertical: f64) -> Self {
        Self {
            horizontal,
            vertical,
        }
    }

    pub fn with_horizontal(horizontal: f64) -> Self {
        Self {
            horizontal,
            ..Default::default()
        }
    }

    pub fn with_vertical(vertical: f64) -> Self {
        Self {
            vertical,
            ..Default::default()
        }
    }

    /// The Speed magnitude v = sqrt(v_x^2 + v_y^2)
    #[inline]
    pub fn speed(&self) -> f64 {
        self.horizontal.hypot(self.vertical)
    }

    /// Returns self + other * dt
    #[inline]
    pub fn scale_add(&self, deriv: Velocity, dt: f64) -> Self {
        self + deriv * dt
    }
}

impl Mul<f64> for Velocity {
    type Output = Velocity;

    fn mul(self, rhs: f64) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal * rhs,
            vertical: self.vertical * rhs,
        }
    }
}

impl Mul<f64> for &Velocity {
    type Output = Velocity;

    fn mul(self, rhs: f64) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal * rhs,
            vertical: self.vertical * rhs,
        }
    }
}

impl Add<Velocity> for &Velocity {
    type Output = Velocity;

    fn add(self, other: Velocity) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal + other.horizontal,
            vertical: self.vertical + other.vertical,
        }
    }
}

impl Add<Velocity> for Velocity {
    type Output = Velocity;

    fn add(self, other: Velocity) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal + other.horizontal,
            vertical: self.vertical + other.vertical,
        }
    }
}

impl Add<&Velocity> for Velocity {
    type Output = Velocity;

    fn add(self, other: &Velocity) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal + other.horizontal,
            vertical: self.vertical + other.vertical,
        }
    }
}

impl Add<&Velocity> for &Velocity {
    type Output = Velocity;

    fn add(self, other: &Velocity) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal + other.horizontal,
            vertical: self.vertical + other.vertical,
        }
    }
}

impl Sub<Velocity> for &Velocity {
    type Output = Velocity;

    fn sub(self, other: Velocity) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal - other.horizontal,
            vertical: self.vertical - other.vertical,
        }
    }
}

impl Sub<Velocity> for Velocity {
    type Output = Velocity;

    fn sub(self, other: Velocity) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal - other.horizontal,
            vertical: self.vertical - other.vertical,
        }
    }
}

impl Sub<&Velocity> for Velocity {
    type Output = Velocity;

    fn sub(self, other: &Velocity) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal - other.horizontal,
            vertical: self.vertical - other.vertical,
        }
    }
}

impl Sub<&Velocity> for &Velocity {
    type Output = Velocity;

    fn sub(self, other: &Velocity) -> Self::Output {
        Self::Output {
            horizontal: self.horizontal - other.horizontal,
            vertical: self.vertical - other.vertical,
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
    fn speed_calculation() {
        // 3-4-5 right triangle
        let v = Velocity::new(3.0, -4.0);
        assert_close(v.speed(), 5.0);
        assert_close(Velocity::default().speed(), 0.0);
    }

    #[test]
    fn arithmetic_and_scale_add() {
        let v1 = Velocity::new(20.0, 0.0);
        let accel = Velocity::new(-5.416, -9.81);
        let dt = 0.1;

        let stepped = v1.scale_add(accel, dt);
        assert_close(stepped.horizontal, 19.4584);
        assert_close(stepped.vertical, -0.981);

        let sum = v1 + accel;
        assert_close(sum.horizontal, 14.584);
        assert_close(sum.vertical, -9.81);

        let diff = v1 - accel;
        assert_close(diff.horizontal, 25.416);
        assert_close(diff.vertical, 9.81);
    }
}
