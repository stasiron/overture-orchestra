<script lang="ts">
  import { learningStore } from "$lib/stores/learning.svelte";
  import { promptWizard } from "./prompt-wizard.svelte";

  let {
    projectId,
    anchor,
    text,
    onuse,
  }: {
    projectId: string | null;
    anchor: string | null;
    text: string;
    onuse: (next: string) => void;
  } = $props();

  let show = $derived(
    learningStore.active(projectId) && learningStore.pack?.wizard !== null,
  );
</script>

{#if show}
  <div class="row">
    <button
      type="button"
      class="help"
      onclick={() =>
        promptWizard.open({ original: text, projectId, anchor, onuse })}
    >
      Help me write it
    </button>
  </div>
{/if}

<style>
  .row {
    display: flex;
    justify-content: flex-end;
  }
  .help {
    padding: 2px 8px;
    font-size: 12px;
    color: var(--text-muted);
  }
</style>
