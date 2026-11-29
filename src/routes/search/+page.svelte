<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import {
    api,
    errorMessage,
    subjectHref,
    type SearchResults,
    type Teacher,
  } from "$lib/api";
  import Icon from "$lib/components/Icon.svelte";
  import { coverColor } from "$lib/covers";

  const q = $derived(page.url.searchParams.get("q") ?? "");
  let query = $state("");
  let results = $state<SearchResults | null>(null);
  let teachers = $state<Teacher[]>([]);
  let error = $state("");

  $effect(() => {
    query = q;
    if (!q.trim()) {
      results = null;
      return;
    }
    api
      .search(q, 100)
      .then((r) => (results = r))
      .catch((e) => (error = errorMessage(e)));
  });

  $effect(() => {
    api.listTeachers().then((t) => (teachers = t.filter((x) => x.name)));
  });

  function submit(e: SubmitEvent) {
    e.preventDefault();
    goto(`/search?q=${encodeURIComponent(query.trim())}`, {
      replaceState: true,
      keepFocus: true,
    });
  }
</script>

<h1 class="mb-4 text-3xl font-extrabold">Find a lesson</h1>

<form onsubmit={submit} role="search" class="mb-6 flex gap-2">
  <input
    type="search"
    bind:value={query}
    placeholder="Type a lesson, teacher or subject"
    class="min-h-14 flex-1 rounded-md text-lg"
    aria-label="Search"
  />
  <button class="btn min-h-14"><Icon name="search" /> Search</button>
</form>

{#if error}
  <p class="text-accent">{error}</p>
{/if}

{#if results}
  {#if results.total === 0}
    <div class="sheet p-6 text-center">
      <p class="text-lg font-semibold">
        No lessons found for “{results.query}”.
      </p>
      <p class="text-ink-soft">Try a shorter word.</p>
    </div>
  {:else}
    <p class="mb-3 text-ink-soft">
      {results.total}
      {results.total === 1 ? "lesson" : "lessons"} found
    </p>
    <ul class="sheet ruled">
      {#each results.results as r (r.lesson.id)}
        <li>
          <a
            href={subjectHref(r.class, r.subjectSlug, r.lesson.id)}
            class="flex min-h-16 items-center gap-4 px-4 py-2 hover:bg-paper"
          >
            <span
              class="grid size-11 shrink-0 place-items-center rounded-full border-2 border-accent text-accent"
            >
              <Icon name="play" size={20} />
            </span>
            <span class="min-w-0 flex-1">
              <span class="block text-lg font-semibold">{r.lesson.title}</span>
              <span class="flex items-center gap-2 text-sm text-ink-soft">
                <span
                  class="inline-block size-3 rounded-sm"
                  style="background-color: {coverColor(r.subjectName)}"
                ></span>
                Class {r.class} · {r.subjectName}{r.lesson.teacher
                  ? ` · ${r.lesson.teacher}`
                  : ""}
              </span>
            </span>
          </a>
        </li>
      {/each}
    </ul>
  {/if}
{:else if teachers.length}
  <h2 class="mb-3 text-xl font-bold">Or pick a teacher</h2>
  <div class="flex flex-wrap gap-3">
    {#each teachers as t (t.name)}
      <a href="/search?q={encodeURIComponent(t.name)}" class="btn-quiet">
        <Icon name="person" />
        {t.name}
        <span class="text-sm font-normal text-ink-soft">{t.lessonCount}</span>
      </a>
    {/each}
  </div>
{/if}
