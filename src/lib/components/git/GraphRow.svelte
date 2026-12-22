<script lang="ts">
  import { ago, workText } from "$lib/logic/gitLabels";
  import type { GraphNode } from "$lib/logic/graphLayout";
  import { findRemoteByShort, remoteShortRef } from "$lib/logic/remoteBranches";
  import { commitPanel } from "$lib/stores/commitPanel.svelte";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { gitRemoteStore as gr } from "$lib/stores/gitRemote.svelte";

  let { node, now }: { node: GraphNode; now: number } = $props();

  let c = $derived(node.commit);
  let branches = $derived(gs.snapshot?.branches ?? []);
  let selectedRemote = $derived(
    gr.selectedBranch ? remoteShortRef(gr.selectedBranch) : "",
  );
  const info = (name: string) => branches.find((b) => b.name === name);
  function pickRemote(short: string) {
    const b = findRemoteByShort(gr.overview?.branches ?? [], short);
    if (b) void gr.select(gr.selected === b.refName ? null : b.refName);
  }
</script>

<div
  class="row"
  class:merge={c.parents.length > 1}
  class:on={commitPanel.selected?.hash === c.hash ||
    c.refs.includes(gs.selected ?? "") ||
    (selectedRemote !== "" && c.remoteRefs.includes(selectedRemote))}
>
  {#each c.refs as r (r)}
    {@const b = info(r)}
    <button
      class="ref"
      class:current={b?.isCurrent}
      style="--c: var(--lane-{node.color})"
      title={b?.task
        ? `Step #${b.task.step}${b.task.stepTitle ? `: ${b.task.stepTitle}` : ""}`
        : r}
      onclick={() => gs.select(gs.selected === r ? null : r)}
    >
      {r}{b?.task ? ` · #${b.task.step}` : ""}{b?.uncommitted
        ? ` · ${workText(b)}`
        : ""}{b?.conflict.state === "conflicts" || b?.conflictsWith.length
        ? " ⚠"
        : ""}
    </button>
  {/each}
  {#each c.remoteRefs as r (r)}
    <button
      class="ref remote"
      class:selected={selectedRemote === r}
      title="On the server: {r}"
      onclick={() => pickRemote(r)}
    >
      {r}
    </button>
  {/each}
  <button
    class="subject"
    title={c.hash}
    aria-pressed={commitPanel.selected?.hash === c.hash}
    onclick={() => commitPanel.toggle(c.hash)}
  >
    {c.subject}
  </button>
  <small>{c.author} · {ago(c.timeMs, now)} · {c.short}</small>
</div>

<style>
  .row {
    height: var(--row-h);
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px 0 0;
    font-size: 12px;
    white-space: nowrap;
    border-radius: var(--radius);
  }
  .row.on {
    background: var(--bg-selected);
  }
  .merge .subject {
    color: var(--text-muted);
  }
  .ref {
    flex: none;
    padding: 1px 8px;
    font:
      11px "Cascadia Mono",
      Consolas,
      monospace;
    color: var(--c);
    border: 1px solid var(--c);
    border-radius: 999px;
    background: color-mix(in srgb, var(--c) 12%, transparent);
  }
  .ref.current {
    font-weight: 700;
  }
  .ref.remote {
    color: var(--remote-text);
    border: 1px dashed var(--remote-border);
    background: var(--remote-bg);
  }
  .ref.remote.selected {
    color: var(--text);
    border-color: var(--accent);
  }
  .subject {
    padding: 0;
    border: none;
    background: none;
    font: inherit;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  small {
    flex: none;
    margin-left: auto;
    color: var(--text-muted);
  }
</style>
