<script lang="ts">
  import type { Data, Layout } from 'plotly.js-dist-min';
  import { useSimContext } from '#lib/sim.svelte.ts';
  import { calc_vector_field } from '#lib/wasm/rust_code.js';
  import type { VectorFieldSample } from '#lib/types.ts';
  import PlotlyChart, { type AxisBounds } from '#components/PlotlyChart.svelte';

  const sim = useSimContext();

  let userBounds = $state<AxisBounds>({});

  // Auto-frame both initial launch speed and terminal equilibrium
  let defaultBounds = $derived.by(() => {
    const eqX = sim.stability?.equilibrium.horizontal ?? 0;
    const eqY = sim.stability?.equilibrium.vertical ?? -30;
    const safeEqY = eqY !== null && Number.isFinite(eqY) ? eqY : -sim.speed0 * 1.5;

    const maxV = Math.max(sim.speed0, Math.abs(eqX), Math.abs(safeEqY), 25);
    const pad = maxV * 0.25;

    return {
      vxMin: Math.min(-10, eqX - pad),
      vxMax: Math.max(35, sim.speed0 + pad, eqX + pad),
      vyMin: Math.min(-35, safeEqY - pad, -sim.speed0 - pad),
      vyMax: Math.max(20, sim.speed0 + pad)
    };
  });

  let bounds = $derived({
    vxMin: userBounds.xRange?.[0] ?? defaultBounds.vxMin,
    vxMax: userBounds.xRange?.[1] ?? defaultBounds.vxMax,
    vyMin: userBounds.yRange?.[0] ?? defaultBounds.vyMin,
    vyMax: userBounds.yRange?.[1] ?? defaultBounds.vyMax
  });

  let paddedBounds = $derived.by(() => {
    const padX = (bounds.vxMax - bounds.vxMin) * 0.25;
    const padY = (bounds.vyMax - bounds.vyMin) * 0.25;
    return {
      vxMin: bounds.vxMin - padX,
      vxMax: bounds.vxMax + padX,
      vyMin: bounds.vyMin - padY,
      vyMax: bounds.vyMax + padY
    };
  });

  // Dynamically resample vector field for the current zoomed/panned window
  let dynamicField = $derived<VectorFieldSample[]>(
    sim.ready
      ? (calc_vector_field(
          sim.simInput,
          paddedBounds.vxMin,
          paddedBounds.vxMax,
          paddedBounds.vyMin,
          paddedBounds.vyMax,
          20,
          16
        ) as VectorFieldSample[])
      : []
  );

  let data = $derived.by<Data[]>(() => {
    const traces: Data[] = [];

    // 1. Background Vector Field Arrows (scaled to current viewport span)
    if (dynamicField.length > 0) {
      const arrowX: (number | null)[] = [];
      const arrowY: (number | null)[] = [];
      const spanX = Math.abs(bounds.vxMax - bounds.vxMin);
      const spanY = Math.abs(bounds.vyMax - bounds.vyMin);
      const scale = Math.min(spanX, spanY) * 0.036;

      for (const sample of dynamicField) {
        const vx = sample.velocity.horizontal;
        const vy = sample.velocity.vertical ?? 0;
        const dvx = sample.derivative.horizontal;
        const dvy = sample.derivative.vertical ?? 0;
        const mag = Math.hypot(dvx, dvy);
        if (mag > 1e-9) {
          arrowX.push(vx, vx + (dvx / mag) * scale, null);
          arrowY.push(vy, vy + (dvy / mag) * scale, null);
        }
      }

      traces.push({
        x: arrowX,
        y: arrowY,
        mode: 'lines',
        line: { color: '#cbd5e1', width: 1.3 },
        hoverinfo: 'skip',
        name: 'Vector Field (dv/dt)'
      });
    }

    // 2. Extended Infinite-Fall Trajectory (shows full spiral/node approach)
    if (sim.phaseCurve.length > 0) {
      traces.push({
        x: sim.phaseCurve.map((v) => v.horizontal),
        y: sim.phaseCurve.map((v) => v.vertical),
        mode: 'lines',
        line: { color: '#9333ea', width: 2, dash: 'dot' },
        name: 'Infinite-Fall Path (18s)'
      });
    }

    // 3. Actual Kick Segment (before ground impact)
    if (sim.activeTraj && sim.activeTraj.points.length > 0) {
      const pts = sim.activeTraj.points;
      traces.push({
        x: pts.map((p) => p.velocity.horizontal),
        y: pts.map((p) => p.velocity.vertical),
        mode: 'lines',
        line: { color: '#1d4ed8', width: 3.5 },
        name: 'Kick Path (Before Landing)'
      });

      // Initial velocity v(0)
      traces.push({
        x: [pts[0].velocity.horizontal],
        y: [pts[0].velocity.vertical],
        mode: 'markers',
        marker: { color: '#f97316', size: 10 },
        name: 'Initial Velocity v(0)'
      });
    }

    // 4. Terminal Equilibrium v* = (vx*, vy*)
    const eq = sim.stability?.equilibrium;
    if (eq && eq.vertical !== null) {
      traces.push({
        x: [eq.horizontal],
        y: [eq.vertical],
        mode: 'markers',
        marker: { color: '#dc2626', size: 11, line: { color: '#fff', width: 1.5 } },
        name: `Equilibrium v* (${eq.horizontal.toFixed(1)}, ${eq.vertical.toFixed(1)})`
      });
    }

    return traces;
  });

  let layout = $derived<Partial<Layout>>({
    title: {
      text: `Velocity Phase Portrait (β = ${sim.beta.toFixed(3)} s⁻¹)`,
      x: 0.02,
      xanchor: 'left'
    },
    xaxis: {
      title: { text: 'Horizontal Velocity vₓ (m/s)' },
      range: [bounds.vxMin, bounds.vxMax],
      zeroline: true
    },
    yaxis: {
      title: { text: 'Vertical Velocity vᵧ (m/s)' },
      range: [bounds.vyMin, bounds.vyMax],
      zeroline: true
    }
  });
</script>

<PlotlyChart {data} {layout} onRangeChange={(b) => (userBounds = b)} />

<div class="summary-cards">
  <div class="card">
    <span>Equilibrium v*</span>
    <strong>
      {#if sim.stability?.equilibrium.vertical != null}
        ({sim.stability.equilibrium.horizontal.toFixed(2)}, {sim.stability.equilibrium.vertical.toFixed(2)}) m/s
      {:else}
        (0.00, -∞) m/s
      {/if}
    </strong>
  </div>
  <div class="card">
    <span>Approach Geometry</span>
    <strong>{sim.stabilityKind === 'AttractingSpiral' ? 'Attracting Spiral' : 'Stable Node'}</strong>
  </div>
  <div class="card">
    <span>Critical Threshold βc</span>
    <strong>±{sim.criticalBeta.toFixed(4)} s⁻¹</strong>
  </div>
</div>

<style>
  .summary-cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 0.75rem;
    margin-top: 0.85rem;
  }
  .card {
    background: #fff;
    border: 1px solid #e5e7eb;
    border-radius: 10px;
    padding: 0.75rem 0.9rem;
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }
  .card span {
    font-size: 0.78rem;
    color: #6b7280;
  }
  .card strong {
    font-size: 1rem;
    color: #111827;
  }
</style>
