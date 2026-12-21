<script lang="ts">
  import { NODE_COLORS } from "$lib/logic/gitMini";
  import { treePrefixes, type MiniTree } from "$lib/logic/gitMiniTree";

  let { tree, onopen }: { tree: MiniTree; onopen: () => void } = $props();

  let prefixes = $derived(treePrefixes(tree.rows));
</script>

{#if tree.rows.length}
  <div class="tree">
    {#each tree.rows as row, i (row.key)}
      <button
        type="button"
        class="row"
        class:root={row.depth === 0}
        title={row.title}
        onclick={onopen}
      >
        {#if prefixes[i]}
          <span class="guide" aria-hidden="true">{prefixes[i]}</span>
        {/if}
        {#if row.state}
          <span class="dot" style:background={NODE_COLORS[row.state]}></span>
        {:else if row.depth > 0}
          <span class="dot muted"></span>
        {/if}
        <span class="name">{row.name}</span>
      </button>
    {/each}
    {#if tree.more > 0}
      <button
        type="button"
        class="more"
        title={`${tree.more} more in Git`}
        onclick={onopen}
      >
        +{tree.more}
      </button>
    {/if}
  </div>
{:else}
  <p class="empty">No active branches</p>
{/if}

<style>
  .tree {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 4px;
    width: 100%;
    min-width: 0;
    border: none;
    background: transparent;
    padding: 1px 3px;
    border-radius: 4px;
    text-align: left;
    font:
      11px/1.35 "Cascadia Mono",
      Consolas,
      monospace;
    color: var(--text);
  }
  .row:hover {
    background: var(--bg-elevated);
  }
  .row.root {
    color: var(--text-muted);
  }
  .guide {
    flex: none;
    white-space: pre;
    color: var(--dep-line);
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex: none;
  }
  .dot.muted {
    background: var(--dep-line);
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }
  .more {
    align-self: flex-start;
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 11px;
    padding: 0 4px;
    margin-top: 2px;
  }
  .more:hover {
    background: var(--bg-elevated);
    color: var(--text);
  }
  .empty {
    margin: 0;
    font-size: 11px;
    color: var(--text-muted);
  }
</style>
