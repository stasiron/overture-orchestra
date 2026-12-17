<script lang="ts">
  import { formatSeconds, rerunShare } from "$lib/logic/stats";
  import type { AgentStats } from "$lib/types-history";
  import AgentName from "./AgentName.svelte";

  let { stats }: { stats: AgentStats[] } = $props();
</script>

<section>
  <h2>Agents</h2>
  <table>
    <thead>
      <tr>
        <th>Agent</th>
        <th title="Sessions started in this range">Sessions</th>
        <th title="Distinct plan steps whose session ended with exit code 0">
          Steps done
        </th>
        <th title="Extra sessions for a plan step that already had one">
          Reruns
        </th>
        <th title="Average length of sessions that ended">Avg length</th>
        <th title="How many times its sessions stopped to wait for you">
          Waited for you
        </th>
      </tr>
    </thead>
    <tbody>
      {#each stats as a (a.agentId)}
        <tr>
          <td><AgentName id={a.agentId} /></td>
          <td>{a.sessions}</td>
          <td>{a.stepsDone}</td>
          <td>{a.reruns} <span class="muted">({rerunShare(a)})</span></td>
          <td>{a.avgDurationS ? formatSeconds(a.avgDurationS) : "—"}</td>
          <td>{a.waits}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</section>

<style>
  h2 {
    margin: 0 0 6px;
    font-size: 13px;
    color: var(--text-muted);
    font-weight: 600;
  }
  table {
    border-collapse: collapse;
    font-size: 13px;
  }
  th,
  td {
    text-align: left;
    padding: 5px 14px 5px 0;
    border-bottom: 1px solid var(--border);
  }
  th {
    color: var(--text-muted);
    font-weight: 500;
  }
  .muted {
    color: var(--text-muted);
  }
</style>
