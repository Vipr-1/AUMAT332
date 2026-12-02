<script lang="ts">
  import type { Data, Layout } from 'plotly.js-dist-min';
  import { useSimContext } from '#lib/sim.svelte.ts';
  import PlotlyChart from '#components/PlotlyChart.svelte';

  const sim = useSimContext();

  let data = $derived.by<Data[]>(() => {
    const eigs = sim.stability?.eigenvalues;
    if (!eigs) return [];

    return [
      {
        x: [eigs[0].real, eigs[1].real],
        y: [eigs[0].imaginary, eigs[1].imaginary],
        mode: 'markers+text',
        text: ['λ₊', 'λ₋'],
        textposition: ['top right', 'bottom right'],
        marker: {
          color: sim.stabilityKind === 'AttractingSpiral' ? '#7c3aed' : '#1d4ed8',
          size: 13
        },
        name: 'Jacobian Eigenvalues λ±'
      }
    ];
  });

  let layout = $derived<Partial<Layout>>({
    title: { text: 'Jacobian Eigenvalues in the Complex Plane (Re(λ) < 0 Always)' },
    xaxis: { title: { text: 'Real Part Re(λ) [Decay Rate]' }, range: [-1.5, 0.25], zeroline: true },
    yaxis: { title: { text: 'Imaginary Part Im(λ) [Swirl Frequency]' }, range: [-1.0, 1.0], zeroline: true },
    shapes: [
      {
        type: 'line',
        x0: 0,
        x1: 0,
        y0: -1.0,
        y1: 1.0,
        line: { color: '#dc2626', width: 2, dash: 'dash' }
      }
    ],
    annotations: [
      {
        x: -0.75,
        y: 0.85,
        text: 'Asymptotically Stable Half-Plane (Re < 0)',
        showarrow: false,
        font: { color: '#15803d', size: 12 }
      }
    ]
  });
</script>

<PlotlyChart {data} {layout} />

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
