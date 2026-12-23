<script lang="ts">
  import Term from "$lib/components/ui/Term.svelte";
  import {
    PROGRAMS,
    installProgram,
    neededPrograms,
  } from "$lib/logic/programs";
  import { configStore } from "$lib/stores/config.svelte";
  import { programsStore as store } from "$lib/stores/programs.svelte";

  // A string, so a config reload with the same programs does not check again.
  let programs = $derived(neededPrograms(configStore.config).join("\n"));
  let missing = $derived(
    store.missing.filter((name) => programs.split("\n").includes(name)),
  );

  $effect(() => {
    void programs;
    store.refresh();
  });
</script>

{#if missing.length > 0}
  <section aria-label="Programs not installed">
    <span class="title">Not installed <Term term="Not installed" /></span>
    {#each missing as name (name)}
      {@const program = PROGRAMS.find((p) => p.command === name)}
      <div class="row">
        <code title={program?.use ?? name}>{program?.name ?? name}</code>
        {#if program}
          {@const command = installProgram(program)}
          <button title={command} onclick={() => store.run(command)}>
            Install
          </button>
        {/if}
      </div>
    {/each}
    <p>
      After installing, quit 2O from the tray and start it again.
      <button class="link" onclick={() => configStore.openSettings("programs")}>
        All programs
      </button>
      · Not using an agent?
      <button class="link" onclick={() => configStore.openSettings()}>
        Turn it off
      </button>
    </p>
    {#if store.error}<p class="error">{store.error}</p>{/if}
  </section>
{/if}

<style>
  section {
    margin: 8px 8px 0;
    padding: 8px 10px;
    border-radius: var(--radius-lg);
    background: var(--warning-bg);
    color: var(--warning-text);
    font-size: 12px;
  }
  .title,
  .row {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .row {
    justify-content: space-between;
    margin-top: 4px;
  }
  code {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  p {
    margin: 6px 0 0;
  }
  .link {
    padding: 0;
    border: none;
    background: none;
    color: inherit;
    font-size: inherit;
    text-decoration: underline;
  }
</style>
