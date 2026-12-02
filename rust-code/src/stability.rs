use crate::{eigen::Eigenvalue, velocity::Velocity};

/// Qualitative geometry of trajectories approaching the terminal velocity equilibrium
/// in the 2D velocity phase plane, determined by the discriminant D = (cV)^2 - 4*β^2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

pub struct StabilityAnalysis {
    /// Terminal velocity fixed point `(p, q) = (vx*, vy*)` in m/s
    /// where dvx/dt = 0 and dvy/dt = 0
    pub equilibrium: Velocity,

    /// Equilibrium speed magnitude V = sqrt(v_x*^2 + v_y*^2) in m/s
    pub equilibrium_speed: f64,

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

    /// The two eigenvalues `lambda_+` and `lambda_-` of the jacobian matrix (Equation 6).
    ///
    /// λ_{+-} = (-3cV [+/-]  sqrt(c^2 * V^2 - 4*β^2)) / 2
    pub eigenvalues: [Eigenvalue; 2],
}

/// One point along the equilibrium curve `(vx*(beta), vy*(beta))` as spin varies (Figure 2).
#[derive(Debug, Clone, Copy)]
pub struct EquilibriumBranchPoint {
    pub spin: f64,
    pub equilibrium: Velocity,
    pub kind: StabilityKind,
}
