use std::ops::{Add, Mul, Sub};

use crate::{distance::Distance, velocity::Velocity};

#[derive(Debug, Clone, Default, Copy)]
pub struct State {
    /// Velocity
    pub velocity: Velocity,
    pub distance: Distance,
}

impl State {
    /// Advances state linearly by a derivative scaled by dt
    pub fn scale_add(&self, deriv: State, dt: f64) -> Self {
        Self {
            velocity: self.velocity.scale_add(deriv.velocity, dt),
            distance: self.distance.scale_add(deriv.distance, dt),
        }
    }
}

impl Mul<f64> for State {
    type Output = State;

    fn mul(self, rhs: f64) -> Self::Output {
        Self::Output {
            velocity: self.velocity * rhs,
            distance: self.distance * rhs,
        }
    }
}

impl Mul<f64> for &State {
    type Output = State;

    fn mul(self, rhs: f64) -> Self::Output {
        Self::Output {
            velocity: self.velocity * rhs,
            distance: self.distance * rhs,
        }
    }
}

impl Add<State> for &State {
    type Output = State;

    fn add(self, other: State) -> Self::Output {
        Self::Output {
            velocity: self.velocity + other.velocity,
            distance: self.distance + other.distance,
        }
    }
}

impl Add<State> for State {
    type Output = State;

    fn add(self, other: State) -> Self::Output {
        Self::Output {
            velocity: self.velocity + other.velocity,
            distance: self.distance + other.distance,
        }
    }
}

impl Add<&State> for State {
    type Output = State;

    fn add(self, other: &Self) -> Self::Output {
        Self::Output {
            velocity: self.velocity + other.velocity,
            distance: self.distance + other.distance,
        }
    }
}

impl Add<&State> for &State {
    type Output = State;

    fn add(self, other: &State) -> Self::Output {
        Self::Output {
            velocity: self.velocity + other.velocity,
            distance: self.distance + other.distance,
        }
    }
}

impl Sub<State> for &State {
    type Output = State;

    fn sub(self, other: State) -> Self::Output {
        Self::Output {
            velocity: self.velocity - other.velocity,
            distance: self.distance - other.distance,
        }
    }
}

impl Sub<State> for State {
    type Output = State;

    fn sub(self, other: State) -> Self::Output {
        Self::Output {
            velocity: self.velocity - other.velocity,
            distance: self.distance - other.distance,
        }
    }
}

impl Sub<&State> for State {
    type Output = State;

    fn sub(self, other: &Self) -> Self::Output {
        Self::Output {
            velocity: self.velocity - other.velocity,
            distance: self.distance - other.distance,
        }
    }
}

impl Sub<&State> for &State {
    type Output = State;

    fn sub(self, other: &State) -> Self::Output {
        Self::Output {
            velocity: self.velocity - other.velocity,
            distance: self.distance - other.distance,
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
    fn state_scale_add_and_operators() {
        let s = State {
            velocity: Velocity::new(20.0, 10.0),
            distance: Distance::new(0.0, 1.0),
        };
        let deriv = State {
            velocity: Velocity::new(-2.0, -9.81),
            distance: Distance::new(20.0, 10.0),
        };

        let next = s.scale_add(deriv, 0.5);
        assert_close(next.velocity.horizontal, 19.0);
        assert_close(next.velocity.vertical, 5.095);
        assert_close(next.distance.horizontal, 10.0);
        assert_close(next.distance.height, 6.0);

        let doubled = s * 2.0;
        assert_close(doubled.velocity.horizontal, 40.0);
        assert_close(doubled.distance.height, 2.0);
    }
}
