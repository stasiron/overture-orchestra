<script lang="ts">
  import { formatLogTime } from "$lib/logic/learnView";
  import type { Progress } from "$lib/types-learning";

  let {
    entries,
    titles,
  }: {
    entries: Progress["log"];
    titles: Record<string, string>;
  } = $props();
</script>

{#if entries.length === 0}
  <p class="empty">No conversations recorded yet.</p>
{:else}
  <ul class="log" aria-label="Conversation log">
    {#each entries as entry, i (`${entry.atMs}-${entry.conceptId}-${i}`)}
      <li class="item">
        <div class="meta">
          <span class="title">
            {titles[entry.conceptId] ?? entry.conceptId}
          </span>
          <span class="event">{entry.event}</span>
          {#if formatLogTime(entry.atMs)}
            <time datetime={new Date(entry.atMs).toISOString()}>
              {formatLogTime(entry.atMs)}
            </time>
          {/if}
        </div>
        <p class="text">{entry.text}</p>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .empty {
    color: var(--text-muted);
    margin: 0;
  }
  .log {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .item {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--bg-elevated);
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: baseline;
    font-size: 12px;
  }
  .title {
    font-weight: 600;
    font-size: 13px;
  }
  .event {
    color: var(--text-muted);
  }
  time {
    margin-left: auto;
    color: var(--text-muted);
  }
  .text {
    margin: 0;
  }
</style>
