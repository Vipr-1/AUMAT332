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

<section class="controls">
  <label>
    Crosswind w_z: <strong>{windZ.toFixed(0)} m/s</strong>
    <input type="range" min="-25" max="25" step="1" bind:value={windZ} />
  </label>

  <label>
    Elevation: <strong>{elevDeg.toFixed(1)}°</strong>
    <input type="range" min="0.2" max="5.0" step="0.1" bind:value={elevDeg} />
  </label>

  <label>
    Phase Portrait Twist:
    <select bind:value={activeTwist}>
      <option value={0}>No Spin (Smoothbore)</option>
      <option value={14}>1:14" (Slow)</option>
      <option value={10}>1:10" (SMLE Mk III)</option>
      <option value={7}>1:7" (Fast)</option>
    </select>
  </label>

  <label>
    Handedness:
    <select bind:value={activeHand}>
      <option value={-1}>Left-Hand (Enfield)</option>
      <option value={1}>Right-Hand</option>
    </select>
  </label>
</section>

<style>
  .controls {
    display: flex;
    flex-wrap: wrap;
    gap: 1.5rem;
    margin-bottom: 1.25rem;
    padding: 1rem;
    background: #f9fafb;
    border: 1px solid #e5e7eb;
    border-radius: 8px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    font-size: 0.9rem;
  }
</style>
