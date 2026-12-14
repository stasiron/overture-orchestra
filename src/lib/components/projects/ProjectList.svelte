<script lang="ts">
  import type { Project } from "$lib/types";

  let {
    projects,
    selectedId,
    onselect,
  }: {
    projects: Project[];
    selectedId: string | null;
    onselect: (id: string) => void;
  } = $props();
</script>

<nav aria-label="Projects">
  <h2>Projects</h2>
  {#if projects.length === 0}
    <p class="empty">No projects yet. Add one in Settings.</p>
  {/if}
  <ul>
    {#each projects as p (p.id)}
      <li>
        <button
          class:selected={p.id === selectedId}
          style="--item-color: {p.color}"
          title={p.path}
          onclick={() => onselect(p.id)}
        >
          <span class="bar"></span>
          <span class="name">{p.name}</span>
        </button>
      </li>
    {/each}
  </ul>
</nav>

<style>
  h2 {
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    margin: 16px 16px 8px;
  }
  .empty {
    color: var(--text-muted);
    margin: 0 16px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0 8px;
  }
  button {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    border: none;
    background: transparent;
    padding: 6px 8px;
    text-align: left;
  }
  button:hover {
    background: var(--bg-hover);
  }
  button.selected {
    background: var(--bg-selected);
  }
  .bar {
    width: 4px;
    height: 20px;
    border-radius: 2px;
    background: var(--item-color);
    flex-shrink: 0;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
