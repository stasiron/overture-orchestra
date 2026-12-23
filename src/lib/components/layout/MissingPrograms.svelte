<script lang="ts">
  import { programsMissing } from "$lib/api/app";
  import Term from "$lib/components/ui/Term.svelte";
  import { INSTALL_COMMANDS, agentPrograms } from "$lib/logic/programs";
  import { configStore } from "$lib/stores/config.svelte";
  import { localStore } from "$lib/stores/local.svelte";

  let missing = $state<string[]>([]);
  let error = $state<string | null>(null);
  // A string, so a config reload with the same programs does not check again.
  let programs = $derived(agentPrograms(configStore.config).join("\n"));

  $effect(() => {
    const asked = programs;
    programsMissing(asked.split("\n").filter(Boolean))
      .then((list) => {
        if (asked === programs) missing = list;
      })
      .catch((e) => (error = String(e)));
  });

  async function install(command: string) {
    error = (await localStore.runInTerminal(command)) ? null : localStore.error;
  }
</script>

{#if missing.length > 0 || error}
  <section aria-label="Agent programs not installed">
    <span class="title">Not installed <Term term="Not installed" /></span>
    {#each missing as name (name)}
      {@const command = INSTALL_COMMANDS[name]}
      <div class="row">
        <code title={name}>{name}</code>
        {#if command}
          <button title={command} onclick={() => install(command)}>
            Install
          </button>
        {/if}
      </div>
    {/each}
    <p>
      After installing, quit 2O from the tray and start it again. Not using it?
      <button class="link" onclick={() => configStore.openSettings()}>
        Turn it off in Settings
      </button>
    </p>
    {#if error}<p class="error">{error}</p>{/if}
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
