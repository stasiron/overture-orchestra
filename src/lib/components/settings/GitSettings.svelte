<script lang="ts">
  import { configStore as store } from "$lib/stores/config.svelte";

  let saving = $state(false);
  let error = $state<string | null>(null);
  let gitLessons = $derived(store.config?.ui.gitLessons ?? true);

  async function toggle(checked: boolean) {
    if (!store.config) return;
    saving = true;
    error = null;
    try {
      await store.save({
        ...store.config,
        ui: { ...store.config.ui, gitLessons: checked },
      });
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      saving = false;
    }
  }
</script>

<fieldset>
  <legend>Git</legend>
  <label class="inline">
    <input
      type="checkbox"
      checked={gitLessons}
      disabled={saving}
      onchange={(e) => toggle(e.currentTarget.checked)}
    />
    Explain Git commands
  </label>
  <p class="hint">
    Show the exact command, what it changes and how to undo it before running a
    Git button. Dangerous actions always ask even when this is off.
  </p>
  {#if error}<p class="error">{error}</p>{/if}
</fieldset>

<style>
  fieldset {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  label.inline {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  .hint {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
