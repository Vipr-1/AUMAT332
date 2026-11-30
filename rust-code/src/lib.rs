/// Code created with the help of Gemini Hydrogen
/// This is the simulation code translated from python script, used to aid the webapp
mod constants;
mod dynamics;
mod math;
mod solver;
mod types;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn spin_rate(v0: f64, twist_in: f64) -> f64 {
    dynamics::calc_spin_rate(v0, twist_in)
}

#[wasm_bindgen]
pub fn simulate_6dof(
    twist_in: f64,
    hand: f64,
    elev_deg: f64,
    wind_z: f64,
    dt: f64,
    x_max: f64,
) -> Result<JsValue, JsValue> {
    let res = solver::integrate_6dof(twist_in, hand, elev_deg, wind_z, dt, x_max);
    serde_wasm_bindgen::to_value(&res).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn transverse_equilibrium(twist_in: f64, hand: f64, wind_z: f64) -> Result<JsValue, JsValue> {
    let eq = solver::solve_equilibrium(twist_in, hand, wind_z);
    serde_wasm_bindgen::to_value(&eq).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn compute_transverse_field(twist_in: f64, hand: f64, wind_z: f64) -> Result<JsValue, JsValue> {
    let field = solver::build_transverse_field(twist_in, hand, wind_z);
    serde_wasm_bindgen::to_value(&field).map_err(|e| JsValue::from_str(&e.to_string()))
}
