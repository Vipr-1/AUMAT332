export interface Velocity {
  horizontal: number;
  vertical: number | null; // null if -Infinity (vacuum)
}

export interface Distance {
  horizontal: number;
  height: number;
}

export interface StatePoint {
  velocity: Velocity;
  distance: Distance;
}

export interface TrajectoryResult {
  points: StatePoint[];
  range: number;
  peak_height: number;
  flight_time: number;
}

export interface Eigenvalue {
  real: number;
  imaginary: number;
}

export type StabilityKind = 'StableNode' | 'DegenerateNode' | 'AttractingSpiral';

export interface StabilityAnalysis {
  equilibrium: Velocity;
  critical_spin: number;
  kind: StabilityKind;
  jacobian: [[number, number], [number, number]];
  eigenvalues: [Eigenvalue, Eigenvalue];
}

export interface VectorFieldSample {
  velocity: Velocity;
  derivative: Velocity;
}

export interface EquilibriumBranchPoint {
  spin: number;
  equilibrium: Velocity;
  kind: StabilityKind;
}

export interface SpinPreset {
  label: string;
  targetBeta: number;
  color: string;
  dash?: 'solid' | 'dot' | 'dash';
}

export interface SimTraj {
  cfg: SpinPreset;
  data: TrajectoryResult;
}

// Paper Table 1 & Figure 4 comparison cases
export const SPIN_CONFIGS: SpinPreset[] = [
  { label: 'No Spin (β = 0)', targetBeta: 0.0, color: '#0f172a', dash: 'solid' },
  { label: 'Moderate Backspin (β = +0.25)', targetBeta: 0.25, color: '#0d9488', dash: 'solid' },
  { label: 'Strong Backspin (β = +0.45)', targetBeta: 0.45, color: '#7c3aed', dash: 'solid' },
  { label: 'Moderate Topspin (β = -0.25)', targetBeta: -0.25, color: '#dc2626', dash: 'dash' }
];
