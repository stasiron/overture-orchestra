<script lang="ts">
  import { usageStore as us } from "$lib/stores/usage.svelte";
  import LimitRing from "./LimitRing.svelte";
</script>

<section class="limits" aria-label="Claude Code plan limits left">
  <span class="title">Claude limits</span>
  <div class="rings">
    <LimitRing
      label="5 hours"
      limit={us.limits?.fiveHour ?? null}
      now={us.now}
    />
    <LimitRing label="Week" limit={us.limits?.sevenDay ?? null} now={us.now} />
  </div>
</section>

<style>
  .limits {
    margin: auto 8px 8px;
    padding: 10px 8px 8px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
  }
  .title {
    display: block;
    margin-bottom: 6px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    text-align: center;
  }
  .rings {
    display: flex;
    justify-content: space-around;
  }
</style>
