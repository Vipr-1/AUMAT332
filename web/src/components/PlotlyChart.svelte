<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import type { Data, Layout, Datum, Config } from 'plotly.js-dist-min';

  type PlotlyLib = typeof import('plotly.js-dist-min').default;

  export interface AxisBounds {
    xRange?: [number, number];
    yRange?: [number, number];
  }

  interface Props {
    data: Data[];
    layout: Partial<Layout>;
    onRangeChange?: (bounds: AxisBounds) => void;
  }

  let { data, layout, onRangeChange }: Props = $props();

  let plotDiv: HTMLDivElement;
  let Plotly: PlotlyLib | null = $state(null);
  let isMobile = $state(false);
  let listenersAttached = false;
  let isDragging = false;
  let rafPending = false;
  let latestBounds: AxisBounds = {};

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

  function emitBounds(ev: Record<string, unknown>, dragging: boolean) {
    if (!onRangeChange) return;
    isDragging = dragging;

    if (ev['xaxis.autorange'] || ev['yaxis.autorange']) {
      latestBounds = {};
    } else {
      const x0 = ev['xaxis.range[0]'] as number | undefined;
      const x1 = ev['xaxis.range[1]'] as number | undefined;
      const y0 = ev['yaxis.range[0]'] as number | undefined;
      const y1 = ev['yaxis.range[1]'] as number | undefined;

      const xArr = ev['xaxis.range'] as [number, number] | undefined;
      const yArr = ev['yaxis.range'] as [number, number] | undefined;

      const nextX: [number, number] | undefined =
        x0 !== undefined && x1 !== undefined ? [x0, x1] : xArr;
      const nextY: [number, number] | undefined =
        y0 !== undefined && y1 !== undefined ? [y0, y1] : yArr;

      latestBounds = {
        xRange: nextX ?? latestBounds.xRange,
        yRange: nextY ?? latestBounds.yRange
      };
    }

    if (!rafPending) {
      rafPending = true;
      requestAnimationFrame(() => {
        rafPending = false;
        onRangeChange(latestBounds);
      });
    }
  }

  // 1. Lightweight trace-only update while dragging so Plotly's camera state is untouched
  $effect(() => {
    if (!Plotly || !plotDiv || !data || !isDragging) return;
    const xs = data.map((t) => ('x' in t && Array.isArray(t.x) ? t.x : [])) as Datum[][];
    const ys = data.map((t) => ('y' in t && Array.isArray(t.y) ? t.y : [])) as Datum[][];
    Plotly.restyle(plotDiv, { x: xs, y: ys });
  });

  // 2. Full Plotly.react only when NOT mid-drag (initial render, slider edits, or after drag ends)
  $effect(() => {
    if (!Plotly || !plotDiv || !data) return;
    if (untrack(() => isDragging)) return;

    const responsiveLayout: Partial<Layout> = {
      ...layout,
      uirevision: 'keep-zoom',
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
      displayModeBar: !isMobile,
      doubleClick: 'reset'
    };

    Plotly.react(plotDiv, data, responsiveLayout, config).then(() => {
      if (listenersAttached || !onRangeChange) return;
      listenersAttached = true;

      const el = plotDiv as unknown as {
        on: (ev: string, fn: (e: Record<string, unknown>) => void) => void;
      };

      el.on('plotly_relayouting', (ev) => emitBounds(ev, true));
      el.on('plotly_relayout', (ev) => emitBounds(ev, false));
    });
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
