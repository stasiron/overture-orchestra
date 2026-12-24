<script lang="ts">
  let {
    phase,
    canNext,
    labels,
    oncancel,
    onprev,
    onnext,
    onuse,
  }: {
    phase: "kind" | "question" | "result";
    canNext: boolean;
    labels: Record<string, string>;
    oncancel: () => void;
    onprev: () => void;
    onnext: () => void;
    onuse: () => void;
  } = $props();
</script>

<footer>
  <button type="button" onclick={oncancel}>{labels.cancel}</button>
  <span class="spacer"></span>
  {#if phase !== "kind"}
    <button type="button" onclick={onprev}>{labels.back}</button>
  {/if}
  {#if phase === "result"}
    <button class="primary" type="button" onclick={onuse}>{labels.use}</button>
  {:else}
    <button class="primary" type="button" disabled={!canNext} onclick={onnext}>
      {labels.next}
    </button>
  {/if}
</footer>

<style>
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 4px;
  }
  .spacer {
    flex: 1;
  }
</style>
