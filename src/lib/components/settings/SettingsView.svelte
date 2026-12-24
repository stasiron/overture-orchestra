<script lang="ts">
  import AgentSettings from "./AgentSettings.svelte";
  import GeneralSettings from "./GeneralSettings.svelte";
  import LearningSettings from "./LearningSettings.svelte";
  import LocalModelSettings from "./LocalModelSettings.svelte";
  import OrchestratorSettings from "./OrchestratorSettings.svelte";
  import ProgramSettings from "./ProgramSettings.svelte";
  import ProjectSettings from "./ProjectSettings.svelte";
  import ReviewSettings from "./ReviewSettings.svelte";
  import {
    configStore as store,
    type SettingsTab,
  } from "$lib/stores/config.svelte";

  const tabs: { id: SettingsTab; label: string }[] = [
    { id: "general", label: "General" },
    { id: "programs", label: "Programs" },
    { id: "local", label: "Local model" },
    { id: "projects", label: "Projects" },
    { id: "agents", label: "Agents" },
    { id: "orchestrator", label: "Orchestrator" },
    { id: "learning", label: "Educational mode" },
  ];
  let tab = $derived(store.settingsTab);
</script>

<div class="settings">
  <div class="title">
    <h1>Settings</h1>
    <button onclick={() => (store.view = "project")}>Close</button>
  </div>
  <div class="tabs" role="tablist">
    {#each tabs as t (t.id)}
      <button
        role="tab"
        aria-selected={tab === t.id}
        class:active={tab === t.id}
        onclick={() => (store.settingsTab = t.id)}
      >
        {t.label}
      </button>
    {/each}
  </div>
  {#if tab === "general"}
    <GeneralSettings />
  {:else if tab === "programs"}
    <ProgramSettings />
  {:else if tab === "local"}
    <LocalModelSettings />
  {:else if tab === "projects"}
    <ProjectSettings />
  {:else if tab === "agents"}
    <AgentSettings />
  {:else if tab === "learning"}
    <LearningSettings />
  {:else}
    <OrchestratorSettings />
    <ReviewSettings />
  {/if}
</div>

<style>
  .settings {
    padding: 20px;
    max-width: 960px;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }
  .title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 12px;
  }
  h1 {
    margin: 0;
    font-size: 20px;
  }
  .tabs {
    display: flex;
    gap: 4px;
    border-bottom: 1px solid var(--border);
    margin-bottom: 16px;
  }
  .tabs button {
    border: none;
    border-radius: var(--radius) var(--radius) 0 0;
    background: transparent;
    color: var(--text-muted);
  }
  .tabs button.active {
    background: var(--bg-elevated);
    color: var(--text);
  }
</style>
