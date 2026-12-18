<script lang="ts">
  import { sessionMeta, type RestoreGroup } from "$lib/logic/restore";

  let {
    groups,
    selected,
    busy,
    onToggle,
    onRestore,
    onCancel,
  }: {
    groups: RestoreGroup[];
    selected: Set<string>;
    busy: boolean;
    onToggle: (id: string) => void;
    onRestore: () => void;
    onCancel: () => void;
  } = $props();
</script>

<div class="chooser">
  <div class="groups">
    {#each groups as group (group.projectId)}
      <div class="group">
        <div class="project">{group.projectName}</div>
        {#each group.items as item (item.sessionId)}
          {@const meta = sessionMeta(item)}
          <label class="row">
            <input
              type="checkbox"
              checked={selected.has(item.sessionId)}
              disabled={busy}
              onchange={() => onToggle(item.sessionId)}
            />
            <span class="title">{item.title}</span>
            {#if meta}
              <span class="meta">{meta}</span>
            {/if}
          </label>
        {/each}
      </div>
    {/each}
  </div>
  <div class="footer">
    <button
      type="button"
      class="primary"
      disabled={busy || selected.size === 0}
      onclick={onRestore}
    >
      Restore selected ({selected.size})
    </button>
    <button type="button" disabled={busy} onclick={onCancel}>Cancel</button>
  </div>
</div>

<style>
  .chooser {
    margin-top: 8px;
    padding-top: 8px;
    border-top: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .groups {
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-height: 220px;
    overflow-y: auto;
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .project {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-muted);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
  }
  .title {
    color: var(--text);
  }
  .meta {
    font-size: 12px;
    color: var(--text-muted);
  }
  .footer {
    display: flex;
    gap: 8px;
  }
</style>
