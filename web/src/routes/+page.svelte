<script lang="ts">
  import { useSimContext } from '#lib/sim.svelte.ts';
  import { buildPhasePlot } from '#lib/charts.ts';
  import PlotlyChart from '#lib/components/PlotlyChart.svelte';

  const sim = useSimContext();
  const plot = $derived(sim.field ? buildPhasePlot(sim.field, sim.activeTwist) : null);
</script>

{#if plot}
  <PlotlyChart data={plot.data} layout={plot.layout} />
{:else}
  <p>Loading WebAssembly solver...</p>
{/if}
