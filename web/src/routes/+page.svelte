<script lang="ts">
  import type { Data, Layout } from 'plotly.js-dist-min';
  import { useSimContext } from '#lib/sim.svelte.ts';
  import PlotlyChart from '#components/PlotlyChart.svelte';

  const sim = useSimContext();

  let data = $derived.by<Data[]>(() => {
    const traces: Data[] = [];

    // 1. Reference Spin Curves from Table 1
    for (const ref of sim.trajs) {
      traces.push({
        x: ref.data.points.map((p) => p.distance.horizontal),
        y: ref.data.points.map((p) => p.distance.height),
        mode: 'lines',
        opacity: 0.45,
        line: { color: ref.cfg.color, width: 2, dash: ref.cfg.dash ?? 'solid' },
        name: `${ref.cfg.label} (R=${ref.data.range.toFixed(1)}m)`
      });
    }

    // 2. Active Slider Trajectory + Peak Height Marker
    if (sim.activeTraj && sim.activeTraj.points.length > 0) {
      const pts = sim.activeTraj.points;
      traces.push({
        x: pts.map((p) => p.distance.horizontal),
        y: pts.map((p) => p.distance.height),
        mode: 'lines',
        line: { color: '#1d4ed8', width: 4 },
        name: `Active Kick (n=${sim.revPerSec.toFixed(1)} rev/s)`
      });

      const peakPt = pts.reduce((best, p) =>
        p.distance.height > best.distance.height ? p : best
      );
      traces.push({
        x: [peakPt.distance.horizontal],
        y: [peakPt.distance.height],
        mode: 'markers',
        marker: { color: '#f97316', size: 9, line: { color: '#fff', width: 1.5 } },
        name: `Peak (${peakPt.distance.horizontal.toFixed(1)}m, ${peakPt.distance.height.toFixed(1)}m)`
      });
    }

    return traces;
  });

  let layout = $derived<Partial<Layout>>({
    title: {
      text: `Physical Trajectory (v₀ = ${sim.speed0.toFixed(1)} m/s, θ₀ = ${sim.angleDeg.toFixed(1)}°)`,
      x: 0.02,
      xanchor: 'left'
    },
    xaxis: { title: { text: 'Horizontal Distance x (m)' }, rangemode: 'nonnegative' },
    yaxis: { title: { text: 'Height y (m)' }, rangemode: 'nonnegative' }
  });
</script>

<PlotlyChart {data} {layout} />

{#if sim.activeTraj}
  <div class="summary-cards">
    <div class="card">
      <span>Range (R)</span>
      <strong>{sim.activeTraj.range.toFixed(2)} m</strong>
    </div>
    <div class="card">
      <span>Peak Height (H)</span>
      <strong>{sim.activeTraj.peak_height.toFixed(2)} m</strong>
    </div>
    <div class="card">
      <span>Flight Time (T)</span>
      <strong>{sim.activeTraj.flight_time.toFixed(2)} s</strong>
    </div>
  </div>
{/if}

<style>
  .summary-cards {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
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
    font-size: 1.05rem;
    color: #111827;
  }
</style>
