<script lang="ts">
  import { SWITCHABLE_PROVIDERS } from "$lib/logic/agents";
  import { currentValue, ownValue, withValue } from "$lib/logic/skillRules";
  import type { EffectiveSkill, SkillChoice } from "$lib/types-skills";

  const MIXED = "__mixed__";

  let {
    item,
    choice,
    onChange,
    mixed = false,
    currentLabel,
    note,
  }: {
    item: EffectiveSkill;
    choice: SkillChoice;
    onChange: (choice: SkillChoice, changedIds: string[]) => void;
    mixed?: boolean;
    currentLabel?: string;
    note?: string;
  } = $props();

  let providers = $derived(
    SWITCHABLE_PROVIDERS.filter((p) => item.providers.includes(p.id))
      .map((p) => p.label)
      .join(", "),
  );
</script>

<li>
  <span class="name" title={item.description || item.name}>{item.name}</span>
  <span class="muted">{providers}</span>
  <span class="muted">~{item.listTokens} tokens per session</span>
  <span class="muted">Now: {currentLabel ?? currentValue(item)}</span>
  <select
    aria-label={`Setting for ${item.name}`}
    value={mixed ? MIXED : ownValue(item, choice)}
    onchange={(e) =>
      onChange(withValue(choice, item, e.currentTarget.value), [item.id])}
  >
    {#if mixed}<option value={MIXED} disabled>Mixed</option>{/if}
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
  {#if note}<small class="muted">{note}</small>{/if}
  {#if !item.enforced}
    <small class="muted">
      Antigravity cannot switch a skill off for one session: 2O only stops
      offering it to the orchestrator
    </small>
  {/if}
</li>

<style>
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
