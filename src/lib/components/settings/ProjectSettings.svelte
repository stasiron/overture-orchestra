<script lang="ts">
  import { ask, open } from "@tauri-apps/plugin-dialog";
  import { projectCheck } from "$lib/api/config";
  import { configStore as store } from "$lib/stores/config.svelte";
  import type { Project } from "$lib/types";

  let error = $state<string | null>(null);
  let notice = $state<string | null>(null);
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

  async function add() {
    notice = null;
    const path = await open({ directory: true, multiple: false });
    if (typeof path !== "string") return;
    await attempt(async () => {
      const check = await projectCheck(path);
      const p = await store.addProject(path);
      if (!check.isGitRepo) {
        notice = `"${p.name}" is not a git repository. Plans, worktrees and git views will not work for it.`;
      }
    });
  }

  const update = (p: Project, patch: Partial<Project>) =>
    attempt(() => store.updateProject({ ...p, ...patch }));

  async function remove(p: Project) {
    const ok = await ask(
      `Remove "${p.name}" from 2O? The folder on disk is not touched.`,
      { title: "Remove project", kind: "warning" },
    );
    if (ok) await attempt(() => store.removeProject(p.id));
  }
</script>

<section>
  <div class="toolbar">
    <button onclick={add}>Add project…</button>
  </div>
  {#if error}<p class="error">{error}</p>{/if}
  {#if notice}<p class="notice">{notice}</p>{/if}
  {#if store.projects.length === 0}
    <p class="muted">No projects yet.</p>
  {/if}
  {#each store.projects as p (p.id)}
    <div class="row">
      <input
        type="color"
        value={p.color}
        aria-label="Project color"
        onchange={(e) => update(p, { color: e.currentTarget.value })}
      />
      <div class="info">
        <input
          class="name"
          value={p.name}
          aria-label="Project name"
          onchange={(e) => update(p, { name: e.currentTarget.value.trim() })}
        />
        <span class="muted path">{p.path}</span>
        {#if notGit[p.id]}<span class="notice">Not a git repository</span>{/if}
      </div>
      <label>
        <input
          type="checkbox"
          checked={p.githubEnabled}
          onchange={(e) =>
            update(p, { githubEnabled: e.currentTarget.checked })}
        />
        GitHub
      </label>
      <button class="danger" onclick={() => remove(p)}>Remove</button>
    </div>
  {/each}
</section>

<style>
  .toolbar {
    margin-bottom: 12px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 0;
    border-bottom: 1px solid var(--border);
  }
  .row input[type="color"] {
    width: 36px;
    height: 32px;
    padding: 2px;
  }
  .info {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .name {
    max-width: 320px;
  }
  .path {
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .muted {
    color: var(--text-muted);
  }
  .notice {
    color: var(--warning-text);
  }
  label {
    display: flex;
    gap: 6px;
    align-items: center;
  }
</style>
