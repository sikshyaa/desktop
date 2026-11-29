<script lang="ts">
  import "./layout.css";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";

  const { children } = $props();

  let query = $state("");

  const links = [
    { href: "/", label: "Classes" },
    { href: "/teachers", label: "Teachers" },
    { href: "/library", label: "Library" },
    { href: "/sources", label: "Sources" },
  ];

  function isActive(href: string) {
    const path = page.url.pathname;
    return href === "/"
      ? path === "/" || path.startsWith("/class")
      : path.startsWith(href);
  }

  function submit(e: SubmitEvent) {
    e.preventDefault();
    const q = query.trim();
    if (q) goto(`/search?q=${encodeURIComponent(q)}`);
  }
</script>

<header
  class="sticky top-0 z-10 border-b border-slate-200 bg-white/90 backdrop-blur"
>
  <nav class="mx-auto flex max-w-6xl items-center gap-6 px-4 py-3">
    <a href="/" class="text-lg font-bold text-emerald-800">Sikshyaa</a>
    <ul class="flex gap-1">
      {#each links as link (link.href)}
        <li>
          <a
            href={link.href}
            class="rounded-md px-3 py-1.5 text-sm font-medium {isActive(
              link.href,
            )
              ? 'bg-emerald-50 text-emerald-800'
              : 'text-slate-600 hover:bg-slate-100'}">{link.label}</a
          >
        </li>
      {/each}
    </ul>
    <form class="ml-auto" onsubmit={submit} role="search">
      <input
        type="search"
        bind:value={query}
        placeholder="Search lessons, teachers, class 8…"
        class="w-72 rounded-lg border-slate-300 text-sm"
      />
    </form>
  </nav>
</header>

<main class="mx-auto max-w-6xl px-4 py-6">
  {@render children()}
</main>
