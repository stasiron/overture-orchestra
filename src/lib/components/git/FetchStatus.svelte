<script lang="ts">
  import { fetchStatusView } from "$lib/logic/autoFetch";
  import { autoFetchStore as af } from "$lib/stores/autoFetch.svelte";
  import { gitRemoteStore as gr } from "$lib/stores/gitRemote.svelte";
  import { gitWorkStore as gw } from "$lib/stores/gitWork.svelte";

  let { projectId }: { projectId: string } = $props();

  let hasRemote = $derived((gw.status?.remotes.length ?? 0) > 0);
  let view = $derived.by(() => {
    if (!hasRemote) return null;
    const st = af.stateOf(projectId);
    const lastFetchMs =
      Math.max(gr.overview?.lastFetchMs ?? 0, st.lastFetchMs ?? 0) || null;
    return fetchStatusView({ ...st, lastFetchMs });
  });
</script>

{#if view}
  <span class="fetch-info" class:err={view.isError} title={view.hint}>
    {view.text}
  </span>
{/if}

<style>
  .fetch-info {
    font-size: 11px;
    color: var(--text-muted);
    max-width: 240px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fetch-info.err {
    color: var(--danger);
  }
</style>
