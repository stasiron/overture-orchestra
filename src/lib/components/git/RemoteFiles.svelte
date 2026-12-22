<script lang="ts">
  import { gitRemoteStore as gr } from "$lib/stores/gitRemote.svelte";
  import type { DiffStat } from "$lib/types";
  import DiffView from "./DiffView.svelte";

  let { diff }: { diff: DiffStat } = $props();
</script>

<h4>
  Changes: {diff.files.length} files, +{diff.insertions} −{diff.deletions}
</h4>
<ul class="files">
  {#each diff.files as f (f.path)}
    <li>
      <button
        class="file"
        class:on={gr.selectedFile === f.path}
        onclick={() => gr.openFile(gr.selectedFile === f.path ? null : f.path)}
      >
        <code>{f.path}</code>
        <small>+{f.insertions} −{f.deletions}</small>
      </button>
    </li>
  {/each}
</ul>

{#if gr.selectedFile}
  <DiffView
    path={gr.selectedFile}
    diff={gr.fileDiff}
    loading={gr.fileDiffLoading}
    error={gr.fileDiffError}
    onclose={() => gr.openFile(null)}
  />
{/if}

<style>
  h4 {
    margin: 14px 0 6px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .file {
    display: flex;
    gap: 8px;
    width: 100%;
    padding: 3px 6px;
    border: none;
    background: none;
    text-align: left;
    font-size: 12px;
  }
  .file:hover {
    background: var(--bg-hover);
  }
  .file.on {
    background: var(--bg-selected);
  }
  code {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  small {
    flex: none;
    color: var(--text-muted);
  }
</style>
