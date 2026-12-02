use crate::{eigen::Eigenvalue, velocity::Velocity};

/// Qualitative geometry of trajectories approaching the terminal velocity equilibrium
/// in the 2D velocity phase plane, determined by the discriminant D = (cV)^2 - 4*β^2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StabilityKind {
    /// 2 distinct negative real eigenvalues (|β| < βc, when D > 0)
    /// Nearby velocities glide directly into the equilibrium without swirling (Figure 1).
    StableNode,

    /// Repeated negative real eigenvalue right at the threshold (|β| == βc, when D == 0).
    /// Tangent transition point with a single independent eigenvector (Section 5).
    DegenerateNode,

    /// Complex conjugate eigenvalues with negative real part (|β| > βc, D < 0).
    /// Nearby velocities spiral inward toward the equilibrium (Figure 3, right).
    AttractingSpiral,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct StabilityAnalysis {
    /// Terminal velocity fixed point `(p, q) = (vx*, vy*)` in m/s
    /// where dvx/dt = 0 and dvy/dt = 0
    pub equilibrium: Velocity,

    /// Critical spin magnitude `βc = sqrt((c * g) / (2 * sqrt(5)))` in s^-1
    /// where the approach transitions between a node and a spiral (Section 5)
    pub critical_spin: f64,

    /// Qualitative classification fo the equilibrium
    /// `StableNode`, `DegenerateNode`, or `AttractingSpiral`
    pub kind: StabilityKind,

    /// 2x2 jacobian matrix evaluated at `(p, q)` in `(vx, vy)` coordinates.
    ///
    /// (Equation 5)
    /// ```
    /// [-c * (V + p^2 / V)] [-c * p * q / V - β]
    /// [-c * p * q / V + β] [-c * (V + q^2 / V)]
    /// ```
    pub jacobian: [[f64; 2]; 2],

    /// The two eigenvalues `λ+` and `λ-` of the jacobian matrix (Equation 6).
    ///
    /// λ± = (-3cV [+/-]  sqrt(c^2 * V^2 - 4*β^2)) / 2
    pub eigenvalues: [Eigenvalue; 2],
}

impl StabilityAnalysis {
    /// Evaluates the equilibrium, 2x2 Jacobian, eigenvalues `λ±`, and `StabilityKind`
    /// for the current parameter set `(gravity, drag, spin)`.
    ///
    /// `spin` is β |
    /// `drag` is c |
    /// `gravity` is g
    pub fn analyze_stability(drag: f64, spin: f64, gravity: f64) -> Self {
        // calculate the equilibrium speed
        let equilibrium = compute_equilibrium(drag, spin, gravity);

        // Get the jacobian
        let jacobian = get_jacobian(drag, spin, equilibrium);
        let (kind, eigenvalues) = compute_eigenvalues(drag, spin, equilibrium);
        let critical_spin = critical_spin(drag, gravity);

        Self {
            equilibrium,
            critical_spin,
            kind,
            jacobian,
            eigenvalues,
        }
    }
}

/// Best Explained using Equation 4
/// Computes the analytical terminal velocity equilibrium `(vx*, vy*)` in m/s (Section 4).
///
/// Solves `0 = -c*V*v_x* - β*v_y*` and `0 = -g - c*V*v_y* + β*v_x*` by finding
/// the unique positive root `x = V^2` of `(c^2 * x^2) + (β^2 * x) - g^2 = 0`.
///
/// `spin` is β |
/// `drag` is c |
/// `gravity` is g
fn compute_equilibrium(drag: f64, spin: f64, gravity: f64) -> Velocity {
    // In a vacuum (so c = 0), gravity accelerates downward forever with no finite equilibrium
    if drag <= 1e-12 {
        return Velocity::with_vertical(f64::NEG_INFINITY);
    }

    // Spin-free case (Section 3): v* = (0, -sqrt(g / c))
    if spin.abs() < 1e-12 {
        return Velocity::with_vertical(-(gravity / drag).sqrt());
    }

    // using the formula 4,
    // you get g^2 = (c^2 * (V^2)^2) + (β^2 * (V^2))
    // place x as V^2
    // (c^2 * x^2) + (β^2 * x) - g^2 = 0
    // x = ( -β^2 [+/-] sqrt((β^2)^2) + 4 * c^2 * g^2) ) / 2 * c^2

    let squared_value = spin.powi(2).powi(2) + 4.0 * drag.powi(2) * gravity.powi(2);
    let denominator = 2.0 * drag.powi(2);

    let x_positive = (-(spin.powi(2)) + squared_value.sqrt()) / denominator;
    let v_value = x_positive.sqrt();

    let a = drag * v_value;

    // a^2 + β^2
    let denom = a.powi(2) + spin.powi(2);

    // v_x = β * g / a^2 + β^2
    let horizontal = spin * gravity / denom;
    // v_y = a * g / a^2 + β^2
    let vertical = -(a * gravity) / denom;

    Velocity::new(horizontal, vertical)
}

