<script lang="ts">
  import { glossaryDialog } from "$lib/components/layout/glossary-dialog.svelte";

  let { term }: { term: string } = $props();

  let entry = $derived(glossaryDialog.find(term));
  let tip = $derived(
    entry
      ? `${entry.term}: ${entry.description}`
      : `Open "${term}" in Glossary`,
  );

  function open(e: MouseEvent) {
    e.stopPropagation();
    glossaryDialog.openAt(term);
  }
</script>

<button
  class="term"
  type="button"
  title={tip}
  aria-label={`Explain ${term}`}
  onclick={open}
>
  ?
</button>

<style>
  .term {
    display: inline-grid;
    place-items: center;
    width: 17px;
    height: 17px;
    padding: 0;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text-muted);
    font-size: 11px;
    font-weight: 700;
    line-height: 1;
    flex: none;
  }
  .term:hover {
    color: var(--text);
    border-color: var(--accent);
    background: var(--bg-hover);
  }
</style>
