<script lang="ts">
  import type { Kind } from "$lib/types-learning";

  let {
    title,
    kinds,
    selectedId,
    onpick,
  }: {
    title: string;
    kinds: Kind[];
    selectedId: string | null;
    onpick: (id: string) => void;
  } = $props();
</script>

<section class="step">
  <h3>{title}</h3>
  <div class="kinds">
    {#each kinds as item (item.id)}
      <button
        type="button"
        class:on={selectedId === item.id}
        aria-pressed={selectedId === item.id}
        onclick={() => onpick(item.id)}
      >
        {item.label}
      </button>
    {/each}
  </div>
</section>

<style>
  .step {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h3 {
    margin: 0;
    font-size: 16px;
  }
  .kinds {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  button.on {
    border-color: var(--accent);
    background: var(--bg-selected);
  }
</style>
