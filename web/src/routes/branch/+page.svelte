<script lang="ts">
  import type { Data, Layout } from 'plotly.js-dist-min';
  import { useSimContext } from '#lib/sim.svelte.ts';
  import { calc_equilibrium_branch } from '#lib/wasm/rust_code.js';
  import type { EquilibriumBranchPoint } from '#lib/types.ts';
  import PlotlyChart, { type AxisBounds } from '#components/PlotlyChart.svelte';

  const sim = useSimContext();

  let userBounds = $state<AxisBounds>({});

  let defaultSpan = $derived.by(() => {
    const maxB = Math.max(0.65, Math.abs(sim.beta) * 1.25, sim.criticalBeta * 3.0);
    return { min: -maxB, max: maxB };
  });

  let betaSpan = $derived({
    min: userBounds.xRange?.[0] ?? defaultSpan.min,
    max: userBounds.xRange?.[1] ?? defaultSpan.max
  });

  // 25% horizontal overscan so curves never clip at edges during fast drags
  let paddedSpan = $derived.by(() => {
    const pad = (betaSpan.max - betaSpan.min) * 0.25;
    return { min: betaSpan.min - pad, max: betaSpan.max + pad };
  });

  let dynamicBranch = $derived<EquilibriumBranchPoint[]>(
    sim.ready
      ? (calc_equilibrium_branch(
          sim.dragC,
          sim.gravity,
          paddedSpan.min,
          paddedSpan.max,
          200
        ) as EquilibriumBranchPoint[])
      : []
  );

  let data = $derived.by<Data[]>(() => {
    const traces: Data[] = [];

    if (dynamicBranch.length > 0) {
      traces.push({
        x: dynamicBranch.map((b) => b.spin),
        y: dynamicBranch.map((b) => b.equilibrium.vertical),
        mode: 'lines',
        line: { color: '#1d4ed8', width: 3 },
        name: 'Vertical Terminal Velocity vᵧ*(β)'
      });

      traces.push({
        x: dynamicBranch.map((b) => b.spin),
        y: dynamicBranch.map((b) => b.equilibrium.horizontal),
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
    title: {
      text: 'Terminal Equilibrium Branch Across Signed Spin β',
      x: 0.02,
      xanchor: 'left'
    },
    xaxis: {
      title: { text: 'Signed Spin Parameter β (s⁻¹)' },
      range: [betaSpan.min, betaSpan.max],
      zeroline: true
    },
    yaxis: {
      title: { text: 'Terminal Velocity Components (m/s)' },
      range: userBounds.yRange ?? undefined,
      autorange: userBounds.yRange === undefined,
      zeroline: true
    },
    shapes: [
      {
        type: 'line',
        x0: -sim.criticalBeta,
        x1: -sim.criticalBeta,
        yref: 'paper',
        y0: 0,
        y1: 1,
        line: { color: '#6b7280', width: 1.5, dash: 'dot' }
      },
      {
        type: 'line',
        x0: sim.criticalBeta,
        x1: sim.criticalBeta,
        yref: 'paper',
        y0: 0,
        y1: 1,
        line: { color: '#6b7280', width: 1.5, dash: 'dot' }
      }
    ],
    annotations: [
      {
        x: 0,
        yref: 'paper',
        y: 0.97,
        text: 'Node',
        showarrow: false,
        font: { color: '#1e40af', size: 11 }
      },
      {
        x: -sim.criticalBeta,
        xanchor: 'right',
        xshift: -6,
        yref: 'paper',
        y: 0.97,
        text: '← Spiral',
        showarrow: false,
        font: { color: '#6b21a8', size: 11 }
      },
      {
        x: sim.criticalBeta,
        xanchor: 'left',
        xshift: 6,
        yref: 'paper',
        y: 0.97,
        text: 'Spiral →',
        showarrow: false,
        font: { color: '#6b21a8', size: 11 }
      }
    ]
  });
</script>

<PlotlyChart {data} {layout} onRangeChange={(b) => (userBounds = b)} />
