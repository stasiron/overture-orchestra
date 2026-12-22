<script lang="ts">
  import { ago } from "$lib/logic/gitLabels";
  import {
    remoteDisplayName,
    remoteDistance,
    shortRefName,
    splitRemoteBranches,
  } from "$lib/logic/remoteBranches";
  import { gitRemoteStore as gr } from "$lib/stores/gitRemote.svelte";
  import type { RemoteBranch, RemoteOverview } from "$lib/types-git-remote";

  let { overview, now }: { overview: RemoteOverview | null; now: number } =
    $props();

  let showMerged = $state(false);
  let groups = $derived(splitRemoteBranches(overview?.branches ?? []));
  let baseHint = $derived(
    `Commits ahead / behind ${shortRefName(overview?.base ?? null) || "server default"}`,
  );
</script>

{#snippet branchRow(b: RemoteBranch)}
  <button
    class="row"
    class:on={gr.selected === b.refName}
    class:merged={b.merged}
    title={b.lastCommit.subject}
    onclick={() => gr.select(gr.selected === b.refName ? null : b.refName)}
  >
    <span class="name">{remoteDisplayName(b)}</span>
    {#if remoteDistance(b)}<span class="dist" title={baseHint}>
        {remoteDistance(b)}
      </span>{/if}
    {#if b.local}<span class="tag local" title="Local branch: {b.local}">
        local{b.local !== b.name ? `: ${b.local}` : ""}
      </span>{/if}
    {#if b.merged}<span class="tag done">merged</span>{/if}
    <span class="meta">
      {b.lastCommit.author} · {ago(b.lastCommit.timeMs, now)}
    </span>
  </button>
{/snippet}

{#if overview && overview.branches.length > 0}
  <section class="server" aria-label="Branches on the server">
    <h4>On the server ({overview.branches.length})</h4>
    <div class="list" role="list">
      {#each groups.active as b (b.refName)}
        <div role="listitem">{@render branchRow(b)}</div>
      {/each}
      {#if groups.merged.length > 0}
        <button
          class="toggle"
          aria-expanded={showMerged}
          onclick={() => (showMerged = !showMerged)}
        >
          {showMerged ? "▾" : "▸"} Merged ({groups.merged.length})
        </button>
        {#if showMerged}
          {#each groups.merged as b (b.refName)}
            <div role="listitem">{@render branchRow(b)}</div>
          {/each}
        {/if}
      {/if}
    </div>
  </section>
{/if}

<style>
  .server {
    margin-top: 14px;
  }
  h4 {
    margin: 0 10px 4px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .row,
  .toggle {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 5px 10px;
    border: none;
    border-radius: var(--radius);
    background: none;
    text-align: left;
    font-size: 13px;
  }
  .toggle {
    margin-top: 4px;
    font-size: 12px;
    color: var(--text-muted);
  }
  .row:hover,
  .toggle:hover {
    background: var(--bg-hover);
  }
  .row.on {
    background: var(--bg-selected);
  }
  .merged .name {
    color: var(--text-muted);
  }
  .name {
    font-family: "Cascadia Mono", Consolas, monospace;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }
  .dist,
  .tag,
  .meta {
    flex: none;
    font-size: 11px;
    color: var(--text-muted);
    white-space: nowrap;
  }
  .dist {
    font-variant-numeric: tabular-nums;
  }
  .tag {
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--bg-elevated);
  }
  .local {
    color: var(--remote-text);
    background: var(--remote-bg);
  }
  .done {
    color: var(--state-done);
  }
  .meta {
    margin-left: auto;
  }
</style>
