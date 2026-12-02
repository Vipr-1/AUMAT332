import { getContext, setContext } from 'svelte';
import init, {
  calc_drag,
  calc_spin_coeff,
  calc_beta,
  calc_stability,
  calc_kick_trajectory,
  calc_phase_curve,
  calc_vector_field,
  calc_equilibrium_branch
} from './wasm/rust_code';
import {
  SPIN_CONFIGS,
  type EquilibriumBranchPoint,
  type SimTraj,
  type StabilityAnalysis,
  type TrajectoryResult,
  type VectorFieldSample,
  type Velocity
} from './types';

export class MagnusSimState {
  ready = $state(false);

  // --- Launch Parameters (Paper defaults: 26 m/s at 25 deg) ---
  speed0 = $state(26.0);
  angleDeg = $state(25.0);
  revPerSec = $state(6.68); // ~ +0.25 s^-1 moderate backspin

  // --- Physical & Environment Parameters (Regulation soccer ball defaults) ---
  airDensity = $state(1.225); // kg/m^3
  dragCoeff = $state(0.25);   // C_D
  radius = $state(0.11);      // m
  mass = $state(0.43);        // kg
  gravity = $state(9.81);     // m/s^2
  dt = $state(0.005);         // RK4 step size (s)

  // --- Live Calculated Constants (from Wasm) ---
  dragC = $derived(
    this.ready ? calc_drag(this.airDensity, this.dragCoeff, this.radius, this.mass) : 0.01354
  );

  spinS = $derived(
    this.ready ? calc_spin_coeff(this.airDensity, this.radius, this.mass) : 0.00596
  );

  beta = $derived(
    this.ready ? calc_beta(this.spinS, this.revPerSec) : 0.0
  );

  // Bundled payload matching Rust's `SimInput`
  simInput = $derived({
    gravity: this.gravity,
    air_density: this.airDensity,
    drag_coeff: this.dragCoeff,
    radius: this.radius,
    mass: this.mass,
    rev_per_sec: this.revPerSec
  });

  // --- Stability, Equilibrium & Jacobian (Sections 3–5) ---
  stability = $derived<StabilityAnalysis | null>(
    this.ready ? (calc_stability(this.simInput) as StabilityAnalysis) : null
  );

  criticalBeta = $derived(this.stability?.critical_spin ?? 0.172);
  stabilityKind = $derived(this.stability?.kind ?? 'StableNode');

  // --- Active Kick Trajectory (Figure 4 & Table 1) ---
  activeTraj = $derived<TrajectoryResult | null>(
    this.ready
      ? (calc_kick_trajectory(this.simInput, this.speed0, this.angleDeg, this.dt) as TrajectoryResult)
      : null
  );

  // --- Reference Comparison Trajectories (replaces RIFLE_CONFIGS map for Figure 4) ---
  trajs = $derived<SimTraj[]>(
    this.ready && this.spinS > 0
      ? SPIN_CONFIGS.map((cfg) => {
          const rps = cfg.targetBeta / (2.0 * Math.PI * this.spinS);
          return {
            cfg,
            data: calc_kick_trajectory(
              { ...this.simInput, rev_per_sec: rps },
              this.speed0,
              this.angleDeg,
              this.dt
            ) as TrajectoryResult
          };
        })
      : []
  );

  // --- Extended Velocity Phase Curve (Figure 3) ---
  phaseCurve = $derived<Velocity[]>(
    this.ready
      ? (calc_phase_curve(this.simInput, this.speed0, this.angleDeg, 18.0, 0.01) as Velocity[])
      : []
  );

  // --- 2D Velocity Vector Field Grid (replaces `field` for Figures 1 & 3) ---
  field = $derived<VectorFieldSample[]>(
    this.ready
      ? (calc_vector_field(this.simInput, -10, 35, -35, 20, 18, 15) as VectorFieldSample[])
      : []
  );

  // --- Equilibrium Branch Curve across beta (Figure 2) ---
  branch = $derived<EquilibriumBranchPoint[]>(
    this.ready
      ? (calc_equilibrium_branch(
          this.dragC,
          this.gravity,
          -Math.max(0.65, Math.abs(this.beta) * 1.15),
          Math.max(0.65, Math.abs(this.beta) * 1.15),
          120
        ) as EquilibriumBranchPoint[])
      : []
  );

  async initWasm() {
    if (this.ready) return;
    await init();
    this.ready = true;
  }
}

const SIM_KEY = Symbol('magnus-sim');

export function createSimContext(): MagnusSimState {
  const sim = new MagnusSimState();
  setContext(SIM_KEY, sim);
  return sim;
}

export function useSimContext(): MagnusSimState {
  return getContext<MagnusSimState>(SIM_KEY);
}
