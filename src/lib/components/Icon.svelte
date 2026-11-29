<script lang="ts" module>
  // Simple stroke icons (24×24). Always shown next to words, never alone,
  // except where an aria-label says what they do.
  const PATHS = {
    play: "M8 5.5v13l11-6.5z",
    back: "M15 5l-7 7 7 7",
    next: "M9 5l7 7-7 7",
    check: "M5 12.5l4.5 4.5L19 7.5",
    search: "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zm9 16l-4-4",
    home: "M4 11l8-7 8 7v9h-5v-6h-6v6H4z",
    book: "M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zm0 13a3 3 0 0 1 3-3h11",
    person: "M12 4a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM4 21a8 8 0 0 1 16 0",
    gear: "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zm8 3l2-1-1-3-2 .5-1.5-1.5.5-2-3-1-1 2h-2l-1-2-3 1 .5 2L7 7.5 5 7 4 10l2 1v2l-2 1 1 3 2-.5 1.5 1.5-.5 2 3 1 1-2h2l1 2 3-1-.5-2 1.5-1.5 2 .5 1-3-2-1z",
    sun: "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zm0-5v2m0 14v2M3 12h2m14 0h2M5.6 5.6l1.4 1.4m10 10l1.4 1.4m0-12.8L17 7m-10 10l-1.4 1.4",
    moon: "M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z",
    monitor: "M3 5h18v11H3zm6 15h6m-3-4v4",
    refresh: "M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7",
    plus: "M12 5v14M5 12h14",
    folder: "M3 6h6l2 2h10v11H3z",
    warning: "M12 4l9 16H3zm0 6v4m0 3v.5",
    library: "M4 4h4v16H4zm6 0h4v16h-4zm6.5.5l3.8 1-3.6 15-3.8-1z",
  } as const;

  export type IconName = keyof typeof PATHS;
</script>

<script lang="ts">
  const {
    name,
    size = 24,
    class: klass = "",
    label,
  }: {
    name: IconName;
    size?: number;
    class?: string;
    label?: string;
  } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill={name === "play" ? "currentColor" : "none"}
  stroke="currentColor"
  stroke-width="2"
  stroke-linecap="round"
  stroke-linejoin="round"
  class="shrink-0 {klass}"
  role={label ? "img" : undefined}
  aria-label={label}
  aria-hidden={label ? undefined : "true"}
>
  <path d={PATHS[name]} />
</svg>
