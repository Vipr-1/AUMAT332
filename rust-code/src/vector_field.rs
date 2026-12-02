use crate::{params::Params, state::State, velocity::Velocity};

#[derive(Debug, Clone, Default, Copy, serde::Serialize, serde::Deserialize)]
/// A single grid point in the 2D velocity phase plane paired with its instantaneous acceleration vector.
/// Used to render the background direction arrows in Figures 1 and 3.
pub struct VectorFieldSample {
    pub velocity: Velocity,
    pub derivative: Velocity,
}

/// Evaluates the autonomous velocity vector field `(dvx/dt, dvy/dt)` across a uniform
/// `columns x rows` grid spanning `vx_range` and `vy_range` (Figures 1 & 3).
pub fn velocity_vector_field(
    params: &Params,
    vx_range: (f64, f64),
    vy_range: (f64, f64),
    columns: usize,
    rows: usize,
) -> Vec<VectorFieldSample> {
    let columns = columns.max(2);
    let rows = rows.max(2);

    let dx = (vx_range.1 - vx_range.0) / ((columns - 1) as f64);
    let dy = (vy_range.1 - vy_range.0) / ((rows - 1) as f64);

    let mut samples = Vec::with_capacity(columns * rows);

    for row in 0..rows {
        let velocity_y = vy_range.0 + (row as f64) * dy;
        for column in 0..columns {
            let velocity_x = vx_range.0 + (column as f64) * dx;
            let velocity = Velocity::new(velocity_x, velocity_y);

            let state = State {
                velocity,
                distance: Default::default(),
            };

            let derivative = params.derive(state).velocity;

            let new_sample = VectorFieldSample {
                velocity,
                derivative,
            };

            samples.push(new_sample);
        }
    }

    samples
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-10;
    const G: f64 = 9.81;
    const RHO: f64 = 1.225;
    const CD: f64 = 0.25;
    const RADIUS: f64 = 0.11;
    const MASS: f64 = 0.43;

    fn assert_close(a: f64, b: f64) {
        assert!((a - b).abs() < EPS, "expected {b}, got {a}");
    }

    #[test]
    fn grid_dimensions_and_corner_coordinates() {
        let params = Params::new(G, RHO, CD, RADIUS, MASS, 0.0);
        let samples = velocity_vector_field(&params, (-10.0, 30.0), (-30.0, 20.0), 5, 6);

        // Total samples = columns * rows = 30
        assert_eq!(samples.len(), 30);

        // First element is bottom-left corner: (vx_min, vy_min)
        assert_close(samples.first().unwrap().velocity.horizontal, -10.0);
        assert_close(samples.first().unwrap().velocity.vertical, -30.0);

        // Last element is top-right corner: (vx_max, vy_max)
        assert_close(samples.last().unwrap().velocity.horizontal, 30.0);
        assert_close(samples.last().unwrap().velocity.vertical, 20.0);
    }

    #[test]
    fn clamps_columns_and_rows_below_two() {
        let params = Params::new(G, RHO, CD, RADIUS, MASS, 0.0);
        // Passing 0 or 1 should clamp to a 2x2 grid (4 corner samples) without dividing by zero
        let samples = velocity_vector_field(&params, (0.0, 10.0), (-20.0, 0.0), 1, 0);

        assert_eq!(samples.len(), 4);
        assert_close(samples[0].velocity.horizontal, 0.0);
        assert_close(samples[0].velocity.vertical, -20.0);
        assert_close(samples[3].velocity.horizontal, 10.0);
        assert_close(samples[3].velocity.vertical, 0.0);
    }

    #[test]
    fn grid_sample_at_20_0_matches_paper_arrow() {
        // Grid spanning [-10, 30] x [-30, 20] with 5 cols (step 10) and 6 rows (step 10)
        // hits (20, 0) at row = 3 (vy = 0), col = 3 (vx = 20) -> index 3 * 5 + 3 = 18
        let params = Params::new(G, RHO, CD, RADIUS, MASS, 0.0);
        let samples = velocity_vector_field(&params, (-10.0, 30.0), (-30.0, 20.0), 5, 6);
        let sample = samples[18];

        assert_close(sample.velocity.horizontal, 20.0);
        assert_close(sample.velocity.vertical, 0.0);
        assert_close(sample.derivative.horizontal, -400.0 * params.drag);
        assert_close(sample.derivative.vertical, -G);
    }

    #[test]
    fn rest_point_arrow_points_straight_down_with_gravity() {
        // At (0, 0), speed v = 0, so drag and Magnus are both 0 -> derivative is (0, -g)
        let params = Params::new(G, RHO, CD, RADIUS, MASS, 6.7);
        let samples = velocity_vector_field(&params, (-10.0, 10.0), (-10.0, 10.0), 3, 3);
        // Center of 3x3 grid is index 4: (0, 0)
        let origin = samples[4];

        assert_close(origin.velocity.horizontal, 0.0);
        assert_close(origin.velocity.vertical, 0.0);
        assert_close(origin.derivative.horizontal, 0.0);
        assert_close(origin.derivative.vertical, -G);
    }
}
