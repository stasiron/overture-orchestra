<script lang="ts">
  import SummaryLine from "$lib/components/SummaryLine.svelte";
  import { canAsk, commitSubject } from "$lib/logic/chat";
  import {
    isMerge,
    summaryAction,
    summaryLabel,
  } from "$lib/logic/commitSummary";
  import { ago } from "$lib/logic/gitLabels";
  import { findRemoteByShort } from "$lib/logic/remoteBranches";
  import { chatStore } from "$lib/stores/chat.svelte";
  import { commitPanel } from "$lib/stores/commitPanel.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { gitRemoteStore as gr } from "$lib/stores/gitRemote.svelte";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import type { GraphCommit } from "$lib/types";

  let { commit: c }: { commit: GraphCommit } = $props();

  let view = $derived(summariesStore.byKey("", c.hash));
  let action = $derived(summaryAction(view, summariesStore.enabled));
  const summarize = (force: boolean) =>
    commitPanel.selected &&
    summariesStore.requestCommit(commitPanel.selected, force);
  let askable = $derived(
    view?.state === "done" &&
      canAsk(summariesStore.enabled, !!configStore.selected?.hideAi),
  );
  function ask() {
    const sel = commitPanel.selected;
    if (sel) chatStore.open(sel.projectId, commitSubject(c, sel.repo));
  }
  function openRemote(short: string) {
    const b = findRemoteByShort(gr.overview?.branches ?? [], short);
    if (b) void gr.select(b.refName);
  }
</script>

<aside class="detail">
  <header>
    <h3>{c.subject}</h3>
    <button
      class="close"
      aria-label="Close commit details"
      onclick={() => commitPanel.close()}
    >
      ×
    </button>
  </header>
  <p class="meta">
    {c.author} · {ago(c.timeMs, gs.snapshot?.takenAtMs ?? 0)} ·
    <code title={c.hash}>{c.short}</code>
  </p>
  {#if isMerge(c)}
    <p class="merge">
      Merge commit: the summary covers all the work it brought in.
    </p>
  {/if}
  {#if c.refs.length || c.remoteRefs.length}
    <div class="refs">
      {#each c.refs as r (r)}
        <button onclick={() => gs.select(r)}>{r}</button>
      {/each}
      {#each c.remoteRefs as r (r)}
        <button class="remote" onclick={() => openRemote(r)}>{r}</button>
      {/each}
    </div>
  {/if}
  {#if action === "summarize"}
    <button class="action" onclick={() => summarize(false)}>
      {summaryLabel(c)}
    </button>
  {:else if action === "enable"}
    <button class="action" onclick={() => configStore.openSettings("general")}>
      Turn on summaries
    </button>
  {/if}
  <SummaryLine
    {view}
    wrap={true}
    canRetry={summariesStore.enabled}
    onretry={() => summarize(true)}
  />
  {#if askable}
    <button class="action" onclick={ask}>Ask about this</button>
  {/if}
</aside>

<style>
  .detail {
    width: 380px;
    flex: none;
    overflow-y: auto;
    padding: 14px 16px;
    border-left: 1px solid var(--border);
    background: var(--bg-sidebar);
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 8px;
  }
  h3 {
    margin: 0;
    font-size: 14px;
    overflow-wrap: anywhere;
  }
  .close {
    padding: 0 8px;
  }
  .meta,
  .merge {
    margin: 6px 0 0;
    font-size: 12px;
    color: var(--text-muted);
  }
  .merge {
    color: var(--text);
  }
  .refs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 8px;
  }
  .refs button {
    padding: 1px 8px;
    font:
      11px "Cascadia Mono",
      Consolas,
      monospace;
    border-radius: 999px;
    overflow-wrap: anywhere;
  }
  .refs .remote {
    color: var(--remote-text);
    border: 1px dashed var(--remote-border);
    background: var(--remote-bg);
  }
  .action {
    margin-top: 12px;
  }
</style>
