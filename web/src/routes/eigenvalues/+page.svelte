<script lang="ts">
  import type { Data, Layout } from 'plotly.js-dist-min';
  import { useSimContext } from '#lib/sim.svelte.ts';
  import PlotlyChart, { type AxisBounds } from '#components/PlotlyChart.svelte';

  const sim = useSimContext();

  let userBounds = $state<AxisBounds>({});

  let defaultBounds = $derived.by(() => {
    const eigs = sim.stability?.eigenvalues;
    const minRe = eigs ? Math.min(eigs[0].real, eigs[1].real) : -1.0;
    const maxIm = eigs ? Math.max(Math.abs(eigs[0].imaginary), Math.abs(eigs[1].imaginary)) : 0.5;

    const xMin = Math.min(-1.5, minRe * 1.35);
    const ySpan = Math.max(1.0, maxIm * 1.4);

    return {
      xRange: [xMin, Math.abs(xMin) * 0.2] as [number, number],
      yRange: [-ySpan, ySpan] as [number, number]
    };
  });

  let data = $derived.by<Data[]>(() => {
    const eigs = sim.stability?.eigenvalues;
    if (!eigs) return [];

    return [
      {
        x: [eigs[0].real, eigs[1].real],
        y: [eigs[0].imaginary, eigs[1].imaginary],
        mode: 'markers+text',
        text: ['λ₊', 'λ₋'],
        textposition: ['top left', 'bottom left'],
        marker: {
          color: sim.stabilityKind === 'AttractingSpiral' ? '#7c3aed' : '#1d4ed8',
          size: 13
        },
        name: 'Jacobian Eigenvalues λ±'
      }
    ];
  });

  let layout = $derived<Partial<Layout>>({
    title: {
      text: 'Jacobian Eigenvalues in the Complex Plane (Re(λ) < 0 Always)',
      x: 0.02,
      xanchor: 'left'
    },
    xaxis: {
      title: { text: 'Real Part Re(λ) [Decay Rate]' },
      range: userBounds.xRange ?? defaultBounds.xRange,
      zeroline: true
    },
    yaxis: {
      title: { text: 'Imaginary Part Im(λ) [Swirl Frequency]' },
      range: userBounds.yRange ?? defaultBounds.yRange,
      zeroline: true
    },
    shapes: [
      // Infinite green tint across the stable left half-plane Re(λ) < 0
      {
        type: 'rect',
        xref: 'x',
        x0: -1e5,
        x1: 0,
        yref: 'paper',
        y0: 0,
        y1: 1,
        fillcolor: 'rgba(22, 163, 74, 0.05)',
        line: { width: 0 },
        layer: 'below'
      },
      // Full-height stability boundary Re(λ) = 0
      {
        type: 'line',
        x0: 0,
        x1: 0,
        yref: 'paper',
        y0: 0,
        y1: 1,
        line: { color: '#dc2626', width: 2, dash: 'dash' }
      }
    ],
    annotations: [
      {
        xref: 'paper',
        x: 0.03,
        xanchor: 'left',
        yref: 'paper',
        y: 0.95,
        text: 'Asymptotically Stable Half-Plane (Re < 0)',
        showarrow: false,
        font: { color: '#15803d', size: 12 }
      }
    ]
  });
</script>

<PlotlyChart {data} {layout} onRangeChange={(b) => (userBounds = b)} />

{#if sim.stability}
  {@const [e1, e2] = sim.stability.eigenvalues}
  {@const j = sim.stability.jacobian}
  <div class="math-grid">
    <div class="card">
      <span>Eigenvalues λ± (Eq. 6)</span>
      <code>λ₊ = {e1.real.toFixed(4)} {e1.imaginary >= 0 ? '+' : '-'} {Math.abs(e1.imaginary).toFixed(4)}i</code>
      <code>λ₋ = {e2.real.toFixed(4)} {e2.imaginary >= 0 ? '+' : '-'} {Math.abs(e2.imaginary).toFixed(4)}i</code>
    </div>
    <div class="card">
      <span>Jacobian J* at Equilibrium (Eq. 5)</span>
      <code>[ {j[0][0].toFixed(4)},  {j[0][1].toFixed(4)} ]</code>
      <code>[ {j[1][0].toFixed(4)},  {j[1][1].toFixed(4)} ]</code>
    </div>
  </div>
{/if}

<style>
  .math-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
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
    gap: 0.3rem;
  }
  .card span {
    font-size: 0.78rem;
    color: #6b7280;
  }
  .card code {
    font-size: 0.88rem;
    font-weight: 600;
    color: #111827;
  }
</style>
