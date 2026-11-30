import { getContext, setContext } from 'svelte';
import init, { compute_transverse_field, simulate_6dof } from './wasm/rust_code';
import { RIFLE_CONFIGS, type PhaseField, type SimTraj, type Traj } from './types';

export class MagnusSimState {
  ready = $state(false);
  windZ = $state(10.0);
  elevDeg = $state(1.0);
  activeTwist = $state(10.0);
  activeHand = $state(-1.0);

  field = $derived<PhaseField | null>(
    this.ready ? (compute_transverse_field(this.activeTwist, this.activeHand, this.windZ) as PhaseField) : null
  );

  trajs = $derived<SimTraj[]>(
    this.ready
      ? RIFLE_CONFIGS.map((cfg) => ({
          cfg,
          data: simulate_6dof(cfg.twist, cfg.hand, this.elevDeg, this.windZ, 0.0002, 1000.0) as Traj
        }))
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
