<script lang="ts">
  import { stackStyle, type Size, type Spot } from "$lib/logic/buddyPosition";
  import { buddyChatStore as chat } from "$lib/stores/buddy-chat.svelte";
  import { buddyStore } from "$lib/stores/buddy.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import type { LearningPack } from "$lib/types-learning";
  import BuddyChat from "./BuddyChat.svelte";
  import BuddyMenu from "./BuddyMenu.svelte";

  let {
    menu = $bindable(),
    pack,
    labels,
    spot,
    win,
    moves,
    folded,
  }: {
    menu: boolean;
    pack: LearningPack;
    labels: Record<string, string>;
    spot: Spot;
    win: Size;
    moves: number;
    folded: boolean;
  } = $props();

  const HOUR_MS = 3_600_000;

  function choose(then: () => void) {
    menu = false;
    then();
  }
</script>

{#if menu}
  <BuddyMenu
    {labels}
    style={stackStyle(spot, win)}
    onask={() => choose(() => chat.open())}
    onlearn={() => choose(() => configStore.openLearn())}
    onquiet={() => choose(() => buddyStore.quietFor(HOUR_MS))}
  />
{/if}
{#if chat.isOpen}
  <BuddyChat {pack} {labels} {spot} {win} {moves} {folded} />
{/if}
