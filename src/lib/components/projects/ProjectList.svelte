<script lang="ts">
  import { waitingCount } from "$lib/logic/sessions";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";

  let {
    projects,
    selectedId,
    onselect,
    onadd,
  }: {
    projects: Project[];
    selectedId: string | null;
    onselect: (id: string) => void;
    onadd: () => void;
  } = $props();
</script>

<nav aria-label="Projects">
  <div class="head">
    <h2>Projects</h2>
    <button
      class="add"
      title="Add project"
      aria-label="Add project"
      onclick={onadd}
    >
      +
    </button>
  </div>
  {#if projects.length === 0}
    <p class="empty">No projects yet.</p>
  {/if}
  <ul>
    {#each projects as p (p.id)}
      {@const waiting = waitingCount(sessionsStore.list, p.id)}
      <li>
        <button
          class:selected={p.id === selectedId}
          style="--item-color: {p.color}"
          title={p.path}
          onclick={() => onselect(p.id)}
        >
          <span class="bar"></span>
          <span class="name">{p.name}</span>
          {#if waiting > 0}
            <span class="badge" title="{waiting} waiting for you">
              {waiting}
            </span>
          {/if}
        </button>
      </li>
    {/each}
  </ul>
</nav>

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 16px 8px 8px 16px;
  }
  h2 {
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    margin: 0;
  }
  button.add {
    width: 26px;
    height: 26px;
    padding: 0;
    justify-content: center;
    font-size: 18px;
    line-height: 1;
    border: 1px solid var(--border);
    background: var(--bg-elevated);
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
  .badge {
    margin-left: auto;
    min-width: 18px;
    padding: 0 5px;
    border-radius: 9px;
    background: var(--status-waiting);
    color: var(--accent-text);
    font-size: 11px;
    font-weight: 700;
    text-align: center;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
