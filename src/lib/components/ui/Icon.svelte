<script lang="ts">
  export type IconName =
    | "plus"
    | "close"
    | "maximize"
    | "restore"
    | "popout"
    | "terminal"
    | "history"
    | "book"
    | "summary"
    | "pencil";

  let { name, size = 16 }: { name: IconName; size?: number } = $props();

  const paths: Record<IconName, string> = {
    plus: "M8 3v10M3 8h10",
    close: "M4 4l8 8M12 4l-8 8",
    maximize: "M3 6V3h3M13 6V3h-3M3 10v3h3M13 10v3h-3",
    restore: "M6 3v3H3M10 3v3h3M6 13v-3H3M10 13v-3h3",
    popout: "M9 3h4v4M13 3L7 9M11 10v3H3V5h3",
    terminal: "M2.5 3.5h11v9h-11zM5 7l2 1.5L5 10M8.5 10.5H11",
    history: "M2.5 8a5.5 5.5 0 1 0 1.6-3.9M2.5 2.5v2.5H5M8 5v3l2 1.5",
    book: "M8 4.5C6.5 3.2 4.5 3 2 3v9.5c2.5 0 4.5.2 6 1.5 1.5-1.3 3.5-1.5 6-1.5V3c-2.5 0-4.5.2-6 1.5zM8 4.5V14",
    summary: "M3 4h10M3 7h10M3 10h10M3 13h6",
    pencil: "M3 13l.7-3L10.5 3.2l2.3 2.3L6 12.3zM9 4.7L11.3 7",
  };
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 16 16"
  fill="none"
  stroke="currentColor"
  stroke-width="1.5"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={paths[name]} />
</svg>
