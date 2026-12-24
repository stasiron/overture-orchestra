<script lang="ts">
  import type { Wizard } from "$lib/types-learning";

  let {
    wizard,
    ruleIds,
    askFirst,
    ontogglerule,
    ontoggleask,
  }: {
    wizard: Wizard;
    ruleIds: string[];
    askFirst: boolean;
    ontogglerule: (id: string) => void;
    ontoggleask: () => void;
  } = $props();
</script>

<div class="block">
  <h4>{wizard.labels.rules}</h4>
  <div class="checks">
    {#each wizard.rules as rule (rule.id)}
      <label class="check">
        <input
          type="checkbox"
          checked={ruleIds.includes(rule.id)}
          onchange={() => ontogglerule(rule.id)}
        />
        <span>
          <strong>{rule.label}</strong>
          <span class="muted"> — {rule.why}</span>
        </span>
      </label>
    {/each}
    <label class="check">
      <input type="checkbox" checked={askFirst} onchange={ontoggleask} />
      <span>
        <strong>{wizard.askFirst.label}</strong>
        <span class="muted"> — {wizard.askFirst.why}</span>
      </span>
    </label>
  </div>
</div>

<style>
  .block {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--bg);
  }
  h4 {
    margin: 0;
    font-size: 13px;
    color: var(--text);
  }
  .checks {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 13px;
  }
  .check {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    cursor: pointer;
  }
  .check input {
    margin-top: 3px;
    flex: none;
  }
  .muted {
    color: var(--text-muted);
  }
</style>
