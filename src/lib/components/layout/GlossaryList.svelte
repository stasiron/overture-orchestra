<script lang="ts">
  import type { GlossaryGroup } from "$lib/logic/glossary";

  let {
    groups,
    focused,
  }: {
    groups: GlossaryGroup[];
    focused: string | null;
  } = $props();
</script>

{#each groups as g, gi (`${g.group}-${gi}`)}
  <section class="group">
    {#if g.group}<h3>{g.group}</h3>{/if}
    <dl>
      {#each g.entries as entry, i (`${entry.term}-${i}`)}
        <div
          class="item"
          class:focused={focused === entry.term}
          data-term={entry.term}
        >
          <dt>{entry.term}</dt>
          <dd>{entry.description}</dd>
        </div>
      {/each}
    </dl>
  </section>
{/each}

<style>
  .group h3 {
    margin: 0 0 8px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  dl {
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .item {
    padding: 10px 12px;
    border-radius: var(--radius);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
  }
  .item.focused {
    border-color: var(--accent);
    background: var(--bg-selected);
  }
  dt {
    font-size: 15px;
    font-weight: 700;
    color: var(--text);
  }
  dd {
    margin: 4px 0 0;
    font-size: 14px;
    line-height: 1.5;
    color: var(--text-muted);
  }
</style>
