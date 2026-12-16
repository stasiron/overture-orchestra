<script lang="ts">
  import type { Limit } from "$lib/types";
  import LimitRing from "./LimitRing.svelte";

  let {
    name,
    detail = "",
    fiveHour,
    weekly,
    now,
    unknown,
  }: {
    name: string;
    detail?: string;
    fiveHour: Limit | null;
    weekly: Limit | null;
    now: number;
    unknown: string;
  } = $props();
</script>

<div class="row">
  <div class="name">
    <span>{name}</span>
    {#if detail}<small>{detail}</small>{/if}
  </div>
  <LimitRing label="5h" limit={fiveHour} {now} {unknown} />
  <LimitRing label="Week" limit={weekly} {now} {unknown} />
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 0;
  }
  .name {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    font-size: 12px;
  }
  .name span,
  small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small {
    color: var(--text-muted);
    font-size: 11px;
  }
</style>
