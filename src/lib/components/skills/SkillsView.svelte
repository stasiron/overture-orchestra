<script lang="ts">
  import { onMount } from "svelte";
  import { SWITCHABLE_PROVIDERS, providerEnabled } from "$lib/logic/agents";
  import { configStore } from "$lib/stores/config.svelte";
  import { skillsStore } from "$lib/stores/skills.svelte";
  import SkillTable from "../settings/SkillTable.svelte";
  import RecommendedSkills from "./RecommendedSkills.svelte";
  import SkillInstall from "./SkillInstall.svelte";
  import SkillRules from "./SkillRules.svelte";

  onMount(() => {
    skillsStore.load();
  });

  let enabled = $derived(
    SWITCHABLE_PROVIDERS.filter((p) =>
      providerEnabled(configStore.config, p.id),
    ),
  );
  let enabledIds = $derived(enabled.map((p) => p.id));
</script>

<div class="skills-view">
  <h1>Skills</h1>
  <RecommendedSkills
    providers={enabledIds}
    skills={skillsStore.skills}
    onRun={(cmd) => skillsStore.runCommand(cmd)}
    onError={(msg) => (skillsStore.error = msg)}
  />

  <SkillInstall providers={enabled} />

  {#if skillsStore.error}<p class="error">{skillsStore.error}</p>{/if}

  <SkillRules />

  <fieldset>
    <legend>Installed skills</legend>
    <div class="row">
      <button
        disabled={skillsStore.loading}
        onclick={() => skillsStore.refresh()}
      >
        Check again
      </button>
      {#if skillsStore.loading}<span class="muted">Checking skills…</span>{/if}
    </div>
    {#if skillsStore.loaded}
      <SkillTable
        skills={skillsStore.skills}
        providers={enabled}
        onCopy={(s, missing) => skillsStore.copy(s, missing)}
        onUpdate={(s) => skillsStore.update(s)}
        onRemove={(s) => skillsStore.remove(s)}
      />
    {/if}
  </fieldset>
</div>

<style>
  .skills-view {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 24px;
    max-width: 960px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  h1 {
    margin: 0;
    font-size: 22px;
  }
  fieldset {
    display: flex;
    flex-direction: column;
    gap: 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
  }
  .muted {
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
