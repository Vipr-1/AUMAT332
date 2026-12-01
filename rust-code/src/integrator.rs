use crate::{distance::Distance, params::Params, state::State, velocity::Velocity};

pub struct TrajectoryResult {
    /// States from T = 0 to Final Time (landing)
    pub points: Vec<State>,
    /// Total horizantal distance traveled in meters (R)
    pub range: f64,
    /// Maximum height reached in meters (H)
    pub peak_height: f64,
    /// Total time in air in seconds (T)
    pub flight_time: f64,
}

pub fn rk4_step(params: &Params, state: State, dt: f64) -> State {
    let k_1 = params.derive(state);
    let k_2 = params.derive(state.scale_add(k_1, 0.5 * dt));
    let k_3 = params.derive(state.scale_add(k_2, 0.5 * dt));
    let k_4 = params.derive(state.scale_add(k_3, dt));

    state + (k_1 + (k_2 * 2.0) + (k_3 * 2.0) + k_4) * (dt / 6.0)
}

pub fn simulate_kick(params: &Params, speed_0: f64, angle: f64, dt: f64) -> TrajectoryResult {
    let rad = angle.to_radians();
    let initial_velocity = Velocity::new(speed_0 * rad.cos(), speed_0 * rad.sin());
    let mut current_state = State {
        velocity: initial_velocity,
        distance: Distance::default(),
    };

    let mut points = vec![current_state];
    let mut time = 0.0;
    let mut peak_height = 0.0;

    // Guard against infinite loops if exteme upward Magnus lift occurs
    let max_steps = 100_000;

    for _ in 0..max_steps {
        let next_state = rk4_step(params, current_state, dt);

        if next_state.distance.height > peak_height {
            peak_height = next_state.distance.height
        }

        time += dt;

        // Check if the ball crossed the ground (y <= 0) after the launch
        if time > dt && next_state.distance.height <= 0.0 {
            // Linear interpolation fraction alpha in [0, 1] where height hits 0
            let dy = current_state.distance.height - next_state.distance.height;
            let alpha = if dy.abs() > 1e-12 {
                current_state.distance.height / dy
            } else {
                0.0
            };

            let new_velocity =
                current_state.velocity + (next_state.velocity - current_state.velocity) * alpha;
            let new_distance = Distance::new(
                current_state.distance.horizontal
                    + (next_state.distance.horizontal - current_state.distance.horizontal) * alpha,
                0.0,
            );

            let landing = State {
                distance: new_distance,
                velocity: new_velocity,
            };

            let exact_flight_time = (time - dt) + alpha * dt;
            points.push(landing);

            return TrajectoryResult {
                points,
                range: landing.distance.horizontal,
                peak_height,
                flight_time: exact_flight_time,
            };
        }
        points.push(next_state);
        current_state = next_state;
    }

    TrajectoryResult {
        points,
        range: current_state.distance.horizontal,
        peak_height,
        flight_time: time,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_within(actual: f64, expected: f64, tol: f64, label: &str) {
        assert!(
            (actual - expected).abs() <= tol,
            "{label}: expected {expected} ± {tol}, got {actual}"
        );
    }

    #[test]
    fn vacuum_parabola_matches_exact_kinematics() {
        // When c = 0 and beta = 0, RK4 should match analytical projectile motion
        let params = Params::new(9.81, 0.0, 0.0);
        let v0 = 26.0;
        let angle = 25.0_f64;
        let rad = angle.to_radians();

        let expected_time = (2.0 * v0 * rad.sin()) / 9.81;
        let expected_range = v0 * rad.cos() * expected_time;
        let expected_peak = (v0 * rad.sin()).powi(2) / (2.0 * 9.81);

        let res = simulate_kick(&params, v0, angle, 0.001);

        assert_within(res.range, expected_range, 1e-4, "Vacuum Range");
        assert_within(res.peak_height, expected_peak, 1e-4, "Vacuum Peak Height");
        assert_within(res.flight_time, expected_time, 1e-4, "Vacuum Flight Time");
    }

    #[test]
    fn reproduces_paper_table_1() {
        // Table 1: v0 = 26 m/s, theta0 = 25 deg, g = 9.81, c = 0.01354
        let cases = [
            // (spin, expected_range, expected_peak_height, expected_flight_time)
            (0.0, 36.33, 5.00, 2.01),   // No spin
            (0.25, 50.00, 8.50, 3.30),  // Moderate backspin
            (0.45, 57.63, 13.64, 4.69), // Strong backspin
            (-0.25, 26.89, 3.40, 1.35), // Moderate topspin
        ];

        for (spin, exp_r, exp_h, exp_t) in cases {
            let params = Params::new(9.81, 0.01354, spin);
            let res = simulate_kick(&params, 26.0, 25.0, 0.001);

            assert_within(res.range, exp_r, 0.02, &format!("spin={spin} Range"));
            assert_within(
                res.peak_height,
                exp_h,
                0.02,
                &format!("spin={spin} Peak Height"),
            );
            assert_within(
                res.flight_time,
                exp_t,
                0.02,
                &format!("spin={spin} Flight Time"),
            );
        }
    }
}
