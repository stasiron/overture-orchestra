<script lang="ts">
  import { untrack } from "svelte";
  import type { LearningPack, Pose } from "$lib/types-learning";

  let {
    buddy,
    x,
    y,
    rest,
    walks,
    onclick,
  }: {
    buddy: LearningPack["buddy"];
    x: number;
    y: number;
    /** The pose when it is not walking. */
    rest: Pose;
    walks: boolean;
    onclick: () => void;
  } = $props();

  const WALK_MS = 900;
  let moving = $state(false);
  // A string: the parent makes new objects on every look, also when nothing moved.
  let at = $derived(`${x},${y}`);

  $effect(() => {
    void at;
    if (!untrack(() => walks)) return;
    moving = true;
    const timer = setTimeout(() => (moving = false), WALK_MS);
    return () => {
      clearTimeout(timer);
      moving = false;
    };
  });

  let pose = $derived(moving ? "walk" : rest);
</script>

<button
  class="robot"
  class:walks
  style="left: {x}px; top: {y}px; --walk: {WALK_MS}ms"
  aria-label={buddy.name}
  title={buddy.name}
  {onclick}
>
  <!-- From the network: an SVG only ever as an image. -->
  <img
    src="data:image/svg+xml;utf8,{encodeURIComponent(buddy.poses[pose])}"
    alt=""
    width="48"
    height="48"
  />
</button>

<style>
  .robot {
    position: fixed;
    width: 48px;
    height: 48px;
    padding: 0;
    border: none;
    background: transparent;
    pointer-events: auto;
  }
  .robot:hover {
    background: transparent;
  }
  img {
    display: block;
  }
  @media (prefers-reduced-motion: no-preference) {
    .walks {
      transition:
        left var(--walk) ease-in-out,
        top var(--walk) ease-in-out;
    }
  }
</style>
