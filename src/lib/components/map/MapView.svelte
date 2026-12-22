<script lang="ts">
  import { untrack } from "svelte";
  import { openLink } from "$lib/api/deploy";
  import { codemapStore as cs } from "$lib/stores/codemap.svelte";
  import { plansStore } from "$lib/stores/plans.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";
  import MapEmpty from "./MapEmpty.svelte";
  import MapToolbar from "./MapToolbar.svelte";

  let { project, active }: { project: Project; active: boolean } = $props();

  let state = $derived(cs.stateOf(project.id));

  $effect(() => {
    cs.syncSessions(sessionsStore.list);
  });

  $effect(() => {
    const id = project.id;
    if (active) untrack(() => cs.loadStatus(id));
  });

  function onFocus() {
    if (active && !state.loading) cs.loadStatus(project.id);
  }
</script>

<svelte:window onfocus={onFocus} />

<div class="map">
  {#if state.statusError}
    <p class="error notice">{state.statusError}</p>
  {/if}

  {#if !state.status}
    {#if !state.statusError}
      <div class="center">
        <p class="muted">Checking code map…</p>
      </div>
    {/if}
  {:else if !state.status.exists}
    <MapEmpty {project} />
  {:else}
    <MapToolbar
      {project}
      status={state.status}
      url={state.url}
      sessionId={state.sessionId}
    />
    {#if state.phase === "ready" && state.url}
      <iframe
        class="frame"
        sandbox="allow-scripts allow-same-origin"
        src={state.url}
        title={`Code map — ${project.name}`}
        onerror={() => cs.markIframeError(project.id)}
      ></iframe>
    {:else if state.phase === "starting"}
      <div class="center">
        <p class="status">Starting map viewer…</p>
        <p class="muted">Waiting for the local viewer (up to 60 s).</p>
        {#if state.sessionId}
          <button onclick={() => plansStore.showTerminal(state.sessionId!)}>
            Show terminal
          </button>
        {/if}
      </div>
    {:else if state.phase === "error"}
      <div class="center">
        <p class="error">{state.viewerError ?? "Could not open the map."}</p>
        <div class="actions">
          {#if state.url}
            <button class="primary" onclick={() => openLink(state.url!)}>
              Open in browser
            </button>
          {/if}
          {#if state.sessionId}
            <button onclick={() => plansStore.showTerminal(state.sessionId!)}>
              Show terminal
            </button>
          {/if}
          <button onclick={() => cs.open(project.id)}>Open map</button>
        </div>
      </div>
    {:else}
      <div class="center">
        <button class="primary" onclick={() => cs.open(project.id)}>
          Open map
        </button>
        <p class="muted">Starts a local read-only viewer in a 2O terminal.</p>
      </div>
    {/if}
  {/if}
</div>

<style>
  .map {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .notice {
    margin: 12px 14px 0;
  }
  .center {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 24px;
    text-align: center;
  }
  .status {
    margin: 0;
    font-weight: 600;
  }
  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 13px;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px;
  }
  .frame {
    flex: 1;
    min-height: 0;
    width: 100%;
    border: none;
    background: var(--bg);
  }
</style>
