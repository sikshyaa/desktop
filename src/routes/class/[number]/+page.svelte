<script lang="ts">
  import { page } from "$app/state";
  import {
    api,
    errorMessage,
    type ClassDetail,
    type SubjectSummary,
  } from "$lib/api";
  import BookCover from "$lib/components/BookCover.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import { coverColor } from "$lib/covers";

  const number = $derived(Number(page.params.number));

  let detail = $state<ClassDetail | null>(null);
  let loaded = $state(false);
  let error = $state("");

  $effect(() => {
    const n = number;
    loaded = false;
    api
      .getClass(n)
      .then((d) => (detail = d))
      .catch((e) => (error = errorMessage(e)))
      .finally(() => (loaded = true));
  });

  // With both syllabi, show two shelves instead of a filter to operate.
  const shelves = $derived.by(() => {
    if (!detail) return [];
    const of = (s: string) => detail!.subjects.filter((x) => x.syllabus === s);
    return detail.syllabi.length > 1
      ? [
          { title: "New course", subjects: of("new") },
          { title: "Old course", subjects: of("old") },
        ]
      : [{ title: "", subjects: detail.subjects }];
  });

  const note = (s: SubjectSummary) =>
    `${s.lessonCount} ${s.lessonCount === 1 ? "lesson" : "lessons"}`;
</script>

<a href="/" class="back mb-2"><Icon name="back" /> All classes</a>
<h1 class="mb-6 text-3xl font-extrabold">Class {number}</h1>

{#if error}
  <p class="text-accent">{error}</p>
{:else if loaded && !detail}
  <EmptyState title="No lessons here">
    There are no lessons for class {number} yet.
  </EmptyState>
{:else}
  {#each shelves as shelf (shelf.title)}
    <section class="mb-10">
      {#if shelf.title}
        <h2 class="mb-4 text-xl font-bold">{shelf.title}</h2>
      {/if}
      <div class="grid grid-cols-2 gap-5 sm:grid-cols-3 md:grid-cols-4">
        {#each shelf.subjects as s (s.slug)}
          <BookCover
            href="/class/{number}/subject/{s.slug}"
            color={coverColor(s.name)}
            title={s.name}
            note={note(s)}
          />
        {/each}
      </div>
    </section>
  {/each}
{/if}
