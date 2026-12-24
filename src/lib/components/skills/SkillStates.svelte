<script lang="ts">
  import { confirmWarning } from "$lib/api/dialog";
  import { filterByName, sessionTokens, turnOff } from "$lib/logic/skillRules";
  import type { EffectiveSkill, SkillChoice } from "$lib/types-skills";
  import SkillStateRow from "./SkillStateRow.svelte";

  let {
    items,
    choice,
    onChange,
    mixed,
    currentLabels,
    notes,
  }: {
    items: EffectiveSkill[];
    /** The entries of the scope being edited. */
    choice: SkillChoice;
    onChange: (choice: SkillChoice, changedIds?: string[]) => void;
    mixed?: ReadonlySet<string>;
    currentLabels?: Record<string, string>;
    notes?: Record<string, string>;
  } = $props();

  let query = $state("");
  let shown = $derived(filterByName(items, query));
  let groups = $derived(
    [
      { title: "Always on", rows: shown.filter((i) => i.levels.length > 0) },
      { title: "On demand", rows: shown.filter((i) => i.levels.length === 0) },
    ].filter((g) => g.rows.length > 0),
  );
  let tokens = $derived(sessionTokens(items));

  async function turnOffShown() {
    const rows = shown;
    const ok = await confirmWarning(
      `Turn off ${rows.length} shown skills in this scope?`,
      "Turn off skills",
    );
    if (ok) {
      onChange(
        turnOff(choice, rows),
        rows.map((r) => r.id),
      );
    }
  }
</script>

{#if tokens !== null}
  <p class="muted">About {tokens} tokens in every session of this scope</p>
{/if}
<div class="tools">
  <input
    type="search"
    bind:value={query}
    placeholder="Filter by name"
    aria-label="Filter skills by name"
  />
  <button type="button" disabled={shown.length === 0} onclick={turnOffShown}>
    Turn off shown ({shown.length})
  </button>
</div>
{#each groups as group (group.title)}
  <h3>{group.title}</h3>
  <ul>
    {#each group.rows as item (item.id)}
      <SkillStateRow
        {item}
        {choice}
        {onChange}
        mixed={mixed?.has(item.id) ?? false}
        currentLabel={currentLabels?.[item.id]}
        note={notes?.[item.id]}
      />
    {/each}
  </ul>
{:else}
  <p class="muted">No skills shown.</p>
{/each}

<style>
  .tools {
    display: flex;
    gap: 8px;
  }
  .tools input {
    flex: 1;
    min-width: 0;
  }
  h3 {
    margin: 0;
    font-size: 13px;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 13px;
  }
  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
