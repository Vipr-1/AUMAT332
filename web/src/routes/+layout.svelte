<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { createSimContext } from '#lib/sim.svelte.ts';
  import SimControls from '#components/SimControls.svelte';

  let { children } = $props();

  const sim = createSimContext();

  onMount(() => {
    sim.initWasm();
  });

  const navLinks = [
    { href: '/', short: 'Phase', label: '1. Phase Portrait' },
    { href: '/trajectory', short: 'Trajectory', label: '2. Trajectory y(x)' },
    { href: '/shift', short: 'Shift Δy', label: '3. Magnus Shift Δy(x)' }
  ];
</script>

<main class="container">
  <header class="topbar">
    <div class="title-block">
      <h1>Magnus Effect 6-DOF</h1>
      <p class="subtitle">Interactive Ballistics &amp; Phase Simulator</p>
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

  <SimControls
    bind:windZ={sim.windZ}
    bind:elevDeg={sim.elevDeg}
    bind:activeTwist={sim.activeTwist}
    bind:activeHand={sim.activeHand}
  />

  <section class="view">
    {@render children()}
  </section>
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
    max-width: 1100px;
    margin: 0 auto;
    padding: 0.75rem;
  }

  .topbar {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    margin-bottom: 0.85rem;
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

  .tabs {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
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
</style>
