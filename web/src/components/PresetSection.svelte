<script lang="ts">
  interface PresetItem {
    id: string;
    name: string;
    subtitle: string;
    meta: string;
  }

  interface Props {
    title: string;
    items: PresetItem[];
    activeId: string | null;
    onSelect: (id: string) => void;
  }

  let { title, items, activeId, onSelect }: Props = $props();
</script>

<section class="preset-section">
  <h3>{title}</h3>
  <div class="preset-list">
    {#each items as item (item.id)}
      <button
        type="button"
        class="preset-card"
        class:active={activeId === item.id}
        aria-pressed={activeId === item.id}
        onclick={() => onSelect(item.id)}
      >
        <div class="card-top">
          <span class="name">{item.name}</span>
          <span class="meta">{item.meta}</span>
        </div>
        <span class="subtitle">{item.subtitle}</span>
      </button>
    {/each}
  </div>
</section>

<style>
  .preset-section {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  h3 {
    margin: 0;
    font-size: 0.78rem;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: #6b7280;
  }

  .preset-list {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  .preset-card {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    width: 100%;
    padding: 0.6rem 0.75rem;
    text-align: left;
    background: #f9fafb;
    border: 1px solid #e5e7eb;
    border-radius: 8px;
    cursor: pointer;
    transition: border-color 0.15s, background-color 0.15s;
  }

  .preset-card:hover {
    background: #f3f4f6;
    border-color: #d1d5db;
  }

  .preset-card.active {
    background: #eff6ff;
    border-color: #1d4ed8;
  }

  .card-top {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 0.5rem;
  }

  .name {
    font-size: 0.86rem;
    font-weight: 600;
    color: #111827;
  }

  .preset-card.active .name {
    color: #1e40af;
  }

  .meta {
    font-size: 0.73rem;
    font-family: ui-monospace, monospace;
    color: #4b5563;
    white-space: nowrap;
  }

  .subtitle {
    font-size: 0.75rem;
    color: #6b7280;
  }
</style>
