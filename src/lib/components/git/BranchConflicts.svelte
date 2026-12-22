<script lang="ts">
  import * as api from "$lib/api/git";
  import { enabledAgents } from "$lib/logic/agents";
  import { visibleAgents } from "$lib/logic/projectAi";
  import { configStore } from "$lib/stores/config.svelte";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { BranchInfo } from "$lib/types";

  let { branch: b }: { branch: BranchInfo } = $props();

  let picking = $state(false);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let project = $derived(
    configStore.projects.find((p) => p.id === gs.projectId) ?? null,
  );
  let agents = $derived(
    visibleAgents(project, enabledAgents(configStore.config)),
  );

  async function fix(agentId: string) {
    busy = true;
    error = null;
    try {
      const ref = { projectId: gs.projectId ?? "", repo: gs.repo };
      const { session, prompt } = await api.gitFixStart(ref, b.name, agentId);
      navigator.clipboard?.writeText(prompt).catch(() => {});
      ss.adopt(session, prompt);
      picking = false;
      ps.view = "terminals";
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }
</script>

{#if b.conflict.state === "conflicts"}
  <div class="box">
    <p class="conflict">
      Merging into {b.base} conflicts in: {b.conflict.files.join(", ")}
    </p>
    {#if agents.length > 0}
      {#if picking}
        <p class="hint">
          The agent starts in this branch's folder. The fix request is typed
          into it (and copied) but not sent: read it, then press Enter.
        </p>
        <div class="agents">
          {#each agents as a (a.id)}
            <button
              disabled={busy}
              style="--c: {a.color}"
              onclick={() => fix(a.id)}
            >
              {a.label}
            </button>
          {/each}
          <button class="ghost" onclick={() => (picking = false)}>
            Cancel
          </button>
        </div>
      {:else}
        <button onclick={() => (picking = true)}>Fix in terminal…</button>
      {/if}
    {/if}
    {#if error}<p class="conflict">{error}</p>{/if}
  </div>
{/if}
{#each b.conflictsWith as c (c.branch)}
  <div class="box">
    <p class="conflict">
      Conflicts with {c.branch} once one of them is merged into {b.base}: {c.files.join(
        ", ",
      )}
    </p>
    <p class="hint">
      Merge one of them first. The other then shows a conflict with {b.base} that
      you can fix here.
    </p>
  </div>
{/each}

<style>
  .box {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    margin-top: 8px;
    font-size: 12px;
  }
  p {
    margin: 0;
  }
  .conflict {
    color: var(--danger);
  }
  .hint {
    color: var(--text-muted);
  }
  .agents {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .agents button:not(.ghost) {
    border-color: var(--c);
  }
</style>
