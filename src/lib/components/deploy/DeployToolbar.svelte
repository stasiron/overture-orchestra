<script lang="ts">
  import { githubBadge } from "$lib/logic/gitLabels";
  import { repoLabel } from "$lib/logic/repos";
  import { deployStore as ds } from "$lib/stores/deploy.svelte";

  let badge = $derived(githubBadge(ds.overview?.github ?? null));
</script>

<div class="toolbar">
  {#if ds.repos.length > 1}
    <div class="segmented" role="group" aria-label="Repository">
      {#each ds.repos as r (r)}
        <button class:on={ds.repo === r} onclick={() => ds.chooseRepo(r)}>
          {repoLabel(r)}
        </button>
      {/each}
    </div>
  {/if}
  <button onclick={() => ds.refresh(true)} disabled={ds.loading}>
    {ds.loading ? "Refreshing…" : "Refresh"}
  </button>
  <span class="spacer"></span>
  <span class="gh" class:ok={badge.ok} title={badge.hint}>{badge.text}</span>
</div>

<style>
  .toolbar {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .spacer {
    flex: 1;
  }
  .gh {
    font-size: 12px;
    padding: 2px 10px;
    border-radius: 999px;
    color: var(--text-muted);
    background: var(--bg-elevated);
  }
  .gh.ok {
    color: var(--state-done);
  }
</style>
