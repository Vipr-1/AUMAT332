<script lang="ts">
  import { useSimContext } from '#lib/sim.svelte.ts';
  import { BALL_PRESETS, ENVIRONMENT_PRESETS, SPIN_PRESETS } from '#lib/presets.ts';
  import PresetSection from './PresetSection.svelte';

  interface Props {
    mobileOpen: boolean;
  }

  let { mobileOpen = $bindable(false) }: Props = $props();

  const sim = useSimContext();

  const approx = (a: number, b: number, tol = 1e-3) => Math.abs(a - b) < tol;

  let activeSpinId = $derived(
    SPIN_PRESETS.find(
      (s) =>
        approx(s.targetBeta, sim.beta, 0.005) &&
        approx(s.speed0, sim.speed0, 0.1) &&
        approx(s.angleDeg, sim.angleDeg, 0.1)
    )?.id ?? null
  );

  let activeBallId = $derived(
    BALL_PRESETS.find(
      (b) =>
        approx(b.radius, sim.radius) &&
        approx(b.mass, sim.mass) &&
        approx(b.dragCoeff, sim.dragCoeff)
    )?.id ?? null
  );

  let activeEnvId = $derived(
    ENVIRONMENT_PRESETS.find(
      (e) => approx(e.gravity, sim.gravity) && approx(e.airDensity, sim.airDensity)
    )?.id ?? null
  );

  function selectSpin(id: string) {
    const preset = SPIN_PRESETS.find((s) => s.id === id);
    if (!preset) return;
    sim.speed0 = preset.speed0;
    sim.angleDeg = preset.angleDeg;
    // Convert target beta to rev/s using current ball + atmosphere spinS (fallback to 0 in vacuum)
    sim.revPerSec =
      sim.spinS > 1e-12 ? preset.targetBeta / (2.0 * Math.PI * sim.spinS) : 0.0;
    mobileOpen = false;
  }

  function selectBall(id: string) {
    const preset = BALL_PRESETS.find((b) => b.id === id);
    if (!preset) return;
    sim.radius = preset.radius;
    sim.mass = preset.mass;
    sim.dragCoeff = preset.dragCoeff;
    mobileOpen = false;
  }

  function selectEnvironment(id: string) {
    const preset = ENVIRONMENT_PRESETS.find((e) => e.id === id);
    if (!preset) return;
    sim.gravity = preset.gravity;
    sim.airDensity = preset.airDensity;
    mobileOpen = false;
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && mobileOpen) {
      mobileOpen = false;
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if mobileOpen}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="backdrop" onclick={() => (mobileOpen = false)}></div>
{/if}

<aside
  class="drawer"
  class:open={mobileOpen}
  aria-label="Simulation presets"
>
  <div class="drawer-header">
    <div>
      <h2>Presets</h2>
      <p>Paper cases, balls &amp; planets</p>
    </div>
    <button
      type="button"
      class="close-btn"
      aria-label="Close presets"
      onclick={() => (mobileOpen = false)}
    >
      ✕
    </button>
  </div>

  <div class="drawer-body">
    <PresetSection
      title="Spin & Launch (Paper)"
      items={SPIN_PRESETS.map((s) => ({
        id: s.id,
        name: s.name,
        subtitle: s.subtitle,
        meta: `β=${s.targetBeta >= 0 ? '+' : ''}${s.targetBeta.toFixed(2)}`
      }))}
      activeId={activeSpinId}
      onSelect={selectSpin}
    />

    <PresetSection
      title="Projectile / Ball"
      items={BALL_PRESETS.map((b) => ({
        id: b.id,
        name: b.name,
        subtitle: b.subtitle,
        meta: `${(b.mass * 1000).toFixed(0)}g · r=${(b.radius * 100).toFixed(1)}cm`
      }))}
      activeId={activeBallId}
      onSelect={selectBall}
    />

    <PresetSection
      title="Environment / Planet"
      items={ENVIRONMENT_PRESETS.map((e) => ({
        id: e.id,
        name: e.name,
        subtitle: e.subtitle,
        meta: `g=${e.gravity} · ρ=${e.airDensity}`
      }))}
      activeId={activeEnvId}
      onSelect={selectEnvironment}
    />
  </div>
</aside>

<style>
  /* Keep your exact existing PresetDrawer styles */
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(17 24 39 / 0.45);
    z-index: 40;
  }

  .drawer {
    position: fixed;
    top: 0;
    left: 0;
    bottom: 0;
    width: min(320px, 86vw);
    background: #fff;
    border-right: 1px solid #e5e7eb;
    z-index: 50;
    display: flex;
    flex-direction: column;
    transform: translateX(-100%);
    transition: transform 0.2s ease;
    box-shadow: 0 10px 25px rgb(0 0 0 / 0.15);
  }

  .drawer.open {
    transform: translateX(0);
  }

  .drawer-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.9rem 1rem;
    border-bottom: 1px solid #e5e7eb;
  }

  .drawer-header h2 {
    margin: 0;
    font-size: 1rem;
    font-weight: 700;
  }

  .drawer-header p {
    margin: 0.15rem 0 0;
    font-size: 0.76rem;
    color: #6b7280;
  }

  .close-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 34px;
    height: 34px;
    border: 1px solid #d1d5db;
    border-radius: 8px;
    background: #f9fafb;
    font-size: 0.95rem;
    cursor: pointer;
  }

  .drawer-body {
      flex: 1;
      min-height: 0;
      padding: 1rem;
      overflow-y: auto;
      display: flex;
      flex-direction: column;
      gap: 1.25rem;
    }

    /* Desktop: match exact height of .content without inflating the grid row */
    @media (min-width: 960px) {
        .backdrop,
        .close-btn {
          display: none;
        }

        .drawer {
          position: absolute;
          top: 0;
          bottom: 0;
          left: 0;
          width: 270px;
          height: auto;
          max-height: none;
          transform: none;
          box-shadow: none;
          border: 1px solid #e5e7eb;
          border-radius: 10px;
          z-index: 1;
        }
    }
</style>
