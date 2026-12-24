<script lang="ts">
  import { MIN_STEPS, planLabel, usd } from "$lib/logic/cost";
  import { configStore } from "$lib/stores/config.svelte";
  import type { CostReport, PlanCost } from "$lib/types-history";
  import AgentName from "./AgentName.svelte";

  let { report, showProjects }: { report: CostReport; showProjects: boolean } =
    $props();

  const label = (p: PlanCost) =>
    planLabel(
      p,
      showProjects
        ? (configStore.projects.find((x) => x.id === p.projectId)?.name ??
            p.projectId)
        : null,
    );
</script>

{#if report.plans.length}
  <section aria-labelledby="cost-title">
    <h2 id="cost-title">Cost and results</h2>
    <p class="muted">
      Cost is an estimate at API list prices; a subscription is not charged
      this. "–" means the program reported no cost.
    </p>

    <h3>By plan</h3>
    <table>
      <thead>
        <tr>
          <th>Plan</th>
          <th class="num">Step cost</th>
          <th class="num">Orchestrator</th>
          <th class="num">Total</th>
          <th class="num">Steps</th>
        </tr>
      </thead>
      <tbody>
        {#each report.plans as p (`${p.kind}|${p.projectId}|${p.planId}`)}
          <tr>
            <td>{label(p)}</td>
            <td class="num">{usd(p.stepsUsd)}</td>
            <td class="num">{usd(p.orchestratorUsd)}</td>
            <td class="num">
              {usd(p.totalUsd)}
              {#if p.uncosted && p.totalUsd !== null}
                <span class="muted">+ {p.uncosted} without cost</span>
              {/if}
            </td>
            <td class="num">{p.kind === "plan" ? p.steps : "–"}</td>
          </tr>
        {/each}
      </tbody>
    </table>

    {#if report.skills.length}
      <h3>By skill level</h3>
      <table>
        <thead>
          <tr>
            <th>Agent</th>
            <th title="The level 2O started the step with">Ponytail</th>
            <th class="num">Steps</th>
            <th class="num">Median step cost</th>
            <th
              class="num"
              title="Steps with more than one session: run again, continued or restored"
            >
              Reopened
            </th>
            <th class="num" title="Rows of .tasks/bugs.csv for these steps">
              Bugs
            </th>
            <th><span class="sr">Note</span></th>
          </tr>
        </thead>
        <tbody>
          {#each report.skills as s (`${s.agentId}|${s.level}`)}
            <tr>
              <td><AgentName id={s.agentId} /></td>
              <td>{s.level}</td>
              <td class="num">{s.steps}</td>
              <td class="num">{usd(s.medianUsd)}</td>
              <td class="num">{s.reopened}</td>
              <td class="num">{s.bugs}</td>
              <td class="muted">
                {s.steps < MIN_STEPS ? "too few steps to compare" : ""}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </section>
{/if}

<style>
  h2,
  h3 {
    margin: 0 0 6px;
    font-size: 13px;
    color: var(--text-muted);
    font-weight: 600;
  }
  h3 {
    margin-top: 10px;
    font-weight: 500;
  }
  p {
    margin: 0;
    font-size: 12px;
  }
  table {
    border-collapse: collapse;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }
  th,
  td {
    text-align: left;
    padding: 5px 14px 5px 0;
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
  }
  th {
    color: var(--text-muted);
    font-weight: 500;
  }
  .num {
    text-align: right;
  }
  .muted {
    color: var(--text-muted);
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
</style>
