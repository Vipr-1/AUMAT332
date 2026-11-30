<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { createSimContext } from '#lib/sim.svelte.ts';
  import SimControls from '#lib/components/SimControls.svelte';

  let { children } = $props();

  const sim = createSimContext();

  onMount(() => {
    sim.initWasm();
  });

  const navLinks = [
    { href: '/', label: '1. Phase Portrait' },
    { href: '/trajectory', label: '2. Trajectory y(x)' },
    { href: '/shift', label: '3. Magnus Shift Δy(x)' }
  ];
</script>

<main class="container">
  <header class="topbar">
    <h1>Magnus Effect 6-DOF Projectile Simulator</h1>
    <nav class="tabs">
      {#each navLinks as link}
        <a href={link.href} class:active={page.url.pathname === link.href}>
          {link.label}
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
  .container {
    max-width: 1100px;
    margin: 0 auto;
    padding: 1.5rem;
    font-family: system-ui, -apple-system, sans-serif;
  }
  .topbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    margin-bottom: 1rem;
  }
  h1 {
    font-size: 1.35rem;
    margin: 0;
  }
  .tabs {
    display: flex;
    gap: 0.5rem;
  }
  .tabs a {
    padding: 0.45rem 0.9rem;
    border-radius: 6px;
    border: 1px solid #d1d5db;
    text-decoration: none;
    color: #374151;
    font-size: 0.9rem;
    font-weight: 500;
  }
  .tabs a.active {
    background: #1d4ed8;
    border-color: #1d4ed8;
    color: #fff;
  }
</style>
