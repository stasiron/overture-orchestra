<script lang="ts">
  import { RANGES } from "$lib/logic/stats";
  import { historyStore as hs } from "$lib/stores/history.svelte";
  import type { Project } from "$lib/types";
  import { untrack } from "svelte";
  import CostPanel from "./CostPanel.svelte";
  import ModelTokensTable from "./ModelTokensTable.svelte";
  import SessionList from "./SessionList.svelte";
  import StatsTable from "./StatsTable.svelte";
  import TokensPanel from "./TokensPanel.svelte";

  let { project }: { project: Project } = $props();

  const REFRESH_MS = 30_000;

  $effect(() => {
    const id = project.id;
    untrack(() => hs.open(id));
    const timer = setInterval(() => untrack(() => hs.refresh()), REFRESH_MS);
    return () => clearInterval(timer);
  });

  function setDays(d: number) {
    hs.days = d;
    hs.refresh();
  }

  function setAll(all: boolean) {
    hs.allProjects = all;
    hs.refresh();
  }
</script>

<div class="history">
  <div class="toolbar">
    <div class="segmented" role="group" aria-label="Range">
      {#each RANGES as d (d)}
        <button class:on={hs.days === d} onclick={() => setDays(d)}>
          {d === 180 ? "6 months" : `${d} days`}
        </button>
      {/each}
    </div>
    <div class="segmented" role="group" aria-label="Projects">
      <button class:on={!hs.allProjects} onclick={() => setAll(false)}>
        This project
      </button>
      <button class:on={hs.allProjects} onclick={() => setAll(true)}>
        All projects
      </button>
    </div>
    <button onclick={() => hs.refresh()} disabled={hs.loading}>
      {hs.loading ? "Refreshing…" : "Refresh"}
    </button>
  </div>

  {#if hs.error}<p class="error">{hs.error}</p>{/if}

  <div class="scroll">
    {#if !hs.sessions.length}
      <p class="muted">
        No sessions in this range yet. 2O records when each session it starts
        begins, waits for you, resumes and ends; the history stays on this
        computer for 6 months.
      </p>
    {:else}
      <TokensPanel tokens={hs.tokens} showProjects={hs.allProjects} />
      <ModelTokensTable tokens={hs.tokens} />
      <CostPanel report={hs.costs} showProjects={hs.allProjects} />
      <StatsTable stats={hs.stats} />
      <SessionList sessions={hs.sessions} showProject={hs.allProjects} />
    {/if}
  </div>
</div>

<style>
  .history {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px 16px 0;
  }
  .toolbar {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 18px;
    padding-bottom: 16px;
  }
  .muted {
    color: var(--text-muted);
    max-width: 720px;
  }
  .error {
    margin: 0;
    padding: 6px 10px;
    border-radius: var(--radius);
    font-size: 12px;
    background: var(--danger-bg);
    color: var(--danger);
  }
</style>
