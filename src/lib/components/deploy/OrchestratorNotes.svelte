<script lang="ts">
  import type { NoteExcerpt } from "$lib/types";

  let { notes }: { notes: NoteExcerpt[] } = $props();
</script>

{#if notes.length}
  <section>
    <h4 title="Lines about deployments in the notes of this repository's plans">
      From the plans' notes
    </h4>
    <ul>
      {#each notes as n, i (i)}
        <li><small>{n.planTitle}</small> {n.line}</li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  h4 {
    margin: 0 0 8px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  ul {
    margin: 0;
    padding-left: 16px;
    font-size: 12px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  small {
    color: var(--text-muted);
    margin-right: 4px;
  }
</style>
