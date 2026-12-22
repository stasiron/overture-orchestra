<script lang="ts">
  import { classifyDiffLines } from "$lib/logic/remoteBranches";
  import type { FileDiff } from "$lib/types-git-remote";

  let {
    path,
    diff,
    loading,
    error,
    onclose,
  }: {
    path: string;
    diff: FileDiff | null;
    loading: boolean;
    error: string | null;
    onclose: () => void;
  } = $props();

  let lines = $derived(diff ? classifyDiffLines(diff.text) : []);
</script>

<div class="diff">
  <header>
    <code title={path}>{path}</code>
    <button class="close" aria-label="Close file diff" onclick={onclose}>
      ×
    </button>
  </header>
  {#if loading}
    <p class="hint">Loading diff…</p>
  {:else if error}
    <p class="error">{error}</p>
  {:else if lines.length === 0}
    <p class="hint">No text changes to show.</p>
  {:else}
    <div class="code" role="region" aria-label="Diff of {path}">
      {#each lines as line, i (i)}
        <div class="line {line.kind}">{line.text || " "}</div>
      {/each}
    </div>
    {#if diff?.truncated}
      <p class="hint">Diff truncated (showing first part only).</p>
    {/if}
  {/if}
</div>

<style>
  .diff {
    margin-top: 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--input-bg);
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border-bottom: 1px solid var(--border);
    background: var(--bg-elevated);
  }
  code {
    flex: 1;
    min-width: 0;
    font-size: 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .close {
    padding: 0 6px;
    font-size: 12px;
  }
  .code {
    max-height: 360px;
    overflow: auto;
    padding: 4px 0;
    font:
      11px/1.45 "Cascadia Mono",
      Consolas,
      monospace;
  }
  .line {
    padding: 0 8px;
    white-space: pre;
    min-width: max-content;
  }
  .add {
    color: var(--diff-add);
    background: var(--diff-add-bg);
  }
  .del {
    color: var(--diff-del);
    background: var(--diff-del-bg);
  }
  .hunk {
    color: var(--diff-hunk);
    background: var(--diff-hunk-bg);
  }
  .meta {
    color: var(--text-muted);
  }
  .hint,
  .error {
    margin: 8px;
    font-size: 12px;
  }
  .hint {
    color: var(--text-muted);
  }
</style>
