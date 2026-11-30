<script lang="ts">
  import { onMount } from 'svelte';
  import init, { compute_transverse_field, simulate_6dof } from '#lib/wasm/rust_code.js';
  import { RIFLE_CONFIGS, type PhaseField, type SimTraj, type Traj } from '#lib/types.ts';
  import { buildPhasePlot, buildShiftPlot, buildTrajPlot } from '#lib/charts.ts';
  import SimControls from '#lib/components/SimControls.svelte';
  import PlotlyChart from '#lib/components/PlotlyChart.svelte';

  let ready = $state(false);
  let windZ = $state(10.0);
  let elevDeg = $state(1.0);
  let activeTwist = $state(10.0);
  let activeHand = $state(-1.0);

  onMount(async () => {
    await init();
    ready = true;
  });

  const field = $derived<PhaseField | null>(
    ready ? (compute_transverse_field(activeTwist, activeHand, windZ) as PhaseField) : null
  );

  const trajs = $derived<SimTraj[]>(
    ready
      ? RIFLE_CONFIGS.map((cfg) => ({
          cfg,
          data: simulate_6dof(cfg.twist, cfg.hand, elevDeg, windZ, 0.0002, 1000.0) as Traj
        }))
      : []
  );

  const phasePlot = $derived(field ? buildPhasePlot(field, activeTwist) : null);
  const trajPlot = $derived(trajs.length ? buildTrajPlot(trajs, windZ, elevDeg) : null);
  const shiftPlot = $derived(trajs.length ? buildShiftPlot(trajs) : null);
</script>

<main class="container">
  <h1>Magnus Effect 6-DOF Projectile Simulator</h1>

  <SimControls bind:windZ bind:elevDeg bind:activeTwist bind:activeHand />

  <section class="grid">
    {#if phasePlot}
      <PlotlyChart data={phasePlot.data} layout={phasePlot.layout} />
    {/if}
    {#if trajPlot}
      <PlotlyChart data={trajPlot.data} layout={trajPlot.layout} />
    {/if}
    {#if shiftPlot}
      <PlotlyChart data={shiftPlot.data} layout={shiftPlot.layout} />
    {/if}
  </section>
</main>

<style>
  .container {
    max-width: 1440px;
    margin: 0 auto;
    padding: 1.5rem;
    font-family: system-ui, -apple-system, sans-serif;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(440px, 1fr));
    gap: 1rem;
  }
</style>
