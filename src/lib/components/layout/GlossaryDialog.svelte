<script lang="ts">
  import { tick } from "svelte";
  import {
    filterGlossary,
    findGlossaryEntry,
    groupGlossary,
  } from "$lib/logic/glossary";
  import { glossaryDialog as dlg } from "./glossary-dialog.svelte";
  import GlossaryList from "./GlossaryList.svelte";

  let query = $state("");
  let bodyEl: HTMLElement | undefined = $state();
  let shown = $derived(filterGlossary(dlg.entries, query));
  let groups = $derived(groupGlossary(shown));
  let focused = $derived(
    dlg.focusTerm
      ? (findGlossaryEntry(dlg.entries, dlg.focusTerm)?.term ?? null)
      : null,
  );

  function close() {
    query = "";
    dlg.close();
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === "F1") {
      e.preventDefault();
      if (dlg.isOpen) close();
      else dlg.open();
    } else if (e.key === "Escape" && dlg.isOpen) {
      close();
    }
  }

  $effect(() => {
    const target = focused;
    const seq = dlg.focusSeq;
    if (!dlg.isOpen || !target || seq === 0) return;
    query = "";
    tick().then(() => {
      const items = bodyEl?.querySelectorAll<HTMLElement>("[data-term]");
      Array.from(items ?? [])
        .find((n) => n.dataset.term === target)
        ?.scrollIntoView({ block: "center", behavior: "smooth" });
    });
  });
</script>

<svelte:window onkeydown={onKey} />

{#if dlg.isOpen}
  <aside class="panel" aria-label="Glossary">
    <div class="top">
      <header>
        <h2>Glossary</h2>
        <button type="button" onclick={close} aria-label="Close glossary">
          Close
        </button>
      </header>
      <!-- svelte-ignore a11y_autofocus -->
      <input
        type="search"
        bind:value={query}
        autofocus
        placeholder="Search terms..."
        aria-label="Search glossary"
      />
    </div>
    <div class="body" bind:this={bodyEl}>
      {#if dlg.entries.length === 0}
        <p class="empty">
          No glossary entries found in Settings → Orchestrator.
        </p>
      {:else if groups.length === 0}
        <p class="empty">No matching terms.</p>
      {:else}
        <GlossaryList {groups} {focused} />
      {/if}
    </div>
  </aside>
{/if}

<style>
  .panel {
    position: fixed;
    inset: 0 0 0 auto;
    z-index: 40;
    width: min(720px, 94vw);
    border-left: 1px solid var(--border);
    background: var(--bg-sidebar);
    box-shadow: var(--shadow);
    display: flex;
    flex-direction: column;
  }
  .top {
    position: sticky;
    top: 0;
    padding: 20px 24px 16px;
    border-bottom: 1px solid var(--border);
    background: var(--bg-sidebar);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h2 {
    margin: 0;
    font-size: 24px;
  }
  input {
    width: 100%;
    padding: 10px 14px;
    font-size: 16px;
  }
  .body {
    flex: 1;
    overflow-y: auto;
    padding: 18px 24px 28px;
    display: flex;
    flex-direction: column;
    gap: 24px;
  }
  .empty {
    margin: 8px 0;
    color: var(--text-muted);
  }
</style>
