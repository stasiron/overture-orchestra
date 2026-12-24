<script lang="ts">
  import { skillsStore } from "$lib/stores/skills.svelte";
  import type { Provider } from "$lib/types";

  let { providers }: { providers: { id: Provider; label: string }[] } =
    $props();

  let source = $state("");
  let unchecked = $state<Provider[]>([]);
  let selected = $derived(
    providers.map((p) => p.id).filter((id) => !unchecked.includes(id)),
  );

  function toggleProvider(id: Provider, on: boolean) {
    unchecked = on
      ? unchecked.filter((p) => p !== id)
      : [...unchecked.filter((p) => p !== id), id];
  }

  async function install(e: SubmitEvent) {
    e.preventDefault();
    if (await skillsStore.install(source, selected)) source = "";
  }
</script>

<fieldset>
  <legend>Install skill</legend>
  <form class="install-row" onsubmit={install}>
    <input
      type="text"
      bind:value={source}
      placeholder="GitHub repo or URL"
      aria-label="GitHub repo or URL"
    />
    <button
      type="submit"
      class="primary"
      disabled={!source.trim() || selected.length === 0}
    >
      Install
    </button>
  </form>
  <div class="row">
    {#each providers as p (p.id)}
      <label class="inline">
        <input
          type="checkbox"
          checked={!unchecked.includes(p.id)}
          onchange={(e) => toggleProvider(p.id, e.currentTarget.checked)}
        />
        {p.label}
      </label>
    {/each}
  </div>
</fieldset>

<style>
  fieldset {
    display: flex;
    flex-direction: column;
    gap: 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .install-row {
    display: flex;
    gap: 8px;
  }
  .install-row input {
    flex: 1;
    min-width: 0;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
  }
  label.inline {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }
</style>
