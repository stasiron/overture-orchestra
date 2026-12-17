<script lang="ts">
  import { ago, kindColor } from "$lib/logic/gitLabels";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import type { BranchInfo } from "$lib/types";

  let { branch: b }: { branch: BranchInfo } = $props();
  let now = $derived(gs.snapshot?.takenAtMs ?? 0);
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
  {#if b.conflict.state === "conflicts"}
    <p class="conflict">
      Merging into {b.base} conflicts in: {b.conflict.files.join(", ")}
    </p>
  {/if}
  {#each b.conflictsWith as c (c.branch)}
    <p class="conflict">
      Conflicts with {c.branch} once one of them is merged into {b.base}: {c.files.join(
        ", ",
      )}
    </p>
  {/each}

  <h4>Commits {b.base ? `not in ${b.base}` : ""} ({gs.commits.length})</h4>
  <ul class="commits">
    {#each gs.commits as c (c.hash)}
      <li title="{c.hash}&#10;{c.author}">
        <span class="kind" style="--c: {kindColor(c.kind)}">
          {c.kind ?? "—"}{c.breaking ? "!" : ""}
        </span>
        <span class="subject">{c.subject}</span>
        <small>{ago(c.timeMs, now)}</small>
      </li>
    {/each}
  </ul>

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
  .meta,
  .conflict {
    margin: 6px 0 0;
    font-size: 12px;
    color: var(--text-muted);
  }
  .conflict {
    color: var(--danger);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
  }
  li {
    display: flex;
    gap: 8px;
    align-items: baseline;
  }
  .kind {
    flex: none;
    min-width: 54px;
    color: var(--c);
    font-weight: 600;
  }
  .subject,
  code {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  small {
    flex: none;
    color: var(--text-muted);
  }
</style>
