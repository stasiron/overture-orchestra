<script lang="ts">
  import SummaryLine from "$lib/components/SummaryLine.svelte";
  import { ago } from "$lib/logic/gitLabels";
  import { canSummarize } from "$lib/logic/summary";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import type { BranchInfo, Project } from "$lib/types";
  import BranchActions from "./BranchActions.svelte";
  import BranchConflicts from "./BranchConflicts.svelte";
  import CommitList from "./CommitList.svelte";

  let { branch: b, project }: { branch: BranchInfo; project: Project } =
    $props();
  let now = $derived(gs.snapshot?.takenAtMs ?? 0);
  let current = $derived(b.isCurrent ? { project, head: b.head } : undefined);
  // prettier-ignore
  const sources = { registry: "set by 2O", heuristic: "guessed from history", none: "" };
</script>

<aside class="detail">
  <header>
    <h3>{b.name}</h3>
    <button
      class="close"
      aria-label="Close branch details"
      onclick={() => gs.select(null)}
    >
      ×
    </button>
  </header>
  {#if b.base}
    <p class="meta">
      from <code>{b.base}</code> ({sources[b.baseSource]}) · +{b.aheadBase} −{b.behindBase}
    </p>
  {:else}
    <p class="meta">Default branch</p>
  {/if}
  {#if b.task}
    <p class="meta">
      Step #{b.task.step} of {b.task.planId}{b.task.stepTitle
        ? `: ${b.task.stepTitle}`
        : ""}
    </p>
  {/if}
  <BranchActions branch={b} {project} />
  <BranchConflicts branch={b} />
  <SummaryLine
    view={summariesStore.of(b)}
    wrap={true}
    canRetry={canSummarize(b) && summariesStore.enabled}
    onretry={() =>
      gs.projectId && summariesStore.retry(gs.projectId, gs.repo, b)}
  />

  {#if b.mergedIntoBase && gs.merged?.via}
    {@const via = gs.merged.via}
    <p class="meta">
      {gs.merged.fastForward ? "Fast-forwarded into" : "Merged into"}
      <code>{b.base}</code> at {via.short} “{via.subject}” · {ago(
        via.timeMs,
        now,
      )}
    </p>
    {#if gs.merged.commits.length}
      <h4>Commits it brought ({gs.merged.commits.length})</h4>
      <CommitList commits={gs.merged.commits} {now} {current} />
    {/if}
  {:else}
    <h4>Commits {b.base ? `not in ${b.base}` : ""} ({gs.commits.length})</h4>
    <CommitList commits={gs.commits} {now} {current} />
  {/if}

  {#if gs.diff}
    <h4>
      Changes: {gs.diff.files.length} files, +{gs.diff.insertions} −{gs.diff
        .deletions}
    </h4>
    <ul class="files">
      {#each gs.diff.files as f (f.path)}
        <li>
          <code>{f.path}</code><small>+{f.insertions} −{f.deletions}</small>
        </li>
      {/each}
    </ul>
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
    gap: 8px;
  }
  h3 {
    margin: 0;
    font:
      600 14px "Cascadia Mono",
      Consolas,
      monospace;
    overflow-wrap: anywhere;
  }
  h4 {
    margin: 14px 0 6px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .close {
    padding: 0 8px;
  }
  .meta {
    margin: 6px 0 0;
    font-size: 12px;
    color: var(--text-muted);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    font-size: 12px;
  }
  li {
    display: flex;
    gap: 8px;
  }
  code {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  small {
    color: var(--text-muted);
  }
</style>
