<script lang="ts">
  import { groupConcepts } from "$lib/logic/learnView";
  import type { Concept, Progress } from "$lib/types-learning";
  import ConceptRow from "./ConceptRow.svelte";

  let {
    concepts,
    progress,
    onToggleKnown,
  }: {
    concepts: Concept[];
    progress: Progress | null;
    onToggleKnown: (conceptId: string, known: boolean) => void;
  } = $props();

  let query = $state("");
  let groups = $derived(groupConcepts(concepts, progress, query));
</script>

<input
  type="search"
  class="search"
  aria-label="Search concepts"
  placeholder="Search topics or concepts…"
  bind:value={query}
/>
{#if groups.length === 0}
  <p class="muted">No concepts match "{query.trim()}".</p>
{:else}
  {#each groups as group (group.topic)}
    <section class="group" aria-labelledby={`topic-${group.topic}`}>
      <div class="group-head">
        <h2 id={`topic-${group.topic}`}>{group.label}</h2>
        <span class="muted">
          {group.counts.known} known · {group.counts.seen} seen ·
          {group.counts.new} new
        </span>
      </div>
      <div class="list">
        {#each group.items as item (item.concept.id)}
          <ConceptRow {item} {onToggleKnown} />
        {/each}
      </div>
    </section>
  {/each}
{/if}

<style>
  .search {
    max-width: 360px;
  }
  .group,
  .list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .group-head {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 10px;
  }
  .group-head h2 {
    margin: 0;
    font-size: 16px;
  }
  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
