<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { createSimContext } from '#lib/sim.svelte.ts';
  import SimControls from '#components/SimControls.svelte';
  import PresetDrawer from '#components/PresetDrawer.svelte';

  let { children } = $props();

  const sim = createSimContext();
  let presetsOpen = $state(false);

  onMount(() => {
    sim.initWasm();
  });

  const navLinks = [
    { href: '/', short: 'Trajectory', label: 'Trajectory y(x)' },
    { href: '/phase', short: 'Phase', label: 'Phase Portrait' },
    { href: '/branch', short: 'Branch', label: 'Node-Spiral Branch' },
    { href: '/eigenvalues', short: 'Eigenvalues', label: 'Eigenvalue Plane' }
  ];
</script>

<main class="container">
  <header class="topbar">
    <div class="title-row">
      <div class="title-block">
        <h1>Dynamical Systems: The Magnus Effect</h1>
        <p class="subtitle">Quadratic Drag &amp; Spin Phase Simulator</p>
      </div>

      <button
        type="button"
        class="presets-trigger"
        onclick={() => (presetsOpen = true)}
      >
        Presets
      </button>
    </div>

    <nav class="tabs" aria-label="Simulation views">
      {#each navLinks as link}
        <a href={link.href} class:active={page.url.pathname === link.href}>
          <span class="label-full">{link.label}</span>
          <span class="label-short">{link.short}</span>
        </a>
      {/each}
    </nav>
  </header>

  <div class="workspace">
    <PresetDrawer bind:mobileOpen={presetsOpen} />

    <div class="content">
      <SimControls
        bind:speed0={sim.speed0}
        bind:angleDeg={sim.angleDeg}
        bind:revPerSec={sim.revPerSec}
        bind:airDensity={sim.airDensity}
        bind:dragCoeff={sim.dragCoeff}
        bind:radius={sim.radius}
        bind:mass={sim.mass}
        bind:gravity={sim.gravity}
        dragC={sim.dragC}
        spinS={sim.spinS}
        beta={sim.beta}
        criticalBeta={sim.criticalBeta}
        stabilityKind={sim.stabilityKind}
      />

      <section class="view">
        {@render children()}
      </section>
    </div>
  </div>
</main>

<style>
  :global(*),
  :global(*::before),
  :global(*::after) {
    box-sizing: border-box;
  }

  :global(body) {
    margin: 0;
    background: #f3f4f6;
    color: #111827;
    font-family: system-ui, -apple-system, sans-serif;
    -webkit-text-size-adjust: 100%;
  }

  .container {
    max-width: 1360px;
    margin: 0 auto;
    padding: 0.75rem;
  }

  .topbar {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    margin-bottom: 0.85rem;
  }

  .title-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
  }

  h1 {
    font-size: 1.2rem;
    margin: 0;
    line-height: 1.2;
  }

  .subtitle {
    margin: 0.15rem 0 0;
    font-size: 0.8rem;
    color: #6b7280;
  }

  .presets-trigger {
    padding: 0.45rem 0.8rem;
    border-radius: 8px;
    border: 1px solid #d1d5db;
    background: #fff;
    color: #1f2937;
    font-size: 0.85rem;
    font-weight: 600;
    cursor: pointer;
    white-space: nowrap;
  }

  .tabs {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 0.35rem;
    background: #e5e7eb;
    padding: 0.25rem;
    border-radius: 10px;
  }

  .tabs a {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 40px;
    padding: 0.4rem 0.5rem;
    border-radius: 8px;
    text-decoration: none;
    color: #374151;
    font-size: 0.85rem;
    font-weight: 600;
    text-align: center;
    transition: background-color 0.15s, color 0.15s;
  }

  .tabs a.active {
    background: #1d4ed8;
    color: #fff;
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.12);
  }

  .label-full {
    display: none;
  }

  .workspace {
    display: block;
  }

  .content {
    min-width: 0; /* Prevents Plotly charts from overflowing grid tracks */
  }

  @media (min-width: 640px) {
    .container {
      padding: 1.5rem;
    }
    .topbar {
      flex-direction: row;
      align-items: center;
      justify-content: space-between;
    }
    h1 {
      font-size: 1.4rem;
    }
    .tabs {
      display: flex;
      background: transparent;
      padding: 0;
      gap: 0.5rem;
    }
    .tabs a {
      border: 1px solid #d1d5db;
      background: #fff;
      padding: 0.45rem 0.9rem;
    }
    .tabs a.active {
      border-color: #1d4ed8;
    }
    .label-short {
      display: none;
    }
    .label-full {
      display: inline;
    }
  }

    @media (min-width: 960px) {
        .presets-trigger {
        display: none;
        }
        .workspace {
        position: relative;
        display: grid;
        grid-template-columns: 270px minmax(0, 1fr);
        gap: 1.25rem;
        align-items: start;
        }
        .content {
        grid-column: 2;
        }
    }
</style>
