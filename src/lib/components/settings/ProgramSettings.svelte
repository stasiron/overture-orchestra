<script lang="ts">
  import { onMount } from "svelte";
  import RecommendedSkills from "$lib/components/skills/RecommendedSkills.svelte";
  import { SWITCHABLE_PROVIDERS, providerEnabled } from "$lib/logic/agents";
  import { PROGRAMS, installProgram, updateProgram } from "$lib/logic/programs";
  import { configStore } from "$lib/stores/config.svelte";
  import { programsStore as store } from "$lib/stores/programs.svelte";
  import { skillsStore } from "$lib/stores/skills.svelte";

  onMount(() => {
    skillsStore.load();
    store.checkUpdates();
  });

  let providers = $derived(
    SWITCHABLE_PROVIDERS.map((p) => p.id).filter((id) =>
      providerEnabled(configStore.config, id),
    ),
  );

  async function setAutoUpdate(input: HTMLInputElement) {
    const cfg = configStore.config;
    if (!cfg) return;
    const autoUpdate = input.checked;
    try {
      await configStore.save({ ...cfg, ui: { ...cfg.ui, autoUpdate } });
    } catch (e) {
      input.checked = !autoUpdate;
      store.error = e instanceof Error ? e.message : String(e);
    }
  }
</script>

<section>
  <label class="inline">
    <input
      type="checkbox"
      checked={configStore.config?.ui.autoUpdate ?? true}
      onchange={(e) => setAutoUpdate(e.currentTarget)}
    />
    Update automatically
  </label>
  <p class="hint">
    Once a day, when 2O starts and no agent works, the updates run in a terminal
    of the open project. Windows may ask for permission.
  </p>
  <div class="row">
    <button disabled={store.checking} onclick={() => store.checkUpdates()}>
      {store.checking ? "Checking…" : "Check again"}
    </button>
    <button
      class="primary"
      disabled={store.checking || !store.allUpdates}
      onclick={() => store.run(store.allUpdates)}
    >
      Update all
    </button>
  </div>
  {#if store.error}<p class="error">{store.error}</p>{/if}

  <fieldset>
    <legend>Programs</legend>
    {#each PROGRAMS as p (p.id)}
      {@const update = store.updates.find((u) => u.id === p.id)}
      <div class="row program">
        <div class="about">
          <strong>{p.name}</strong>
          <span class="hint">{p.use} {p.next ?? ""}</span>
        </div>
        {#if store.missing.includes(p.command)}
          <button class="primary" onclick={() => store.run(installProgram(p))}>
            Install
          </button>
        {:else if update}
          <button onclick={() => store.run(updateProgram(p.id))}>
            Update to {update.version}
          </button>
        {:else}
          <span class="ok">Installed</span>
        {/if}
      </div>
    {/each}
    <p class="hint">
      A new program shows as installed about 20 seconds after its install ends.
    </p>
  </fieldset>

  <RecommendedSkills
    {providers}
    skills={skillsStore.skills}
    onRun={(command) => store.run(command)}
    onError={(message) => (store.error = message)}
  />
</section>

<style>
  section,
  fieldset,
  .about {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  fieldset {
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .about {
    gap: 2px;
  }
  .row,
  .inline {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .program {
    justify-content: space-between;
  }
  .program button {
    flex-shrink: 0;
  }
  .hint {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
  .ok {
    color: var(--meter-ok);
    font-size: 12px;
  }
</style>
