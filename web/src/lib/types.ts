export interface Traj {
  t: number[];
  x: number[];
  y: number[];
  z: number[];
}

export interface EquilibriumPoint {
  vz_star: number;
  vy_star: number;
}

export interface PhaseField {
  arrows: { vz: number; vy: number; dvz: number; dvy: number; mag: number }[];
  streamlines: [number, number][][];
  eq_no_spin: EquilibriumPoint;
  eq_spin: EquilibriumPoint;
}

export interface RifleConfig {
  label: string;
  twist: number;
  hand: number;
  color: string;
  dash: number[];
  width: number;
}

export interface SimTraj {
  cfg: RifleConfig;
  data: Traj;
}

export const RIFLE_CONFIGS: readonly RifleConfig[] = [
  { label: 'No Spin (Smoothbore)', twist: 0, hand: 0, color: '#111827', dash: [6, 4], width: 2 },
  { label: '1:14" LH (Slow Twist)', twist: 14, hand: -1, color: '#6baed6', dash: [], width: 2 },
  { label: '1:10" LH (SMLE Mk III)', twist: 10, hand: -1, color: '#d62728', dash: [], width: 2.8 },
  { label: '1:7" LH (Fast Twist)', twist: 7, hand: -1, color: '#8c2d04', dash: [], width: 2 },
  { label: '1:10" RH (Right-Hand)', twist: 10, hand: 1, color: '#2ca02c', dash: [2, 3], width: 2.2 }
];

export function interpY(traj: Traj, targetX: number): number {
  const { x, y } = traj;
  if (targetX <= x[0]) return y[0];
  if (targetX >= x[x.length - 1]) return y[y.length - 1];

  let lo = 0;
  let hi = x.length - 1;
  while (hi - lo > 1) {
    const mid = (lo + hi) >> 1;
    if (x[mid] <= targetX) lo = mid;
    else hi = mid;
  }

  const frac = (targetX - x[lo]) / (x[hi] - x[lo] || 1);
  return y[lo] + frac * (y[hi] - y[lo]);
}
