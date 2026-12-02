<script lang="ts">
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

  let showAdvanced = $state(false);

  function applyPaperPreset(rps: number) {
    speed0 = 26.0;
    angleDeg = 25.0;
    airDensity = 1.225;
    dragCoeff = 0.25;
    radius = 0.11;
    mass = 0.43;
    gravity = 9.81;
    revPerSec = rps;
  }
</script>

<details class="controls-wrapper" open>
  <summary class="controls-summary">
    <span>Parameters</span>
    <span class="pill">
      {speed0.toFixed(0)} m/s · {angleDeg.toFixed(0)}° · {revPerSec.toFixed(1)} rev/s
    </span>
  </summary>

  <!-- Quick Presets from Paper Table 1 & Figure 3 -->
  <div class="preset-bar">
    <span class="preset-label">Paper Presets:</span>
    <button type="button" onclick={() => applyPaperPreset(0)}>No Spin (0)</button>
    <button type="button" onclick={() => applyPaperPreset(6.68)}>Backspin (+6.7 rev/s)</button>
    <button type="button" onclick={() => applyPaperPreset(12.02)}>Strong (+12.0 rev/s)</button>
    <button type="button" onclick={() => applyPaperPreset(-6.68)}>Topspin (-6.7 rev/s)</button>
    <button type="button" onclick={() => applyPaperPreset(17.36)}>Spiral Fig 3 (β=0.65)</button>
  </div>

  <!-- Primary Launch & Spin Sliders -->
  <div class="controls">
    <label>
      <span class="label-row">
        <span>Launch Speed <em>v</em><sub>0</sub></span>
        <strong>{speed0.toFixed(1)} m/s</strong>
      </span>
      <input type="range" min="5" max="45" step="0.5" bind:value={speed0} />
    </label>

    <label>
      <span class="label-row">
        <span>Launch Angle <em>θ</em><sub>0</sub></span>
        <strong>{angleDeg.toFixed(1)}°</strong>
      </span>
      <input type="range" min="5" max="75" step="0.5" bind:value={angleDeg} />
    </label>

    <label>
      <span class="label-row">
        <span>Spin Rate <em>n</em></span>
        <strong>{revPerSec.toFixed(2)} rev/s</strong>
      </span>
      <input type="range" min="-18" max="18" step="0.1" bind:value={revPerSec} />
    </label>

    <label>
      <span class="label-row">
        <span>Air Density <em>ρ</em></span>
        <strong>{airDensity.toFixed(3)} kg/m³</strong>
      </span>
      <input type="range" min="0" max="2.0" step="0.025" bind:value={airDensity} />
    </label>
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

  <!-- Collapsible Ball & Environment Constants -->
  <div class="advanced-toggle">
    <button type="button" class="link-btn" onclick={() => (showAdvanced = !showAdvanced)}>
      {showAdvanced ? '▾ Hide Ball & Gravity Constants' : '▸ Edit Ball & Gravity Constants (r, M, C_D, g)'}
    </button>
  </div>

  {#if showAdvanced}
    <div class="controls advanced-grid">
      <label>
        <span class="label-row">
          <span>Radius <em>r</em></span>
          <strong>{radius.toFixed(3)} m</strong>
        </span>
        <input type="range" min="0.03" max="0.25" step="0.005" bind:value={radius} />
      </label>

      <label>
        <span class="label-row">
          <span>Mass <em>M</em></span>
          <strong>{mass.toFixed(2)} kg</strong>
        </span>
        <input type="range" min="0.05" max="1.5" step="0.01" bind:value={mass} />
      </label>

      <label>
        <span class="label-row">
          <span>Drag Coeff <em>C</em><sub>D</sub></span>
          <strong>{dragCoeff.toFixed(2)}</strong>
        </span>
        <input type="range" min="0.05" max="1.0" step="0.01" bind:value={dragCoeff} />
      </label>

      <label>
        <span class="label-row">
          <span>Gravity <em>g</em></span>
          <strong>{gravity.toFixed(2)} m/s²</strong>
        </span>
        <input type="range" min="1.62" max="24.79" step="0.01" bind:value={gravity} />
      </label>
    </div>
  {/if}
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

  .preset-bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.4rem;
    padding: 0.6rem 0.9rem 0.2rem;
  }

  .preset-label {
    font-size: 0.78rem;
    font-weight: 600;
    color: #6b7280;
    margin-right: 0.2rem;
  }

  .preset-bar button {
    font-size: 0.76rem;
    padding: 0.28rem 0.6rem;
    border: 1px solid #d1d5db;
    border-radius: 6px;
    background: #f9fafb;
    color: #1f2937;
    cursor: pointer;
  }

  .preset-bar button:hover {
    background: #eff6ff;
    border-color: #93c5fd;
  }

  .controls {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.85rem;
    padding: 0.5rem 0.9rem 0.75rem;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    font-size: 0.85rem;
    color: #374151;
  }

  .label-row {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }

  input[type='range'] {
    width: 100%;
    height: 32px;
    margin: 0;
    accent-color: #1d4ed8;
    cursor: pointer;
  }

  .readout-strip {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 0.5rem;
    padding: 0.65rem 0.9rem;
    background: #f8fafc;
    border-top: 1px solid #e5e7eb;
    border-bottom: 1px solid #e5e7eb;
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

  .advanced-toggle {
    padding: 0.45rem 0.9rem;
  }

  .link-btn {
    background: none;
    border: none;
    padding: 0;
    font-size: 0.8rem;
    font-weight: 500;
    color: #2563eb;
    cursor: pointer;
  }

  .advanced-grid {
    border-top: 1px dashed #e5e7eb;
    padding-top: 0.65rem;
  }

  @media (min-width: 768px) {
    .controls-summary {
      display: none;
    }
    .controls {
      grid-template-columns: repeat(4, 1fr);
      padding: 0.75rem 1rem;
      gap: 1.25rem;
    }
    .readout-strip {
      grid-template-columns: repeat(5, 1fr);
      padding: 0.65rem 1rem;
    }
    .preset-bar,
    .advanced-toggle {
      padding-left: 1rem;
      padding-right: 1rem;
    }
  }
</style>
