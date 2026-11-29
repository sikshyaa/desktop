<script lang="ts">
  import { page } from "$app/state";
  import {
    api,
    errorMessage,
    syllabusLabel,
    type ClassDetail,
    type Syllabus,
  } from "$lib/api";
  import EmptyState from "$lib/components/EmptyState.svelte";

  const number = $derived(Number(page.params.number));
  const filter = $derived(
    page.url.searchParams.get("syllabus") as Syllabus | null,
  );

  let detail = $state<ClassDetail | null>(null);
  let loaded = $state(false);
  let error = $state("");

  $effect(() => {
    const n = number;
    const f = filter ?? undefined;
    loaded = false;
    api
      .getClass(n, f)
      .then((d) => (detail = d))
      .catch((e) => (error = errorMessage(e)))
      .finally(() => (loaded = true));
  });
</script>

<nav class="mb-2 text-sm text-slate-500">
  <a href="/" class="hover:underline">Classes</a> /
</nav>
<h1 class="mb-4 text-2xl font-bold">Class {number}</h1>

{#if error}
  <p class="text-red-700">{error}</p>
{:else if loaded && !detail}
  <EmptyState title="Class not found"
    >There are no lessons for class {number}.</EmptyState
  >
{:else if detail}
  {#if detail.syllabi.length > 1}
    <div class="mb-4 flex gap-2">
      <a href="?" class={filter ? "btn-secondary" : "btn"}>All</a>
      {#each detail.syllabi as s (s)}
        <a href="?syllabus={s}" class={filter === s ? "btn" : "btn-secondary"}
          >{syllabusLabel(s)}</a
        >
      {/each}
    </div>
  {/if}
  <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
    {#each detail.subjects as s (s.slug)}
      <a
        href="/class/{number}/subject/{s.slug}"
        class="card block hover:border-emerald-400"
      >
        <p class="text-lg font-semibold">{s.name}</p>
        <p class="mt-1 text-sm text-slate-600">
          {s.chapterCount} chapter{s.chapterCount === 1 ? "" : "s"} · {s.lessonCount}
          lesson{s.lessonCount === 1 ? "" : "s"}
        </p>
        {#if detail.syllabi.length > 1}
          <span class="chip mt-2 inline-block">{syllabusLabel(s.syllabus)}</span
          >
        {/if}
      </a>
    {/each}
  </div>
{/if}
