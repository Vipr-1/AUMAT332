<script lang="ts">
  interface Props {
    windZ: number;
    elevDeg: number;
    activeTwist: number;
    activeHand: number;
  }

  let {
    windZ = $bindable(),
    elevDeg = $bindable(),
    activeTwist = $bindable(),
    activeHand = $bindable()
  }: Props = $props();
</script>

<details class="controls-wrapper" open>
  <summary class="controls-summary">
    <span>Parameters</span>
    <span class="pill">
      {windZ} m/s · {elevDeg.toFixed(1)}° · {activeTwist === 0 ? 'Smooth' : `1:${activeTwist}"`}
    </span>
  </summary>

  <div class="controls">
    <label>
      <span class="label-row">
        <span>Crosswind <em>w<sub>z</sub></em></span>
        <strong>{windZ.toFixed(0)} m/s</strong>
      </span>
      <input type="range" min="-25" max="25" step="1" bind:value={windZ} />
    </label>

    <label>
      <span class="label-row">
        <span>Elevation</span>
        <strong>{elevDeg.toFixed(1)}°</strong>
      </span>
      <input type="range" min="0.2" max="5.0" step="0.1" bind:value={elevDeg} />
    </label>

    <label>
      <span class="label-row"><span>Phase Twist</span></span>
      <select bind:value={activeTwist}>
        <option value={0}>No Spin (Smoothbore)</option>
        <option value={14}>1:14" (Slow)</option>
        <option value={10}>1:10" (SMLE Mk III)</option>
        <option value={7}>1:7" (Fast)</option>
      </select>
    </label>

    <label>
      <span class="label-row"><span>Handedness</span></span>
      <select bind:value={activeHand}>
        <option value={-1}>Left-Hand (Enfield)</option>
        <option value={1}>Right-Hand</option>
      </select>
    </label>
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

  .controls {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.85rem;
    padding: 0.25rem 0.9rem 0.9rem;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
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

  select {
    width: 100%;
    min-height: 42px;
    padding: 0.45rem 0.6rem;
    font-size: 16px; /* Prevents iOS auto-zoom on focus */
    border: 1px solid #d1d5db;
    border-radius: 8px;
    background: #f9fafb;
    color: #111827;
  }

  @media (min-width: 768px) {
    .controls-summary {
      display: none;
    }
    .controls {
      grid-template-columns: repeat(4, 1fr);
      padding: 1rem;
      gap: 1.25rem;
    }
    select {
      font-size: 0.9rem;
    }
  }
</style>