/// (Section 5)
/// Computes the exact analytical critical spin threshold
///
/// `βc = sqrt((c * g) / (2 * sqrt(5)))`
/// where `D = (cV)^2 - 4*β^2 = 0`
fn critical_spin(drag: f64, gravity: f64) -> f64 {
    ((drag * gravity) / (2.0 * 5f64.sqrt())).sqrt()
}
/// Get the jacobian
/// `spin` is β |
/// `drag` is c |
/// `equilibrium` is V
fn get_jacobian(drag: f64, spin: f64, equilibrium: Velocity) -> [[f64; 2]; 2] {
    let velocity_x = equilibrium.horizontal; // p
    let velocity_y = equilibrium.vertical; // q
    let eq_speed = equilibrium.speed(); // V

    match (eq_speed.is_finite(), eq_speed > 1e-12) {
        // [-c * (V + p^2 / V)] [(-c * p * q / V) - β]
        // [-c * p * q / V + β] [-c * (V + q^2 / V)]
        (true, true) => {
            let top = [
                -drag * (eq_speed + velocity_x.powi(2) / eq_speed),
                (-drag * velocity_x * velocity_y / eq_speed) - spin,
            ];
            let bottom = [
                -(drag * velocity_x * velocity_y / eq_speed) + spin,
                -drag * (eq_speed + (velocity_y.powi(2) / eq_speed)),
            ];
            [top, bottom]
        }
        // [0 -β]
        // [β  0]
        _ => [[0.0, -spin], [spin, 0.0]],
    }
}

/// Equation (6): λ± = (-3*c*V ± sqrt((c*V)^2 - 4*β^2)) / 2
///
/// `spin` is β |
/// `drag` is c |
/// `equilibrium` is V
fn compute_eigenvalues(
    drag: f64,
    spin: f64,
    equilibrium: Velocity,
) -> (StabilityKind, [Eigenvalue; 2]) {
    let eq_speed = equilibrium.speed();
    let squared_value = (drag * eq_speed).powi(2) - (4.0 * spin.powi(2));

    let real_part = -3.0 * drag * eq_speed / 2.0;
    if squared_value.abs() < 1e-12 {
        let kind = StabilityKind::DegenerateNode;
        let eigen_1 = Eigenvalue::only_real(real_part);
        (kind, [eigen_1, eigen_1])
    } else if squared_value > 0.0 {
        let half_sqrt = squared_value.sqrt() / 2.0;

        let kind = StabilityKind::StableNode;
        let eigen_1 = Eigenvalue::only_real(real_part + half_sqrt);
        let eigen_2 = Eigenvalue::only_real(real_part - half_sqrt);
        (kind, [eigen_1, eigen_2])
    } else {
        let imaginary_part_halved_sqrt = (-squared_value).sqrt() / 2.0;

        let kind = StabilityKind::AttractingSpiral;
        // ba
        let eigen_1 = Eigenvalue::new(real_part, imaginary_part_halved_sqrt);
        let eigen_2 = Eigenvalue::new(real_part, -imaginary_part_halved_sqrt);
        (kind, [eigen_1, eigen_2])
    }
}

