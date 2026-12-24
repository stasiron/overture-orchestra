<script lang="ts">
  import { learningStore } from "$lib/stores/learning.svelte";
  import type { Project } from "$lib/types";

  let {
    project: p,
    notGit,
    onupdate,
    onremove,
  }: {
    project: Project;
    notGit: boolean;
    onupdate: (patch: Partial<Project>) => void;
    onremove: () => void;
  } = $props();
</script>

<div class="row">
  <div class="main">
    <input
      type="color"
      value={p.color}
      aria-label="Project color"
      onchange={(e) => onupdate({ color: e.currentTarget.value })}
    />
    <div class="info">
      <input
        class="name"
        value={p.name}
        aria-label="Project name"
        onchange={(e) => onupdate({ name: e.currentTarget.value.trim() })}
      />
      <span class="muted path">{p.path}</span>
      {#if notGit}<span class="notice">Not a git repository</span>{/if}
    </div>
    <button class="danger" onclick={onremove}>Remove</button>
  </div>
  <div class="toggles">
    <label>
      <input
        type="checkbox"
        checked={p.githubEnabled}
        onchange={(e) => onupdate({ githubEnabled: e.currentTarget.checked })}
      />
      GitHub
    </label>
    <label>
      <input
        type="checkbox"
        checked={p.hideAi}
        onchange={(e) => onupdate({ hideAi: e.currentTarget.checked })}
      />
      Hide AI features
    </label>
    <label>
      <input
        type="checkbox"
        checked={p.autoFetch}
        onchange={(e) => onupdate({ autoFetch: e.currentTarget.checked })}
      />
      Fetch automatically
    </label>
    <label>
      <input
        type="checkbox"
        checked={p.trustAgyWorktrees === true}
        onchange={(e) =>
          onupdate({ trustAgyWorktrees: e.currentTarget.checked })}
      />
      Trust step folders in Antigravity
    </label>
    {#if learningStore.available}
      <label>
        <input
          type="checkbox"
          checked={p.learning}
          onchange={(e) => onupdate({ learning: e.currentTarget.checked })}
        />
        Educational mode
      </label>
    {/if}
  </div>
</div>

<style>
  .row {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 0;
    border-bottom: 1px solid var(--border);
  }
  .main {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .main input[type="color"] {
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
  .toggles {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    padding-left: 48px;
  }
  label {
    display: flex;
    gap: 6px;
    align-items: center;
  }
</style>
