<script lang="ts">
  import { skillsEffective } from "$lib/api/skills";
  import { enabledAgents } from "$lib/logic/agents";
  import { scopeChoice, setScopeChoice } from "$lib/logic/skillRules";
  import { configStore } from "$lib/stores/config.svelte";
  import { skillsStore } from "$lib/stores/skills.svelte";
  import type { EffectiveSkill, SkillChoice } from "$lib/types-skills";
  import SkillStates from "./SkillStates.svelte";

  /** "" = all projects / all models. */
  let projectId = $state("");
  let agentId = $state("");
  let items = $state<EffectiveSkill[]>([]);
  let loadError = $state<string | null>(null);
  let saveError = $state<string | null>(null);

  let choice = $derived(
    scopeChoice(
      configStore.config?.skillRules ?? [],
      projectId || null,
      agentId || null,
    ),
  );

  $effect(() => {
    // Read again after a save and after "Check again".
    void configStore.config;
    void skillsStore.skills;
    let stale = false;
    skillsEffective({
      projectId: projectId || null,
      agentId: agentId || null,
    }).then(
      (result) => {
        if (stale) return;
        items = result;
        loadError = null;
      },
      (e) => {
        if (stale) return;
        items = [];
        loadError = String(e);
      },
    );
    return () => (stale = true);
  });

  async function save(next: SkillChoice) {
    const cfg = configStore.config;
    if (!cfg) return;
    saveError = null;
    const skillRules = setScopeChoice(
      cfg.skillRules,
      projectId || null,
      agentId || null,
      next,
    );
    try {
      await configStore.save({ ...$state.snapshot(cfg), skillRules });
    } catch (e) {
      saveError = e instanceof Error ? e.message : String(e);
    }
  }
</script>

<fieldset>
  <legend>Rules</legend>
  <div class="scope">
    <label>
      Project
      <select bind:value={projectId}>
        <option value="">All projects</option>
        {#each configStore.projects as p (p.id)}
          <option value={p.id}>{p.name}</option>
        {/each}
      </select>
    </label>
    <label>
      Model
      <select bind:value={agentId}>
        <option value="">All models</option>
        {#each enabledAgents(configStore.config) as a (a.id)}
          <option value={a.id}>{a.label}</option>
        {/each}
      </select>
    </label>
  </div>
  <p class="muted">
    The more specific choice wins: model, then project, then project and model.
    A step on the board can still change it.
  </p>
  {#if saveError}<p class="error">{saveError}</p>{/if}
  {#if loadError}<p class="error">{loadError}</p>{/if}
  <SkillStates {items} {choice} onChange={save} />
</fieldset>

<style>
  fieldset {
    display: flex;
    flex-direction: column;
    gap: 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .scope {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    font-size: 13px;
  }
  label {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
