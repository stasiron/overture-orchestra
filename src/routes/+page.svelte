<script lang="ts">
  import "../app.css";
  import { onMount } from "svelte";
  import AppShell from "$lib/components/layout/AppShell.svelte";
  import ProjectList from "$lib/components/projects/ProjectList.svelte";
  import SettingsView from "$lib/components/settings/SettingsView.svelte";
  import { configStore as store } from "$lib/stores/config.svelte";

  onMount(() => {
    store.load();
  });
</script>

<AppShell projectColor={store.selected?.color ?? null}>
  {#snippet sidebar()}
    <div class="brand">2O</div>
    <ProjectList
      projects={store.projects}
      selectedId={store.selectedId}
      onselect={(id) => store.select(id)}
    />
    <button
      class="settings-link"
      class:active={store.view === "settings"}
      onclick={() => (store.view = "settings")}
    >
      Settings
    </button>
  {/snippet}
  {#snippet main()}
    {#if store.loadError}
      <p class="error">Could not load configuration: {store.loadError}</p>
    {/if}
    {#if store.warnings.length > 0}
      <div class="banner" role="alert">
        <ul>
          {#each store.warnings as w}<li>{w}</li>{/each}
        </ul>
        <button onclick={() => store.dismissWarnings()}>Dismiss</button>
      </div>
    {/if}
    {#if store.view === "settings"}
      <SettingsView />
    {:else if store.selected}
      <header class="project-header">
        <h1>{store.selected.name}</h1>
        <span class="path">{store.selected.path}</span>
      </header>
    {:else}
      <p class="placeholder">Select or add a project to get started.</p>
    {/if}
  {/snippet}
</AppShell>

<style>
  .brand {
    font-weight: 700;
    font-size: 18px;
    padding: 14px 16px 0;
  }
  .settings-link {
    margin: auto 8px 8px;
    text-align: left;
    border: none;
    background: transparent;
    color: var(--text-muted);
  }
  .settings-link.active {
    background: var(--bg-selected);
    color: var(--text);
  }
  .banner {
    display: flex;
    gap: 12px;
    align-items: flex-start;
    justify-content: space-between;
    background: var(--warning-bg);
    color: var(--warning-text);
    padding: 8px 16px;
  }
  .banner ul {
    margin: 0;
    padding-left: 18px;
  }
  .project-header {
    background: var(--project-color);
    color: var(--project-text);
    padding: 14px 20px;
    display: flex;
    align-items: baseline;
    gap: 16px;
  }
  .project-header h1 {
    margin: 0;
    font-size: 20px;
  }
  .path {
    opacity: 0.8;
    font-size: 12px;
  }
  .placeholder {
    color: var(--text-muted);
    padding: 20px;
  }
</style>
