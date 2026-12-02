use crate::{distance::Distance, params::Params, state::State, velocity::Velocity};

/// Complete output of a simulated projectile launch from t = 0 until ground impact (y = 0).
/// Powers the physical trajectory plot (Figure 4) and summary metrics (Table 1).
#[derive(Debug, serde::Serialize, serde::Deserialize)]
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

/// Simulates a projectile kick launched from point `(0, 0)` as a initial speed (`speed_0`) (m/s)
/// at an `angle` (deg). Keeps going till ball hits ground level (`height <= 0`).
///
/// Each loop advances the state by `dt` seconds, tracks peak height and
/// uses linear interpolation on the final step so `range` and `flight_time` hit `height = 0` cleanly.
pub fn simulate_kick(params: &Params, speed_0: f64, angle: f64, dt: f64) -> TrajectoryResult {
    let rad = angle.to_radians();
    let initial_velocity = Velocity::new(speed_0 * rad.cos(), speed_0 * rad.sin());
    let mut current_state = State::with_velocity(initial_velocity);

    let mut points = vec![current_state];
    let mut time = 0.0;
    let mut peak_height = 0.0;

    // Guard against infinite loops if exteme upward Magnus lift occurs
    let max_steps = 100_000;

    for _ in 0..max_steps {
        let next_state = current_state.step(params, dt);

        if next_state.distance.height > peak_height {
            peak_height = next_state.distance.height
        }

        time += dt;

        // Detect ground impact after the initial launch step (skipping t = 0 where height == 0)
        if time > dt && next_state.distance.height <= 0.0 {
            // Find exact fraction alpha in [0, 1] along this step where height crosses 0.0
            let dy = current_state.distance.height - next_state.distance.height;
            let alpha = if dy.abs() > 1e-12 {
                current_state.distance.height / dy
            } else {
                0.0
            };

            let new_velocity =
                current_state.velocity + (next_state.velocity - current_state.velocity) * alpha;
            let new_distance = Distance::with_horizontal(
                current_state.distance.horizontal
                    + (next_state.distance.horizontal - current_state.distance.horizontal) * alpha,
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
/// Integrates a velocity trajectory for a fixed `duration` (in seconds) without stopping at ground impact.
///
/// In the velocity phase portrait (Figure 3), a real kick only samples the first few seconds before
/// landing. Continuing the integration shows the full trajectory approaching or spiraling into `(vx*, vy*)`.
pub fn simulate_phase_curve(
    params: &Params,
    initial_velocity: Velocity,
    duration: f64,
    dt: f64,
) -> Vec<Velocity> {
    let steps = (duration / dt).ceil() as usize;
    let mut curve = Vec::with_capacity(steps + 1);

    let mut current_state = State::with_velocity(initial_velocity);
    for _ in 0..steps {
        curve.push(current_state.velocity);
        current_state = current_state.step(params, dt);
    }

    curve
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: f64 = 9.81;
    const RHO: f64 = 1.225;
    const CD: f64 = 0.25;
    const RADIUS: f64 = 0.11;
    const MASS: f64 = 0.43;

    fn assert_within(actual: f64, expected: f64, tol: f64, label: &str) {
        assert!(
            (actual - expected).abs() <= tol,
            "{label}: expected {expected} ± {tol}, got {actual}"
        );
    }

    #[test]
    fn vacuum_parabola_matches_exact_kinematics() {
        // Zero air density => c = 0 and beta = 0
        let params = Params::new(G, 0.0, CD, RADIUS, MASS, 0.0);
        let v0 = 26.0;
        let angle = 25.0_f64;
        let rad = angle.to_radians();

        let expected_time = (2.0 * v0 * rad.sin()) / G;
        let expected_range = v0 * rad.cos() * expected_time;
        let expected_peak = (v0 * rad.sin()).powi(2) / (2.0 * G);

        let res = simulate_kick(&params, v0, angle, 0.001);

        assert_within(res.range, expected_range, 1e-4, "Vacuum Range");
        assert_within(res.peak_height, expected_peak, 1e-4, "Vacuum Peak Height");
        assert_within(res.flight_time, expected_time, 1e-4, "Vacuum Flight Time");
    }

    #[test]
    fn reproduces_paper_table_1() {
        let s = Params::compute_spin(RHO, RADIUS, MASS);
        let cases = [
            // (target_beta, expected_range, expected_peak_height, expected_flight_time)
            (0.0, 36.33, 5.00, 2.01),   // No spin
            (0.25, 50.00, 8.50, 3.30),  // Moderate backspin (~6.7 rev/s)
            (0.45, 57.63, 13.64, 4.69), // Strong backspin (~12.0 rev/s)
            (-0.25, 26.89, 3.40, 1.35), // Moderate topspin (~-6.7 rev/s)
        ];

        for (target_beta, exp_r, exp_h, exp_t) in cases {
            let rev_per_sec = target_beta / (2.0 * std::f64::consts::PI * s);
            let params = Params::new(G, RHO, CD, RADIUS, MASS, rev_per_sec);
            let res = simulate_kick(&params, 26.0, 25.0, 0.001);

            assert_within(res.range, exp_r, 0.02, &format!("beta={target_beta} Range"));
            assert_within(
                res.peak_height,
                exp_h,
                0.02,
                &format!("beta={target_beta} Peak Height"),
            );
            assert_within(
                res.flight_time,
                exp_t,
                0.02,
                &format!("beta={target_beta} Flight Time"),
            );
        }
    }
}
