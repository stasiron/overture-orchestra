<script lang="ts">
  import { ago, kindColor } from "$lib/logic/gitLabels";
  import type { CommitInfo } from "$lib/types";

  let { commits, now }: { commits: CommitInfo[]; now: number } = $props();
</script>

<ul>
  {#each commits as c (c.hash)}
    <li title="{c.hash}&#10;{c.author}">
      <span class="kind" style="--c: {kindColor(c.kind)}">
        {c.kind ?? "—"}{c.breaking ? "!" : ""}
      </span>
      <span class="subject">{c.subject}</span>
      <small>{ago(c.timeMs, now)}</small>
    </li>
  {/each}
</ul>

<style>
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
  .subject {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  small {
    flex: none;
    color: var(--text-muted);
  }
</style>
