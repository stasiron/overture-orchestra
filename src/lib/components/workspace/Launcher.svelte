<script lang="ts">
  import { launcherStore as ls } from "$lib/stores/launcher.svelte";
  import LauncherForm from "./LauncherForm.svelte";

  function onKey(e: KeyboardEvent) {
    // Ctrl+Shift+T like Windows Terminal; plain Ctrl+T belongs to the agents.
    if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "t") {
      e.preventDefault();
      e.stopPropagation();
      if (ls.preset) ls.close();
      else ls.open();
    } else if (e.key === "Escape" && ls.preset) {
      ls.close();
    }
  }
</script>

<svelte:window onkeydowncapture={onKey} />

{#if ls.preset}
  <div
    class="overlay"
    role="presentation"
    onclick={(e) => e.target === e.currentTarget && ls.close()}
  >
    <div
      class="dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="launcher-title"
    >
      <LauncherForm>
        {#snippet note()}
          {#if ls.preset?.note}
            <p class="note">{ls.preset.note}</p>
          {/if}
        {/snippet}
      </LauncherForm>
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: start center;
    padding-top: 9vh;
    background: var(--overlay);
    backdrop-filter: blur(3px);
  }
  .dialog {
    width: min(680px, 92vw);
    max-height: 82vh;
    overflow-y: auto;
    padding: 18px 20px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
    box-shadow: var(--shadow);
  }
  .note {
    margin: 2px 0 0;
    padding: 6px 10px;
    border-radius: var(--radius);
    background: var(--warning-bg);
    color: var(--warning-text);
    font-size: 12px;
  }
</style>
