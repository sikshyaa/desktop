<script lang="ts">
  import "./layout.css";
  import { page } from "$app/state";
  import Icon from "$lib/components/Icon.svelte";
  import { theme } from "$lib/theme.svelte";

  const { children } = $props();

  $effect(() => theme.init());

  const inTeacherArea = $derived(
    ["/teacher", "/library", "/sources"].some((p) =>
      page.url.pathname.startsWith(p),
    ),
  );
</script>

<header class="border-b border-line bg-sheet">
  <nav class="mx-auto flex max-w-5xl items-center gap-2 px-4 py-2">
    <a
      href="/"
      class="mr-auto flex min-h-12 items-center gap-2 rounded-md pr-3 font-display text-xl font-extrabold"
    >
      <span
        class="grid size-9 place-items-center rounded-sm bg-accent text-accent-ink"
      >
        <Icon name="book" size={20} />
      </span>
      Sikshyaa
    </a>
    <a href="/" class="btn-quiet border-transparent">
      <Icon name="home" /> Home
    </a>
    <a href="/search" class="btn-quiet border-transparent">
      <Icon name="search" /> Search
    </a>
  </nav>
</header>

<main class="mx-auto max-w-5xl px-4 py-6">
  {@render children()}
</main>

{#if !inTeacherArea}
  <footer class="mx-auto max-w-5xl px-4 pt-6 pb-8 text-right">
    <a
      href="/teacher"
      class="inline-flex items-center gap-1.5 text-sm text-ink-soft hover:text-ink"
    >
      <Icon name="gear" size={16} /> For teachers
    </a>
  </footer>
{/if}
