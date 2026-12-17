<script lang="ts">
  import { rollbackPrompt } from "$lib/logic/deploy";
  import { deployStore as ds } from "$lib/stores/deploy.svelte";
  import type { Deployment } from "$lib/types";

  let {
    env,
    deployment,
    label,
  }: { env: string; deployment: Deployment; label: string } = $props();
  let busy = $state(false);

  async function prepare() {
    busy = true;
    await ds.prepareForOrchestrator(rollbackPrompt(env, deployment));
    busy = false;
  }
</script>

<button
  class="prep"
  disabled={busy}
  title="Types a rollback request into the orchestrator's terminal (starting it if needed). Nothing is sent: read it, then press Enter."
  onclick={prepare}
>
  {label}
</button>

<style>
  .prep {
    flex: none;
    padding: 1px 8px;
    font-size: 11px;
  }
</style>
