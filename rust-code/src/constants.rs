use std::f64::consts::PI;

pub const GRAVITY: f64 = 9.81;
pub const RHO: f64 = 1.225;
pub const MASS: f64 = 0.01128;
pub const DIAMETER: f64 = 0.007925;
pub const RADIUS: f64 = DIAMETER / 2.0;
pub const AREA: f64 = PI * RADIUS * RADIUS;
pub const MUZZLE_VELOCITY: f64 = 743.7;
pub const DRAG_COEFF: f64 = 0.30;

pub const DRAG_CONST: f64 = RHO * DRAG_COEFF * AREA / (2.0 * MASS);
pub const K_MAGNUS: f64 = RHO * AREA * RADIUS;

pub const I_AXIAL: f64 = 6.5e-8;
pub const I_TRANS: f64 = 7.5e-7;
pub const CD_YAW: f64 = 3.5;
pub const CL_ALPHA: f64 = 2.0;
pub const CM_ALPHA: f64 = 2.5;
pub const CM_Q: f64 = 10.0;