/// One point along the equilibrium curve `(vx*(beta), vy*(beta))` as spin varies (Figure 2).
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct EquilibriumBranchPoint {
    pub spin: f64,
    pub equilibrium: Velocity,
    pub kind: StabilityKind,
}

/// Samples the equilibrium velocity `(vx*, vy*)` across `samples` evenly spaced values
/// of `beta` in `[min_spin, max_spin]` while holding `gravity` and `drag` fixed (Figure 2).
pub fn equilibrium_branch(
    drag: f64,
    gravity: f64,
    min_spin: f64,
    max_spin: f64,
    samples: usize,
) -> Vec<EquilibriumBranchPoint> {
    let count = samples.max(2);
    let step = (max_spin - min_spin) / ((count - 1) as f64);

    (0..count)
        .map(|i| {
            let spin = min_spin + (i as f64) * step;
            let analysis = StabilityAnalysis::analyze_stability(drag, spin, gravity);
            EquilibriumBranchPoint {
                spin,
                equilibrium: analysis.equilibrium,
                kind: analysis.kind,
            }
        })
        .collect()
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

    fn assert_within(actual: f64, expected: f64, tol: f64, label: &str) {
        assert!(
            (actual - expected).abs() <= tol,
            "{label}: expected {expected} ± {tol}, got {actual}"
        );
    }

    #[test]
    fn test_compute_equilibrium_helper() {
        let params_no_spin = Params::new(G, RHO, CD, RADIUS, MASS, 0.0);
        let eq_no_spin = compute_equilibrium(params_no_spin.drag, params_no_spin.spin, G);
        assert_within(eq_no_spin.horizontal, 0.0, EPS, "vx* (beta=0)");
        assert_within(eq_no_spin.vertical, -26.917, 0.01, "vy* (beta=0)");

        // Figure 3: beta = 0.65 s^-1 -> v* ≈ (13.8, -4.2) m/s
        let s = Params::compute_spin(RHO, RADIUS, MASS);
        let rps = 0.65 / (2.0 * std::f64::consts::PI * s);
        let params_spin = Params::new(G, RHO, CD, RADIUS, MASS, rps);
        let eq_spin = compute_equilibrium(params_spin.drag, params_spin.spin, G);
        assert_within(eq_spin.horizontal, 13.8, 0.1, "vx* (beta=0.65)");
        assert_within(eq_spin.vertical, -4.2, 0.1, "vy* (beta=0.65)");

        // Vacuum (drag = 0): vertical velocity approaches -infinity
        let eq_vac = compute_equilibrium(0.0, 0.0, G);
        assert_within(eq_vac.horizontal, 0.0, EPS, "vx* (vacuum)");
        assert!(eq_vac.vertical.is_infinite() && eq_vac.vertical.is_sign_negative());
    }

    #[test]
    fn test_critical_spin_helper() {
        // Section 5: beta_c = sqrt(c * g / (2 * sqrt(5))) ≈ 0.172 s^-1
        let c = Params::compute_drag(RHO, CD, RADIUS, MASS);
        let beta_c = critical_spin(c, G);
        assert_within(beta_c, 0.172, 0.002, "critical_spin");
    }

    #[test]
    fn test_get_jacobian_helper() {
        let params = Params::new(G, RHO, CD, RADIUS, MASS, 8.0);
        let eq = compute_equilibrium(params.drag, params.spin, G);
        let v = eq.speed();
        let j = get_jacobian(params.drag, params.spin, eq);

        // Section 4 identities: tr(J_*) = -3*c*V and det(J_*) = 2*c^2*V^2 + beta^2
        let trace = j[0][0] + j[1][1];
        let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];

        assert_within(trace, -3.0 * params.drag * v, EPS, "tr(J_*)");
        assert_within(
            det,
            2.0 * params.drag.powi(2) * v.powi(2) + params.spin.powi(2),
            EPS,
            "det(J_*)",
        );

        // Spin-free diagonal Jacobian check (Equation 2): diag(-c*v_T, -2*c*v_T)
        let p_zero = Params::new(G, RHO, CD, RADIUS, MASS, 0.0);
        let eq_zero = compute_equilibrium(p_zero.drag, 0.0, G);
        let j_zero = get_jacobian(p_zero.drag, 0.0, eq_zero);
        let cv_t = p_zero.drag * eq_zero.speed();
        assert_within(j_zero[0][0], -cv_t, EPS, "J_0[0][0]");
        assert_within(j_zero[0][1], 0.0, EPS, "J_0[0][1]");
        assert_within(j_zero[1][0], 0.0, EPS, "J_0[1][0]");
        assert_within(j_zero[1][1], -2.0 * cv_t, EPS, "J_0[1][1]");
    }

    #[test]
    fn test_compute_eigenvalues_helper() {
        let c = Params::compute_drag(RHO, CD, RADIUS, MASS);
        let beta_c = critical_spin(c, G);

        // 1. Below beta_c -> StableNode (2 distinct real negative eigenvalues)
        let beta_low = 0.5 * beta_c;
        let eq_low = compute_equilibrium(c, beta_low, G);
        let (kind_low, eigs_low) = compute_eigenvalues(c, beta_low, eq_low);
        assert_eq!(kind_low, StabilityKind::StableNode);
        assert!(eigs_low[0].real < 0.0 && eigs_low[1].real < 0.0);
        assert_within(eigs_low[0].imaginary, 0.0, EPS, "low spin im_1");
        assert_within(eigs_low[1].imaginary, 0.0, EPS, "low spin im_2");

        // 2. Exactly at beta_c -> DegenerateNode (repeated real negative eigenvalue)
        let eq_crit = compute_equilibrium(c, beta_c, G);
        let (kind_crit, eigs_crit) = compute_eigenvalues(c, beta_c, eq_crit);
        assert_eq!(kind_crit, StabilityKind::DegenerateNode);
        assert_within(
            eigs_crit[0].real,
            eigs_crit[1].real,
            EPS,
            "degenerate repeated real",
        );
        assert_within(eigs_crit[0].imaginary, 0.0, EPS, "degenerate imaginary");

        // 3. Above beta_c -> AttractingSpiral (complex conjugate pair, Re < 0)
        let beta_high = 2.0 * beta_c;
        let eq_high = compute_equilibrium(c, beta_high, G);
        let (kind_high, eigs_high) = compute_eigenvalues(c, beta_high, eq_high);
        assert_eq!(kind_high, StabilityKind::AttractingSpiral);
        assert!(eigs_high[0].real < 0.0);
        assert_within(eigs_high[0].real, eigs_high[1].real, EPS, "conjugate real");
        assert_within(
            eigs_high[0].imaginary,
            -eigs_high[1].imaginary,
            EPS,
            "conjugate imaginary",
        );
        assert!(eigs_high[0].imaginary.abs() > 0.0);
    }

    #[test]
    fn test_analyze_stability_and_branch() {
        let c = Params::compute_drag(RHO, CD, RADIUS, MASS);
        let analysis = StabilityAnalysis::analyze_stability(c, 0.65, G);
        assert_eq!(analysis.kind, StabilityKind::AttractingSpiral);
        assert_within(analysis.equilibrium.horizontal, 13.8, 0.1, "analysis vx*");
        assert_within(analysis.equilibrium.vertical, -4.2, 0.1, "analysis vy*");

        // Figure 2 branch across [-0.65, 0.65]
        let branch = equilibrium_branch(c, G, -0.65, 0.65, 5);
        assert_eq!(branch.len(), 5);
        assert_eq!(branch[0].kind, StabilityKind::AttractingSpiral); // -0.65
        assert_eq!(branch[2].kind, StabilityKind::StableNode); //  0.00
        assert_eq!(branch[4].kind, StabilityKind::AttractingSpiral); // +0.65
        // Opposite spins produce symmetric vx* and identical vy*
        assert_within(
            branch[0].equilibrium.horizontal,
            -branch[4].equilibrium.horizontal,
            EPS,
            "symmetric vx*",
        );
        assert_within(
            branch[0].equilibrium.vertical,
            branch[4].equilibrium.vertical,
            EPS,
            "identical vy*",
        );
    }
}
