use crate::constants::*;
use crate::dynamics::{calc_spin_rate, derivatives_6dof, eval_transverse_flow};
use crate::math::norm;
use crate::types::{EquilibriumPoint, FlowArrow, PhaseFieldResult, TrajectoryResult};

pub fn integrate_6dof(
    twist_in: f64,
    hand: f64,
    elev_deg: f64,
    wind_z: f64,
    dt: f64,
    x_max: f64,
) -> TrajectoryResult {
    let elev = elev_deg.to_radians();
    let u0 = [elev.cos(), elev.sin(), 0.0];
    let v0 = [
        MUZZLE_VELOCITY * u0[0],
        MUZZLE_VELOCITY * u0[1],
        MUZZLE_VELOCITY * u0[2],
    ];
    let omega0 = hand * calc_spin_rate(MUZZLE_VELOCITY, twist_in);
    let l0 = [
        I_AXIAL * omega0 * u0[0],
        I_AXIAL * omega0 * u0[1],
        I_AXIAL * omega0 * u0[2],
    ];
    let wind = [0.0, 0.0, wind_z];

    let mut state = [
        0.0, 0.0, 0.0, v0[0], v0[1], v0[2], u0[0], u0[1], u0[2], l0[0], l0[1], l0[2],
    ];

    let mut res = TrajectoryResult {
        t: vec![0.0],
        x: vec![0.0],
        y: vec![0.0],
        z: vec![0.0],
    };

    let mut t = 0.0;
    let mut step = 0usize;
    while state[0] < x_max && state[1] > -5.0 && t < 5.0 {
        let k1 = derivatives_6dof(&state, wind);

        let mut s2 = [0.0; 12];
        for i in 0..12 {
            s2[i] = state[i] + 0.5 * dt * k1[i];
        }
        let k2 = derivatives_6dof(&s2, wind);

        let mut s3 = [0.0; 12];
        for i in 0..12 {
            s3[i] = state[i] + 0.5 * dt * k2[i];
        }
        let k3 = derivatives_6dof(&s3, wind);

        let mut s4 = [0.0; 12];
        for i in 0..12 {
            s4[i] = state[i] + dt * k3[i];
        }
        let k4 = derivatives_6dof(&s4, wind);

        for i in 0..12 {
            state[i] += (dt / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
        }

        let u_norm = norm([state[6], state[7], state[8]]).max(1e-12);
        state[6] /= u_norm;
        state[7] /= u_norm;
        state[8] /= u_norm;

        t += dt;
        step += 1;

        if step.is_multiple_of(5) {
            res.t.push(t);
            res.x.push(state[0]);
            res.y.push(state[1]);
            res.z.push(state[2]);
        }
    }

    res
}

pub fn solve_equilibrium_from_beta(beta: f64, wind_z: f64) -> EquilibriumPoint {
    let b2 = beta * beta;
    let c2 = DRAG_CONST * DRAG_CONST;
    let g2 = GRAVITY * GRAVITY;

    let z = (-b2 + (b2 * b2 + 4.0 * c2 * g2).sqrt()) / (2.0 * c2);
    let a = DRAG_CONST * z.sqrt();
    let denom = a * a + b2;

    EquilibriumPoint {
        vz_star: wind_z - (beta * GRAVITY) / denom,
        vy_star: -(a * GRAVITY) / denom,
    }
}

pub fn solve_equilibrium(twist_in: f64, hand: f64, wind_z: f64) -> EquilibriumPoint {
    let beta = hand * K_MAGNUS * calc_spin_rate(MUZZLE_VELOCITY, twist_in);
    solve_equilibrium_from_beta(beta, wind_z)
}

pub fn build_transverse_field(twist_in: f64, hand: f64, wind_z: f64) -> PhaseFieldResult {
    let beta = hand * K_MAGNUS * calc_spin_rate(MUZZLE_VELOCITY, twist_in);
    let (vz_min, vz_max) = (-100.0, 220.0);
    let (vy_min, vy_max) = (-160.0, 60.0);

    let (nx, ny) = (22, 16);
    let mut arrows = Vec::with_capacity(nx * ny);
    for ix in 0..nx {
        let vz = vz_min + (vz_max - vz_min) * (ix as f64) / ((nx - 1) as f64);
        for iy in 0..ny {
            let vy = vy_min + (vy_max - vy_min) * (iy as f64) / ((ny - 1) as f64);
            let (dvz, dvy) = eval_transverse_flow(vz, vy, beta, wind_z);
            arrows.push(FlowArrow {
                vz,
                vy,
                dvz,
                dvy,
                mag: dvz.hypot(dvy),
            });
        }
    }

    let seeds: &[[f64; 2]] = &[
        [-80.0, 45.0],
        [-20.0, 50.0],
        [50.0, 50.0],
        [130.0, 50.0],
        [200.0, 45.0],
        [-90.0, -20.0],
        [-90.0, -90.0],
        [-80.0, -145.0],
        [0.0, -150.0],
        [90.0, -150.0],
        [180.0, -145.0],
        [210.0, -80.0],
        [210.0, -15.0],
        [40.0, 10.0],
        [120.0, -30.0],
    ];

    let mut streamlines = Vec::with_capacity(seeds.len());
    let ds = 3.5;
    for &[mut vz, mut vy] in seeds {
        let mut line = vec![[vz, vy]];
        for _ in 0..90 {
            let (dvz1, dvy1) = eval_transverse_flow(vz, vy, beta, wind_z);
            let m1 = dvz1.hypot(dvy1);
            if m1 < 1e-3 {
                break;
            }

            let mid_vz = vz + 0.5 * ds * (dvz1 / m1);
            let mid_vy = vy + 0.5 * ds * (dvy1 / m1);
            let (dvz2, dvy2) = eval_transverse_flow(mid_vz, mid_vy, beta, wind_z);
            let m2 = dvz2.hypot(dvy2);
            if m2 < 1e-3 {
                break;
            }

            vz += ds * (dvz2 / m2);
            vy += ds * (dvy2 / m2);
            if vz < vz_min || vz > vz_max || vy < vy_min || vy > vy_max {
                break;
            }
            line.push([vz, vy]);
        }
        streamlines.push(line);
    }

    PhaseFieldResult {
        arrows,
        streamlines,
        eq_no_spin: solve_equilibrium_from_beta(0.0, wind_z),
        eq_spin: solve_equilibrium_from_beta(beta, wind_z),
    }
}
