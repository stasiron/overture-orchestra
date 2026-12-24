<script lang="ts">
  import { confirmWarning } from "$lib/api/dialog";
  import { SWITCHABLE_PROVIDERS } from "$lib/logic/agents";
  import {
    currentValue,
    filterByName,
    ownValue,
    sessionTokens,
    turnOff,
    withValue,
  } from "$lib/logic/skillRules";
  import type { EffectiveSkill, SkillChoice } from "$lib/types-skills";

  let {
    items,
    choice,
    onChange,
  }: {
    items: EffectiveSkill[];
    /** The entries of the scope being edited. */
    choice: SkillChoice;
    onChange: (choice: SkillChoice) => void;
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

  const providers = (i: EffectiveSkill) =>
    SWITCHABLE_PROVIDERS.filter((p) => i.providers.includes(p.id))
      .map((p) => p.label)
      .join(", ");

  async function turnOffShown() {
    const rows = shown;
    const ok = await confirmWarning(
      `Turn off ${rows.length} shown skills in this scope?`,
      "Turn off skills",
    );
    if (ok) onChange(turnOff(choice, rows));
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
      <li>
        <span class="name" title={item.description || item.name}>
          {item.name}
        </span>
        <span class="muted">{providers(item)}</span>
        <span class="muted">~{item.listTokens} tokens per session</span>
        <span class="muted">Now: {currentValue(item)}</span>
        <select
          aria-label={`Setting for ${item.name}`}
          value={ownValue(item, choice)}
          onchange={(e) =>
            onChange(withValue(choice, item, e.currentTarget.value))}
        >
          <option value="default">Default</option>
          {#if item.levels.length > 0}
            {#each item.levels as level (level)}
              <option value={level}>{level}</option>
            {/each}
          {:else}
            <option value="on">On</option>
            <option value="off">Off</option>
          {/if}
        </select>
        {#if !item.enforced}
          <small class="muted">
            Antigravity cannot switch a skill off for one session: 2O only stops
            offering it to the orchestrator
          </small>
        {/if}
      </li>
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
  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto auto 110px;
    align-items: center;
    gap: 10px;
    padding: 4px 0;
    border-bottom: 1px solid var(--border);
  }
  .name {
    overflow-wrap: anywhere;
    font-family: "Cascadia Mono", Consolas, monospace;
    font-size: 12px;
  }
  small {
    grid-column: 1 / -1;
  }
  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
