<script lang="ts">
  import { onMount } from "svelte";
  import { SWITCHABLE_PROVIDERS, providerEnabled } from "$lib/logic/agents";
  import { configStore } from "$lib/stores/config.svelte";
  import { skillsStore } from "$lib/stores/skills.svelte";
  import type { Provider } from "$lib/types";
  import SkillTable from "../settings/SkillTable.svelte";
  import RecommendedSkills from "./RecommendedSkills.svelte";

  onMount(() => {
    skillsStore.load();
  });

  let source = $state("");
  let unchecked = $state<Provider[]>([]);

  let enabled = $derived(
    SWITCHABLE_PROVIDERS.filter((p) =>
      providerEnabled(configStore.config, p.id),
    ),
  );
  let enabledIds = $derived(enabled.map((p) => p.id));
  let selected = $derived(enabledIds.filter((id) => !unchecked.includes(id)));

  function toggleProvider(id: Provider, on: boolean) {
    unchecked = on
      ? unchecked.filter((p) => p !== id)
      : [...unchecked.filter((p) => p !== id), id];
  }

  async function install(e: SubmitEvent) {
    e.preventDefault();
    if (await skillsStore.install(source, selected)) source = "";
  }
</script>

<div class="skills-view">
  <h1>Skills</h1>
  <RecommendedSkills
    providers={enabledIds}
    skills={skillsStore.skills}
    onRun={(cmd) => skillsStore.runCommand(cmd)}
    onError={(msg) => (skillsStore.error = msg)}
  />

  <fieldset>
    <legend>Install skill</legend>
    <form class="install-row" onsubmit={install}>
      <input
        type="text"
        bind:value={source}
        placeholder="GitHub repo or URL"
        aria-label="GitHub repo or URL"
      />
      <button
        type="submit"
        class="primary"
        disabled={!source.trim() || selected.length === 0}
      >
        Install
      </button>
    </form>
    <div class="row">
      {#each enabled as p (p.id)}
        <label class="inline">
          <input
            type="checkbox"
            checked={!unchecked.includes(p.id)}
            onchange={(e) => toggleProvider(p.id, e.currentTarget.checked)}
          />
          {p.label}
        </label>
      {/each}
    </div>
  </fieldset>

  {#if skillsStore.error}<p class="error">{skillsStore.error}</p>{/if}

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
  .install-row {
    display: flex;
    gap: 8px;
  }
  .install-row input {
    flex: 1;
    min-width: 0;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
  }
  label.inline {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }
  .muted {
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
