use serde::Serialize;

#[derive(Serialize)]
pub struct TrajectoryResult {
    pub t: Vec<f64>,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
}

#[derive(Serialize)]
pub struct EquilibriumPoint {
    pub vz_star: f64,
    pub vy_star: f64,
}

#[derive(Serialize)]
pub struct FlowArrow {
    pub vz: f64,
    pub vy: f64,
    pub dvz: f64,
    pub dvy: f64,
    pub mag: f64,
}

#[derive(Serialize)]
pub struct PhaseFieldResult {
    pub arrows: Vec<FlowArrow>,
    pub streamlines: Vec<Vec<[f64; 2]>>,
    pub eq_no_spin: EquilibriumPoint,
    pub eq_spin: EquilibriumPoint,
}
