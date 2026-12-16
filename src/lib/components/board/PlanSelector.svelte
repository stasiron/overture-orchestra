<script lang="ts">
  import { progress } from "$lib/logic/board";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
</script>

<nav class="plans" aria-label="Plans">
  {#each ps.plans as p (p.id)}
    {@const pr = progress(p)}
    <button
      class="plan"
      class:on={ps.plan?.id === p.id}
      title={p.file}
      onclick={() => (ps.selectedId = p.id)}
    >
      <span class="top">
        <strong>{p.title}</strong>
        {#if p.errors.length}<span class="err" title="The plan file has errors">
            !
          </span>{/if}
        {#if p.status}<span class="status">
            {p.status.replace("_", " ")}
          </span>{/if}
      </span>
      <span class="bar">
        <span
          class="fill"
          style="width: {pr.total ? (100 * pr.done) / pr.total : 0}%"
        ></span>
      </span>
      <small>{pr.done}/{pr.total} steps</small>
    </button>
  {/each}
</nav>

<style>
  .plans {
    display: flex;
    gap: 8px;
    overflow-x: auto;
    padding-bottom: 4px;
  }
  .plan {
    flex: none;
    width: 220px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    text-align: left;
    border-radius: var(--radius-lg);
    background: var(--bg-elevated);
  }
  .plan.on {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 10%, var(--bg-elevated));
  }
  .top {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    align-items: baseline;
  }
  strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .err {
    flex: none;
    font-weight: 700;
    color: var(--danger);
  }
  .status {
    flex: none;
    font-size: 10px;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }
  .bar {
    height: 4px;
    border-radius: 2px;
    background: var(--meter-track);
    overflow: hidden;
  }
  .fill {
    display: block;
    height: 100%;
    background: var(--state-done);
  }
  small {
    color: var(--text-muted);
    font-size: 11px;
  }
</style>
