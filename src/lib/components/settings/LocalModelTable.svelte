<script lang="ts">
  import {
    NO_CODE_MODEL,
    fit,
    fitLabel,
    isDownloaded,
    recommend,
    type LocalModel,
  } from "$lib/logic/localModels";

  let {
    catalog,
    downloaded,
    vramGb,
    ollamaInstalled,
    onDownload,
  }: {
    catalog: LocalModel[];
    downloaded: string[];
    vramGb: number;
    ollamaInstalled: boolean;
    onDownload: (name: string) => void;
  } = $props();

  let rec = $derived(recommend(catalog, vramGb));
  let isRec = (m: LocalModel) =>
    m.name === rec.summary?.name || m.name === rec.code?.name;
</script>

{#if catalog.length > 0}
  <table class="models">
    <thead>
      <tr>
        <th>Model</th>
        <th>Role</th>
        <th>Size</th>
        <th>VRAM</th>
        <th>Fit</th>
        <th></th>
      </tr>
    </thead>
    <tbody>
      {#each catalog as m (m.name)}
        {@const status = fit(m, vramGb)}
        <tr title={m.note}>
          <td class="name">
            <span>{m.name}</span>
            {#if isRec(m)}<span class="badge rec">Recommended</span>{/if}
          </td>
          <td class="muted">{m.tier === "code" ? "Code" : "Summary"}</td>
          <td class="muted nowrap">{m.downloadGb} GB</td>
          <td class="muted nowrap">{m.minVramGb} GB</td>
          <td><span class={`fit ${status}`}>{fitLabel(status)}</span></td>
          <td class="act nowrap">
            {#if isDownloaded(m.name, downloaded)}
              <span class="badge have">Downloaded</span>
            {:else}
              <button
                disabled={!ollamaInstalled}
                title={ollamaInstalled
                  ? `ollama pull ${m.name}`
                  : "Install Ollama first"}
                onclick={() => onDownload(m.name)}
              >
                Download
              </button>
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
  {#if vramGb > 0 && !rec.code}
    <p class="hint">{NO_CODE_MODEL}</p>
  {/if}
{/if}

<style>
  .models {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  th,
  td {
    text-align: left;
    padding: 5px 8px;
    border-bottom: 1px solid var(--border);
  }
  th {
    color: var(--text-muted);
    font-weight: 500;
    font-size: 12px;
  }
  .name {
    display: flex;
    align-items: center;
    gap: 6px;
    font-family: "Cascadia Mono", Consolas, monospace;
    font-size: 12px;
  }
  .muted,
  .hint {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
  .nowrap {
    white-space: nowrap;
  }
  .act {
    text-align: right;
  }
  .act button {
    padding: 2px 8px;
    font-size: 12px;
  }
  .act button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .badge {
    font-family: inherit;
    font-size: 11px;
    padding: 1px 6px;
    border-radius: var(--radius);
  }
  .badge.rec {
    background: var(--bg-selected);
    color: var(--accent);
  }
  .badge.have {
    color: var(--meter-ok);
  }
  .fit {
    font-weight: 600;
    font-size: 12px;
    white-space: nowrap;
  }
  .fit.fits {
    color: var(--meter-ok);
  }
  .fit.tight {
    color: var(--meter-low);
  }
  .fit.too-big {
    color: var(--meter-critical);
  }
</style>
