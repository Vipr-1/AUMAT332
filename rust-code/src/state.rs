//! # Math Utilities
//!
//! A collection of basic arithmetic helpers for the crate.

use std::ops::{Add, Mul, Sub};

use crate::{distance::Distance, params::Params, velocity::Velocity};

#[derive(Debug, Clone, Default, Copy, serde::Serialize, serde::Deserialize)]
pub struct State {
    /// Velocity
    pub velocity: Velocity,
    pub distance: Distance,
}

impl State {
    pub fn with_velocity(velocity: Velocity) -> Self {
        Self {
            velocity,
            ..Default::default()
        }
    }
    pub fn with_distance(distance: Distance) -> Self {
        Self {
            distance,
            ..Default::default()
        }
    }

    /// Advances state linearly by a derivative scaled by dt
    pub fn scale_add(&self, deriv: State, dt: f64) -> Self {
        Self {
            velocity: self.velocity.scale_add(deriv.velocity, dt),
            distance: self.distance.scale_add(deriv.distance, dt),
        }
    }

    /// This function is used to advance the `State` forward by `dt` amount (seconds)
    /// using Runge-Kutta 4th order numerical intefration method.
    ///
    /// RK4 samples the derivative field four times across `[t, t + dt]`
    /// and combines them with weights (1, 2, 2, 1) / 6 to achieve O(dt^5) local truncation error.
    pub fn step(&self, params: &Params, dt: f64) -> State {
        // k1: slope at the beginning of the interval (t)
        let k_1 = params.derive(*self);
        // k2: first estimate of the slope at the midpoint (t + dt/2) using k1
        let k_2 = params.derive(self.scale_add(k_1, 0.5 * dt));
        // k3: refined estimate of the slope at the midpoint (t + dt/2) using k2
        let k_3 = params.derive(self.scale_add(k_2, 0.5 * dt));
        // k4: estimate of the slope at the end of the interval (t + dt) using k3
        let k_4 = params.derive(self.scale_add(k_3, dt));

        // Weighted average step: s_{n+1} = s_n + (dt / 6) * (k1 + 2*k2 + 2*k3 + k4)
        self + (k_1 + (k_2 * 2.0) + (k_3 * 2.0) + k_4) * (dt / 6.0)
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
