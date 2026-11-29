<script lang="ts">
  // An exercise-book cover: coloured board, darker spine, white name label.
  // Used for classes and subjects — one big, obvious thing to press.
  interface Props {
    href: string;
    color: string;
    /** Small line above the title, e.g. "Class". */
    kicker?: string;
    title: string;
    /** Small line under the label, e.g. "12 lessons". */
    note?: string;
    big?: boolean;
  }

  const { href, color, kicker, title, note, big = false }: Props = $props();
</script>

<a
  {href}
  class="group relative flex aspect-[4/5] flex-col justify-center rounded-r-lg rounded-l-sm p-4 pl-7 text-white transition-transform hover:-translate-y-1 focus-visible:-translate-y-1"
  style="background-color: {color}"
>
  <!-- spine -->
  <span
    class="absolute inset-y-0 left-0 w-3 rounded-l-sm bg-black/25"
    aria-hidden="true"
  ></span>
  <!-- name label, like the sticker on a school exercise book -->
  <span
    class="block rounded-sm bg-white/95 px-3 py-3 text-center text-[#1f2a44] shadow-[0_1px_0_rgba(0,0,0,0.15)]"
  >
    {#if kicker}
      <span
        class="block text-xs font-semibold tracking-widest text-[#55607a] uppercase"
        >{kicker}</span
      >
    {/if}
    <span
      class="block font-display leading-tight font-extrabold {big
        ? 'text-5xl'
        : 'text-xl break-words'}">{title}</span
    >
  </span>
  {#if note}
    <span class="mt-3 block text-center text-sm font-semibold text-white/90"
      >{note}</span
    >
  {/if}
</a>
