use std::f64::consts::PI;

use crate::constants::*;
use crate::math::{cross, dot, norm};

pub fn calc_spin_rate(v0: f64, twist_in: f64) -> f64 {
    if !twist_in.is_finite() || twist_in <= 0.0 {
        return 0.0;
    }
    let twist_m = twist_in * 0.0254;
    2.0 * PI * v0 / twist_m
}

pub fn derivatives_6dof(state: &[f64; 12], wind: [f64; 3]) -> [f64; 12] {
    let v = [state[3], state[4], state[5]];
    let mut u = [state[6], state[7], state[8]];
    let u_len = norm(u).max(1e-12);
    u = [u[0] / u_len, u[1] / u_len, u[2] / u_len];
    let l = [state[9], state[10], state[11]];

    let v_rel = [v[0] - wind[0], v[1] - wind[1], v[2] - wind[2]];
    let speed = norm(v_rel);
    let safe_speed = speed.max(1e-9);
    let v_hat = [
        v_rel[0] / safe_speed,
        v_rel[1] / safe_speed,
        v_rel[2] / safe_speed,
    ];

    let cos_a = dot(u, v_hat).clamp(-1.0, 1.0);
    let sin2_a = (1.0 - cos_a * cos_a).max(0.0);

    let l_par = dot(l, u);
    let l_perp = [
        l[0] - l_par * u[0],
        l[1] - l_par * u[1],
        l[2] - l_par * u[2],
    ];
    let omega = [
        (l_par / I_AXIAL) * u[0] + (l_perp[0] / I_TRANS),
        (l_par / I_AXIAL) * u[1] + (l_perp[1] / I_TRANS),
        (l_par / I_AXIAL) * u[2] + (l_perp[2] / I_TRANS),
    ];
    let omega_perp = [
        l_perp[0] / I_TRANS,
        l_perp[1] / I_TRANS,
        l_perp[2] / I_TRANS,
    ];

    let cd_eff = DRAG_COEFF + CD_YAW * sin2_a;
    let drag_scale = -(RHO * cd_eff * AREA / (2.0 * MASS)) * speed;
    let a_drag = [
        drag_scale * v_rel[0],
        drag_scale * v_rel[1],
        drag_scale * v_rel[2],
    ];

    let u_perp = [
        u[0] - cos_a * v_hat[0],
        u[1] - cos_a * v_hat[1],
        u[2] - cos_a * v_hat[2],
    ];
    let lift_scale = (RHO * CL_ALPHA * AREA / (2.0 * MASS)) * speed * speed * cos_a;
    let a_lift = [
        lift_scale * u_perp[0],
        lift_scale * u_perp[1],
        lift_scale * u_perp[2],
    ];

    let mag_cross = cross(omega, v_rel);
    let a_magnus = [
        K_MAGNUS * mag_cross[0],
        K_MAGNUS * mag_cross[1],
        K_MAGNUS * mag_cross[2],
    ];

    let dv_dt = [
        a_drag[0] + a_lift[0] + a_magnus[0],
        -GRAVITY + a_drag[1] + a_lift[1] + a_magnus[1],
        a_drag[2] + a_lift[2] + a_magnus[2],
    ];

    let l_cross_u = cross(l, u);
    let du_dt = [
        l_cross_u[0] / I_TRANS,
        l_cross_u[1] / I_TRANS,
        l_cross_u[2] / I_TRANS,
    ];

    let v_cross_u = cross(v_hat, u);
    let overturn_scale = 0.5 * RHO * speed * speed * AREA * DIAMETER * CM_ALPHA;
    let damp_scale = -0.5 * RHO * speed * AREA * DIAMETER * DIAMETER * CM_Q;

    let dl_dt = [
        overturn_scale * v_cross_u[0] + damp_scale * omega_perp[0],
        overturn_scale * v_cross_u[1] + damp_scale * omega_perp[1],
        overturn_scale * v_cross_u[2] + damp_scale * omega_perp[2],
    ];

    [
        v[0], v[1], v[2], dv_dt[0], dv_dt[1], dv_dt[2], du_dt[0], du_dt[1], du_dt[2], dl_dt[0],
        dl_dt[1], dl_dt[2],
    ]
}

pub fn eval_transverse_flow(vz: f64, vy: f64, beta: f64, wind_z: f64) -> (f64, f64) {
    let vz_rel = vz - wind_z;
    let v_rel = vz_rel.hypot(vy);
    let dvz = -DRAG_CONST * v_rel * vz_rel + beta * vy;
    let dvy = -GRAVITY - DRAG_CONST * v_rel * vy - beta * vz_rel;
    (dvz, dvy)
}
