<script lang="ts">
  import { onMount } from 'svelte';
  import type { Data, Layout, Config } from 'plotly.js-dist-min';

  type PlotlyLib = typeof import('plotly.js-dist-min').default;

  interface Props {
    data: Data[];
    layout: Partial<Layout>;
  }

  let { data, layout }: Props = $props();

  let plotDiv: HTMLDivElement;
  let Plotly: PlotlyLib | null = $state(null);
  let isMobile = $state(false);

  onMount(() => {
    const mq = window.matchMedia('(max-width: 639px)');
    isMobile = mq.matches;
    const onChange = (e: MediaQueryListEvent) => (isMobile = e.matches);
    mq.addEventListener('change', onChange);

    import('plotly.js-dist-min').then((mod) => {
      Plotly = mod.default;
    });

    return () => mq.removeEventListener('change', onChange);
  });

  $effect(() => {
    if (!Plotly || !plotDiv || !data) return;

    const responsiveLayout: Partial<Layout> = {
      ...layout,
      autosize: true,
      dragmode: isMobile ? false : 'zoom',
      font: { size: isMobile ? 11 : 12 },
      margin: isMobile
        ? { l: 44, r: 12, t: 38, b: 40 }
        : { l: 55, r: 20, t: 45, b: 45 },
      legend: {
        orientation: 'h',
        y: isMobile ? -0.28 : -0.2,
        font: { size: isMobile ? 10 : 12 }
      }
    };

    const config: Partial<Config> = {
      responsive: true,
      displaylogo: false,
      displayModeBar: !isMobile
    };

    Plotly.react(plotDiv, data, responsiveLayout, config);
  });
</script>

<div bind:this={plotDiv} class="plot"></div>

<style>
  .plot {
    width: 100%;
    height: clamp(360px, 58vh, 540px);
    border: 1px solid #e5e7eb;
    border-radius: 10px;
    background: #fff;
    overflow: hidden;
  }
</style>
