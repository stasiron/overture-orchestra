<script lang="ts">
  import { projectCheck } from "$lib/api/config";
  import { confirmWarning } from "$lib/api/dialog";
  import { configStore as store } from "$lib/stores/config.svelte";
  import type { Project } from "$lib/types";
  import ProjectRow from "./ProjectRow.svelte";

  let error = $state<string | null>(null);
  let notGit = $state<Record<string, boolean>>({});
  const requested = new Set<string>();

  $effect(() => {
    for (const p of store.projects) {
      if (requested.has(p.id)) continue;
      requested.add(p.id);
      projectCheck(p.path).then((c) => (notGit[p.id] = !c.isGitRepo));
    }
  });

  async function attempt(op: () => Promise<unknown>) {
    error = null;
    try {
      await op();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }

  const update = (p: Project, patch: Partial<Project>) =>
    attempt(() => store.updateProject({ ...p, ...patch }));

  async function remove(p: Project) {
    const ok = await confirmWarning(
      `Remove "${p.name}" from 2O? The folder on disk is not touched.`,
      "Remove project",
    );
    if (ok) await attempt(() => store.removeProject(p.id));
  }
</script>

<section>
  <div class="toolbar">
    <button class="primary" onclick={() => store.pickAndAddProject()}>
      Add project…
    </button>
  </div>
  {#if error}<p class="error">{error}</p>{/if}
  {#if store.projects.length === 0}
    <p class="muted">No projects yet.</p>
  {/if}
  {#each store.projects as p (p.id)}
    <ProjectRow
      project={p}
      notGit={notGit[p.id] === true}
      onupdate={(patch) => update(p, patch)}
      onremove={() => remove(p)}
    />
  {/each}
</section>

<style>
  .toolbar {
    margin-bottom: 12px;
  }
  .muted {
    color: var(--text-muted);
  }
</style>
