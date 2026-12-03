<script lang="ts">
  import SliderInput from './SliderInput.svelte';

  interface Props {
    // Launch parameters
    speed0: number;
    angleDeg: number;
    revPerSec: number;
    // Physical & environment constants
    airDensity: number;
    dragCoeff: number;
    radius: number;
    mass: number;
    gravity: number;
    // Live calculated values passed in from Wasm ($derived in parent)
    dragC: number;
    spinS: number;
    beta: number;
    criticalBeta: number;
    stabilityKind: string;
  }

  let {
    speed0 = $bindable(),
    angleDeg = $bindable(),
    revPerSec = $bindable(),
    airDensity = $bindable(),
    dragCoeff = $bindable(),
    radius = $bindable(),
    mass = $bindable(),
    gravity = $bindable(),
    dragC,
    spinS,
    beta,
    criticalBeta,
    stabilityKind
  }: Props = $props();

  let showBallSection = $state(false);
  let showEnvSection = $state(false);
</script>

<details class="controls-wrapper" open>
  <summary class="controls-summary">
    <span>Parameters</span>
    <span class="pill">
      {speed0.toFixed(0)} m/s · {angleDeg.toFixed(0)}° · {revPerSec.toFixed(1)} rev/s
    </span>
  </summary>

  <!-- 1. Primary Launch & Spin Controls (Always Visible) -->
  <div class="section-block">
    <div class="section-header">
      <span class="section-title">Launch &amp; Spin</span>
      <span class="section-hint">User-controlled initial kinematics</span>
    </div>

    <div class="controls launch-grid">
      <SliderInput bind:value={speed0} min={1} max={100} step={0.5} decimals={1} unit="m/s">
        Launch Speed <em>v</em><sub>0</sub>
      </SliderInput>

      <SliderInput bind:value={angleDeg} min={0} max={90} step={0.5} decimals={1} unit="°">
        Launch Angle <em>θ</em><sub>0</sub>
      </SliderInput>

      <SliderInput bind:value={revPerSec} min={-50} max={50} step={0.1} decimals={2} unit="rev/s">
        Spin Rate <em>n</em>
      </SliderInput>
    </div>
  </div>

  <!-- Live Wasm Calculated Constants Readout -->
  <div class="readout-strip">
    <div class="metric">
      <span class="metric-name">Drag <em>c</em></span>
      <code>{dragC.toFixed(5)} m⁻¹</code>
    </div>
    <div class="metric">
      <span class="metric-name">Spin Coeff <em>s</em></span>
      <code>{spinS.toFixed(5)}</code>
    </div>
    <div class="metric">
      <span class="metric-name">Magnus <em>β</em></span>
      <code>{beta >= 0 ? '+' : ''}{beta.toFixed(4)} s⁻¹</code>
    </div>
    <div class="metric">
      <span class="metric-name">Threshold <em>β</em><sub>c</sub></span>
      <code>±{criticalBeta.toFixed(4)} s⁻¹</code>
    </div>
    <div class="metric badge-cell">
      <span class="badge" class:spiral={stabilityKind === 'AttractingSpiral'}>
        {stabilityKind === 'AttractingSpiral' ? 'Attracting Spiral' : 'Stable Node'}
      </span>
    </div>
  </div>

  <!-- 2. Advanced Section 1: Ball Specifications -->
  <div class="advanced-section">
    <button
      type="button"
      class="accordion-trigger"
      aria-expanded={showBallSection}
      onclick={() => (showBallSection = !showBallSection)}
    >
      <span class="accordion-title">
        <span>{showBallSection ? '▾' : '▸'} Ball Specifications</span>
        <span class="accordion-summary">
          r = {radius.toFixed(3)} m · M = {mass < 0.1 ? `${(mass * 1000).toFixed(1)} g` : `${mass.toFixed(2)} kg`} · C<sub>D</sub> = {dragCoeff.toFixed(2)}
        </span>
      </span>
    </button>

    {#if showBallSection}
      <div class="controls ball-grid">
        <SliderInput bind:value={radius} min={0.01} max={0.25} step={0.001} decimals={4} unit="m">
          Radius <em>r</em>
        </SliderInput>

        <SliderInput
          bind:value={mass}
          min={0.002}
          max={8.0}
          step={0.005}
          decimals={3}
          unit="kg"
          formatValue={(m) => (m < 0.1 ? `${(m * 1000).toFixed(1)} g` : `${m.toFixed(3)} kg`)}
        >
          Mass <em>M</em>
        </SliderInput>

        <SliderInput bind:value={dragCoeff} min={0.05} max={1.0} step={0.01} decimals={2}>
          Drag Coeff <em>C</em><sub>D</sub>
        </SliderInput>
      </div>
    {/if}
  </div>

  <!-- 3. Advanced Section 2: Environment -->
  <div class="advanced-section">
    <button
      type="button"
      class="accordion-trigger"
      aria-expanded={showEnvSection}
      onclick={() => (showEnvSection = !showEnvSection)}
    >
      <span class="accordion-title">
        <span>{showEnvSection ? '▾' : '▸'} Environment</span>
        <span class="accordion-summary">
          g = {gravity.toFixed(2)} m/s² · ρ = {airDensity.toFixed(3)} kg/m³
        </span>
      </span>
    </button>

    {#if showEnvSection}
      <div class="controls env-grid">
        <SliderInput bind:value={gravity} min={0.5} max={25.0} step={0.01} decimals={2} unit="m/s²">
          Gravity <em>g</em>
        </SliderInput>

        <SliderInput bind:value={airDensity} min={0} max={65.0} step={0.025} decimals={3} unit="kg/m³">
          Air Density <em>ρ</em>
        </SliderInput>
      </div>
    {/if}
  </div>
</details>

<style>
  .controls-wrapper {
    margin-bottom: 0.9rem;
    background: #fff;
    border: 1px solid #e5e7eb;
    border-radius: 10px;
    overflow: hidden;
  }

  .controls-summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.65rem 0.9rem;
    font-size: 0.88rem;
    font-weight: 600;
    cursor: pointer;
    user-select: none;
    list-style: none;
    border-bottom: 1px solid #e5e7eb;
  }

  .controls-summary::-webkit-details-marker {
    display: none;
  }

  .pill {
    font-size: 0.78rem;
    font-weight: 500;
    color: #4b5563;
    background: #f3f4f6;
    padding: 0.2rem 0.55rem;
    border-radius: 999px;
  }

  .section-block {
    padding: 0.75rem 0.9rem 0.5rem;
  }

  .section-header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin-bottom: 0.55rem;
  }

  .section-title {
    font-size: 0.8rem;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: #1e40af;
  }

  .section-hint {
    font-size: 0.75rem;
    color: #6b7280;
  }

  .controls {
    display: grid;
    grid-template-columns: 1fr;
    gap: 0.85rem;
  }

  .readout-strip {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 0.5rem;
    padding: 0.65rem 0.9rem;
    background: #f8fafc;
    border-top: 1px solid #e5e7eb;
  }

  .metric {
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
  }

  .metric-name {
    font-size: 0.74rem;
    color: #6b7280;
  }

  .metric code {
    font-size: 0.84rem;
    font-weight: 600;
    color: #111827;
  }

  .badge-cell {
    justify-content: center;
  }

  .badge {
    display: inline-block;
    width: fit-content;
    padding: 0.22rem 0.6rem;
    border-radius: 999px;
    font-size: 0.76rem;
    font-weight: 600;
    background: #dbeafe;
    color: #1e40af;
  }

  .badge.spiral {
    background: #f3e8ff;
    color: #6b21a8;
  }

  .advanced-section {
    border-top: 1px solid #e5e7eb;
  }

  .accordion-trigger {
    width: 100%;
    padding: 0.6rem 0.9rem;
    background: #fff;
    border: none;
    text-align: left;
    cursor: pointer;
    transition: background-color 0.15s;
  }

  .accordion-trigger:hover {
    background: #f9fafb;
  }

  .accordion-title {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.82rem;
    font-weight: 600;
    color: #374151;
  }

  .accordion-summary {
    font-family: ui-monospace, monospace;
    font-size: 0.76rem;
    font-weight: 500;
    color: #6b7280;
  }

  .ball-grid,
  .env-grid {
    padding: 0.25rem 0.9rem 0.85rem;
    background: #fcfcfd;
  }

  @media (min-width: 768px) {
    .controls-summary {
      display: none;
    }
    .section-block {
      padding: 0.85rem 1rem 0.75rem;
    }
    .launch-grid,
    .ball-grid {
      grid-template-columns: repeat(3, 1fr);
      gap: 1.25rem;
    }
    .env-grid {
      grid-template-columns: repeat(2, 1fr);
      gap: 1.25rem;
    }
    .readout-strip {
      grid-template-columns: repeat(5, 1fr);
      padding: 0.65rem 1rem;
    }
    .accordion-trigger {
      padding: 0.65rem 1rem;
    }
    .ball-grid,
    .env-grid {
      padding: 0.35rem 1rem 0.9rem;
    }
  }
</style>
