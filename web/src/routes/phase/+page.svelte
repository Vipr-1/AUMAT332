<script lang="ts">
  import type { Data, Layout } from 'plotly.js-dist-min';
  import { useSimContext } from '#lib/sim.svelte.ts';
  import PlotlyChart from '#components/PlotlyChart.svelte';

  const sim = useSimContext();

  let data = $derived.by<Data[]>(() => {
    const traces: Data[] = [];

    // 1. Background Vector Field Arrows (single null-separated trace for speed)
    if (sim.field.length > 0) {
      const arrowX: (number | null)[] = [];
      const arrowY: (number | null)[] = [];
      const scale = 1.6;

      for (const sample of sim.field) {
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
    if (sim.activeTraj) {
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
    title: { text: `Velocity Phase Portrait (β = ${sim.beta.toFixed(3)} s⁻¹)` },
    xaxis: { title: { text: 'Horizontal Velocity vₓ (m/s)' }, range: [-10, 35], zeroline: true },
    yaxis: { title: { text: 'Vertical Velocity vᵧ (m/s)' }, range: [-35, 20], zeroline: true }
  });
</script>

<PlotlyChart {data} {layout} />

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
