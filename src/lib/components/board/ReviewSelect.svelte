<script lang="ts">
  import { REVIEW_LEVELS } from "$lib/logic/waves";
  import type { ReviewLevel } from "$lib/types-skills";

  let {
    value,
    onpick,
  }: { value: ReviewLevel; onpick: (level: ReviewLevel) => void } = $props();
</script>

<label>
  Review
  <select
    {value}
    onchange={(e) => onpick(e.currentTarget.value as ReviewLevel)}
  >
    {#each REVIEW_LEVELS as l (l.id)}
      <option value={l.id}>{l.label}</option>
    {/each}
  </select>
</label>

<style>
  select {
    padding: 3px 10px;
    font-size: 12px;
  }
</style>
