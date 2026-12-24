<script lang="ts">
  import {
    filterSessions,
    options,
    outcome,
    sessionLength,
  } from "$lib/logic/stats";
  import { configStore } from "$lib/stores/config.svelte";
  import { historyStore as hs } from "$lib/stores/history.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import type { SessionSummary } from "$lib/types-history";
  import AgentName from "./AgentName.svelte";

  let {
    sessions,
    showProject,
  }: { sessions: SessionSummary[]; showProject: boolean } = $props();

  let now = $state(Date.now());
  $effect(() => {
    const t = setInterval(() => (now = Date.now()), 10_000);
    return () => clearInterval(t);
  });

  let live = $derived(
    new Set(
      sessionsStore.list.filter((s) => s.status !== "exited").map((s) => s.id),
    ),
  );
  let shown = $derived(filterSessions(sessions, hs.filter));
  let agents = $derived(options(sessions, "agentId"));
  let plans = $derived(options(sessions, "planId"));

  const when = (ms: number) =>
    new Date(ms).toLocaleString("en-GB", {
      day: "2-digit",
      month: "short",
      hour: "2-digit",
      minute: "2-digit",
    });
  const agentLabel = (id: string) =>
    configStore.config?.agents.find((a) => a.id === id)?.label ?? id;
  const projectName = (id: string) =>
    configStore.projects.find((p) => p.id === id)?.name ?? id;
</script>

<section>
  <div class="head">
    <h2>Sessions <span class="muted">{shown.length}</span></h2>
    <select bind:value={hs.filter.agentId} aria-label="Agent">
      <option value="">All agents</option>
      {#each agents as a (a)}<option value={a}>{agentLabel(a)}</option>{/each}
    </select>
    <select bind:value={hs.filter.planId} aria-label="Plan">
      <option value="">All plans</option>
      {#each plans as p (p)}<option value={p}>{p}</option>{/each}
    </select>
  </div>
  <table>
    <tbody>
      {#each shown as s (s.sessionId)}
        {@const isLive = live.has(s.sessionId)}
        <tr>
          <td class="muted">{when(s.startedMs)}</td>
          {#if showProject}<td>{projectName(s.projectId)}</td>{/if}
          <td><AgentName id={s.agentId} /></td>
          <td class="title" title={s.title}>{s.title}</td>
          <td class="muted">
            {s.planId
              ? s.step !== null
                ? `${s.planId} · step ${s.step}`
                : `${s.planId} · ${s.kind}`
              : s.kind}
          </td>
          <td>{sessionLength(s, isLive, now)}</td>
          <td class="muted">{s.waits ? `waited ${s.waits}×` : ""}</td>
          <td class:ok={outcome(s, isLive) === "finished"}>
            {outcome(s, isLive)}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</section>

<style>
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }
  h2 {
    margin: 0;
    flex: 1;
    font-size: 13px;
    color: var(--text-muted);
    font-weight: 600;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  td {
    padding: 5px 12px 5px 0;
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
  }
  .title {
    max-width: 380px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .muted {
    color: var(--text-muted);
  }
  .ok {
    color: var(--state-done);
  }
</style>
