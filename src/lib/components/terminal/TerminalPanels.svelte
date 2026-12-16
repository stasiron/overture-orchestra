<script lang="ts">
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import TerminalPane from "./TerminalPane.svelte";

  let {
    panels,
    fill,
    colorOf,
  }: {
    panels: (string | null)[];
    fill: boolean;
    colorOf: (projectId: string) => string;
  } = $props();
</script>

<div class="body" class:two={ss.split} class:fill>
  {#each panels as id, i (i)}
    {@const s = ss.byId(id)}
    <div
      class="slot"
      class:focus={ss.split && ss.focusPanel === i}
      role="presentation"
      onpointerdown={() => (ss.focusPanel = i === 1 ? 1 : 0)}
    >
      {#if s}
        {#key s.id}
          <TerminalPane
            sessionId={s.id}
            color={colorOf(s.projectId)}
            focused={ss.focusPanel === i}
          />
        {/key}
      {:else}
        <p class="empty">
          {ss.list.length
            ? "Click a tab to show it here."
            : "No terminals yet. Select a project and press + New."}
        </p>
      {/if}
    </div>
  {/each}
</div>

<style>
  .body {
    height: var(--dock-body-height);
    display: grid;
    grid-template-columns: 1fr;
    gap: 6px;
    padding: 0 8px 8px;
  }
  .body.fill {
    flex: 1;
    height: auto;
    min-height: 0;
  }
  .body.two {
    grid-template-columns: 1fr 1fr;
  }
  .slot {
    min-height: 0;
    min-width: 0;
    border-radius: var(--radius);
  }
  .slot.focus {
    outline: 1px dashed var(--text-muted);
    outline-offset: 2px;
  }
  .empty {
    color: var(--text-muted);
    padding: 12px;
    margin: 0;
  }
</style>
