<script lang="ts">
  import type { Data, Layout } from 'plotly.js-dist-min';
  import { useSimContext } from '#lib/sim.svelte.ts';
  import PlotlyChart from '#components/PlotlyChart.svelte';

  const sim = useSimContext();

  let data = $derived.by<Data[]>(() => {
    const traces: Data[] = [];

    if (sim.branch.length > 0) {
      traces.push({
        x: sim.branch.map((b) => b.spin),
        y: sim.branch.map((b) => b.equilibrium.vertical),
        mode: 'lines',
        line: { color: '#1d4ed8', width: 3 },
        name: 'Vertical Terminal Velocity vᵧ*(β)'
      });

      traces.push({
        x: sim.branch.map((b) => b.spin),
        y: sim.branch.map((b) => b.equilibrium.horizontal),
        mode: 'lines',
        line: { color: '#0d9488', width: 2, dash: 'dash' },
        name: 'Horizontal Terminal Drift vₓ*(β)'
      });
    }

    const eq = sim.stability?.equilibrium;
    if (eq && eq.vertical !== null) {
      traces.push({
        x: [sim.beta],
        y: [eq.vertical],
        mode: 'markers',
        marker: { color: '#dc2626', size: 11, line: { color: '#fff', width: 1.5 } },
        name: 'Current Spin State'
      });
    }

    return traces;
  });

  let layout = $derived<Partial<Layout>>({
    title: { text: 'Terminal Equilibrium Branch Across Signed Spin β' },
    xaxis: { title: { text: 'Signed Spin Parameter β (s⁻¹)' } },
    yaxis: { title: { text: 'Terminal Velocity Components (m/s)' }, range: [-30, 20] },
    shapes: [
      {
        type: 'line',
        x0: -sim.criticalBeta,
        x1: -sim.criticalBeta,
        y0: -30,
        y1: 20,
        line: { color: '#6b7280', width: 1.5, dash: 'dot' }
      },
      {
        type: 'line',
        x0: sim.criticalBeta,
        x1: sim.criticalBeta,
        y0: -30,
        y1: 20,
        line: { color: '#6b7280', width: 1.5, dash: 'dot' }
      }
    ],
    annotations: [
      { x: 0, y: 17, text: 'Node Zone (|β| < βc)', showarrow: false, font: { color: '#1e40af' } },
      { x: -sim.criticalBeta * 2.2, y: 17, text: 'Spiral', showarrow: false, font: { color: '#6b21a8' } },
      { x: sim.criticalBeta * 2.2, y: 17, text: 'Spiral', showarrow: false, font: { color: '#6b21a8' } }
    ]
  });
</script>

<PlotlyChart {data} {layout} />
