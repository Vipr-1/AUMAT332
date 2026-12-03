<script lang="ts">
  import { onMount, tick } from 'svelte';
  import type { Snippet } from 'svelte';

  interface Props {
    value: number;
    min: number;
    max: number;
    step: number;
    unit?: string;
    decimals?: number;
    formatValue?: (val: number) => string;
    children: Snippet;
  }

  let {
    value = $bindable(),
    min,
    max,
    step,
    unit = '',
    decimals = 2,
    formatValue,
    children
  }: Props = $props();

  let editing = $state(false);
  let draft = $state('');
  let inputEl: HTMLInputElement | null = $state(null);
  let isTouchOrMobile = $state(false);

  onMount(() => {
    const mq = window.matchMedia('(max-width: 767px), (pointer: coarse)');
    isTouchOrMobile = mq.matches;
    const onChange = (e: MediaQueryListEvent) => (isTouchOrMobile = e.matches);
    mq.addEventListener('change', onChange);
    return () => mq.removeEventListener('change', onChange);
  });

  let displayText = $derived(
    formatValue
      ? formatValue(value)
      : `${value.toFixed(decimals)}${unit ? ` ${unit}` : ''}`
  );

  async function startEditing() {
    draft = String(Number(value.toFixed(Math.max(decimals, 4))));
    editing = true;
    await tick();
    inputEl?.focus();
    inputEl?.select();
  }

  function commitEdit() {
    if (!editing) return;
    const parsed = parseFloat(draft);
    if (!Number.isNaN(parsed) && Number.isFinite(parsed)) {
      value = Math.min(max, Math.max(min, parsed));
    }
    editing = false;
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      e.preventDefault();
      commitEdit();
    } else if (e.key === 'Escape') {
      e.preventDefault();
      editing = false;
    }
  }
</script>

<div class="slider-field">
  <span class="label-row">
    <span>{@render children()}</span>

    {#if editing}
      <input
        bind:this={inputEl}
        class="inline-number"
        type="number"
        inputmode="decimal"
        {min}
        {max}
        step="any"
        bind:value={draft}
        onblur={commitEdit}
        onkeydown={handleKeydown}
        aria-label="Enter exact numeric value"
      />
    {:else}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <strong
        class="editable-val"
        title={isTouchOrMobile ? 'Tap to edit value' : 'Double-click to edit value'}
        onclick={() => {
          if (isTouchOrMobile) startEditing();
        }}
        ondblclick={() => {
          if (!isTouchOrMobile) startEditing();
        }}
      >
        {displayText}
      </strong>
    {/if}
  </span>

  <input type="range" {min} {max} {step} bind:value />
</div>

<style>
  .slider-field {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
    font-size: 0.85rem;
    color: #374151;
  }

  .label-row {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }

  .editable-val {
    cursor: text;
    border-bottom: 1px dashed transparent;
    transition: border-color 0.15s, color 0.15s;
  }

  .editable-val:hover {
    color: #1d4ed8;
    border-bottom-color: #93c5fd;
  }

  .inline-number {
    width: 5.5rem;
    padding: 0 0.3rem;
    font-family: inherit;
    font-size: 16px; /* Prevents iOS Safari auto-zoom */
    font-weight: 700;
    text-align: right;
    color: #111827;
    background: #fff;
    border: 1px solid #2563eb;
    border-radius: 4px;
    outline: none;
  }

  @media (min-width: 768px) {
    .inline-number {
      font-size: 0.85rem;
    }
  }

  input[type='range'] {
    width: 100%;
    height: 30px;
    margin: 0;
    accent-color: #1d4ed8;
    cursor: pointer;
  }
</style>
