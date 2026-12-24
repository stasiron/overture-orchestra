<script lang="ts">
  import type { Addition } from "$lib/logic/promptWizard";

  let {
    labels,
    missing,
    added,
  }: {
    labels: Record<string, string>;
    missing: string[];
    added: Addition[];
  } = $props();
</script>

{#if missing.length > 0 || added.length > 0}
  <div class="block">
    <h4>{labels.whyFix}</h4>
    {#if missing.length > 0}
      <p class="sub">{labels.missing}</p>
      <ul>
        {#each missing as item, i (i)}<li>{item}</li>{/each}
      </ul>
    {/if}
    {#if added.length > 0}
      <p class="sub">{labels.added}</p>
      <ul>
        {#each added as item, i (i)}
          <li>
            <span>{item.text}</span>
            <span class="muted"> — {item.why}</span>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}

<style>
  .block {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--bg);
  }
  h4,
  p,
  ul {
    margin: 0;
  }
  h4 {
    font-size: 13px;
  }
  .sub {
    font-size: 12px;
    color: var(--text-muted);
  }
  ul {
    padding-left: 18px;
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 13px;
  }
  .muted {
    color: var(--text-muted);
  }
</style>
