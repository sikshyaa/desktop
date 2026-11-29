<script lang="ts">
  import { page } from "$app/state";
  import {
    api,
    errorMessage,
    subjectHref,
    syllabusLabel,
    type SearchResults,
  } from "$lib/api";
  import EmptyState from "$lib/components/EmptyState.svelte";

  const q = $derived(page.url.searchParams.get("q") ?? "");
  let results = $state<SearchResults | null>(null);
  let error = $state("");

  $effect(() => {
    const query = q;
    api
      .search(query, 100)
      .then((r) => (results = r))
      .catch((e) => (error = errorMessage(e)));
  });
</script>

<h1 class="mb-1 text-2xl font-bold">Search</h1>
{#if error}
  <p class="text-red-700">{error}</p>
{:else if results}
  <p class="mb-4 text-sm text-slate-600">
    {results.total} result{results.total === 1 ? "" : "s"} for “{results.query}”{results.total >
    results.results.length
      ? ` (showing the first ${results.results.length})`
      : ""}
  </p>
  {#if results.total === 0}
    <EmptyState title="Nothing found">
      Try fewer words, a teacher's name, a lesson number like 1.2, or “class 8”.
    </EmptyState>
  {:else}
    <ul class="card divide-y divide-slate-100 p-0">
      {#each results.results as r (r.lesson.id)}
        <li>
          <a
            href={subjectHref(r.class, r.subjectSlug, r.lesson.id)}
            class="block px-4 py-3 hover:bg-slate-50"
          >
            <p class="font-medium">
              {#if r.lesson.number}<span class="text-slate-500"
                  >{r.lesson.number}</span
                >{/if}
              {r.lesson.title}
            </p>
            <p class="text-sm text-slate-600">
              Class {r.class} · {r.subjectName} ({syllabusLabel(r.syllabus)}) ·
              Chapter {r.chapterNumber}{r.chapterTitle
                ? `: ${r.chapterTitle}`
                : ""}{r.lesson.teacher ? ` · ${r.lesson.teacher}` : ""}
            </p>
          </a>
        </li>
      {/each}
    </ul>
  {/if}
{/if}
