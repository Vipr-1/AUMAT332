<script lang="ts">
  import { onMount } from 'svelte';
  import type { Data, Layout, Config } from 'plotly.js-dist-min';

  type PlotlyLib = typeof import('plotly.js-dist-min').default;

  interface Props {
    data: Data[];
    layout: Partial<Layout>;
    config?: Partial<Config>;
  }

  let { data, layout, config = { responsive: true, displaylogo: false } }: Props = $props();

  let plotDiv: HTMLDivElement;
  let Plotly: PlotlyLib | null = $state(null);

  onMount(async () => {
    const mod = await import('plotly.js-dist-min');
    Plotly = mod.default ?? mod;
  });

  $effect(() => {
    if (Plotly && plotDiv && data) {
      Plotly.react(plotDiv, data, layout, config);
    }
  });
</script>

<div bind:this={plotDiv} class="plot"></div>

<style>
  .plot {
    width: 100%;
    height: 380px;
    border: 1px solid #e5e7eb;
    border-radius: 8px;
    background: #fff;
    overflow: hidden;
  }
</style>
