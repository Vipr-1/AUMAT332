use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

use crate::{
    integrator::{simulate_kick, simulate_phase_curve},
    params::Params,
    stability::{StabilityAnalysis, equilibrium_branch},
    vector_field::velocity_vector_field,
    velocity::Velocity,
};

mod distance;
mod eigen;
mod integrator;
mod params;
mod stability;
mod state;
mod vector_field;
mod velocity;

/// Input configuration passed from Svelte sliders into Wasm functions.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SimInput {
    pub gravity: f64,
    pub air_density: f64,
    pub drag_coeff: f64,
    pub radius: f64,
    pub mass: f64,
    pub rev_per_sec: f64,
}

impl From<SimInput> for Params {
    fn from(input: SimInput) -> Self {
        Params::new(
            input.gravity,
            input.air_density,
            input.drag_coeff,
            input.radius,
            input.mass,
            input.rev_per_sec,
        )
    }
}

// ----------------------- 1. Individual Physical Parameter Calculators -----------------------

/// Computes quadratic drag parameter c = (rho * C_D * pi * r^2) / (2 * M) in m^-1
#[wasm_bindgen]
pub fn calc_drag(air_density: f64, drag_coeff: f64, radius: f64, mass: f64) -> f64 {
    Params::compute_drag(air_density, drag_coeff, radius, mass)
}

/// Computes spin coefficient s = (rho * pi * r^3) / (2 * M)
#[wasm_bindgen]
pub fn calc_spin_coeff(air_density: f64, radius: f64, mass: f64) -> f64 {
    Params::compute_spin(air_density, radius, mass)
}

/// Converts spin rate n (rev/s) to Magnus parameter beta = 2 * pi * s * n in s^-1
#[wasm_bindgen]
pub fn calc_beta(spin_coeff: f64, rev_per_sec: f64) -> f64 {
    Params::beta_from_rps(spin_coeff, rev_per_sec)
}

// -------------------- 2. Stability & Bifurcation Analysis (Sections 3–5) --------------------

/// Returns equilibrium (vx*, vy*), critical spin beta_c, Jacobian J_*,
/// eigenvalues lambda_±, and StabilityKind (StableNode / DegenerateNode / AttractingSpiral)
#[wasm_bindgen]
pub fn calc_stability(input: JsValue) -> Result<JsValue, JsValue> {
    let cfg: SimInput = serde_wasm_bindgen::from_value(input)?;
    let params = Params::from(cfg);
    let analysis = StabilityAnalysis::analyze_stability(params.drag, params.spin, params.gravity);
    Ok(serde_wasm_bindgen::to_value(&analysis)?)
}

/// Generates (beta, vx*, vy*, kind) points across [min_spin, max_spin] for Figure 2's branch plot
#[wasm_bindgen]
pub fn calc_equilibrium_branch(
    drag: f64,
    gravity: f64,
    min_spin: f64,
    max_spin: f64,
    samples: usize,
) -> Result<JsValue, JsValue> {
    let branch = equilibrium_branch(drag, gravity, min_spin, max_spin, samples);
    Ok(serde_wasm_bindgen::to_value(&branch)?)
}

// ----------- 3. Numerical Trajectories & Vector Field (Figures 1, 3, 4 & Table 1) -----------

/// Simulates a kick from (0, 0) until ground impact (y = 0) using RK4
#[wasm_bindgen]
pub fn calc_kick_trajectory(
    input: JsValue,
    speed_0: f64,
    angle_deg: f64,
    dt: f64,
) -> Result<JsValue, JsValue> {
    let cfg: SimInput = serde_wasm_bindgen::from_value(input)?;
    let params = Params::from(cfg);
    let result = simulate_kick(&params, speed_0, angle_deg, dt);
    Ok(serde_wasm_bindgen::to_value(&result)?)
}

/// Simulates the extended velocity curve for `duration` seconds without stopping at y = 0
#[wasm_bindgen]
pub fn calc_phase_curve(
    input: JsValue,
    speed_0: f64,
    angle_deg: f64,
    duration: f64,
    dt: f64,
) -> Result<JsValue, JsValue> {
    let cfg: SimInput = serde_wasm_bindgen::from_value(input)?;
    let params = Params::from(cfg);
    let rad = angle_deg.to_radians();
    let v0 = Velocity::new(speed_0 * rad.cos(), speed_0 * rad.sin());
    let curve = simulate_phase_curve(&params, v0, duration, dt);
    Ok(serde_wasm_bindgen::to_value(&curve)?)
}

/// Evaluates the 2D velocity vector field grid for phase portrait arrows
#[wasm_bindgen]
pub fn calc_vector_field(
    input: JsValue,
    vx_min: f64,
    vx_max: f64,
    vy_min: f64,
    vy_max: f64,
    columns: usize,
    rows: usize,
) -> Result<JsValue, JsValue> {
    let cfg: SimInput = serde_wasm_bindgen::from_value(input)?;
    let params = Params::from(cfg);
    let field = velocity_vector_field(&params, (vx_min, vx_max), (vy_min, vy_max), columns, rows);
    Ok(serde_wasm_bindgen::to_value(&field)?)
}
