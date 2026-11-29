<script lang="ts">
  import {
    api,
    errorMessage,
    type ClassSummary,
    type LessonProgress,
  } from "$lib/api";
  import EmptyState from "$lib/components/EmptyState.svelte";

  let classes = $state<ClassSummary[]>([]);
  let resume = $state<LessonProgress[]>([]);
  let loaded = $state(false);
  let error = $state("");

  $effect(() => {
    Promise.all([api.listClasses(), api.continueWatching(8)])
      .then(([c, r]) => {
        classes = c;
        resume = r;
      })
      .catch((e) => (error = errorMessage(e)))
      .finally(() => (loaded = true));
  });
</script>

{#if error}
  <p class="text-red-700">{error}</p>
{/if}

{#if resume.length}
  <section class="mb-8">
    <h2 class="mb-3 text-lg font-semibold">Continue watching</h2>
    <div class="grid grid-cols-2 gap-3 md:grid-cols-4">
      {#each resume as p (p.lessonId)}
        <a href={p.href} class="card block hover:border-emerald-400">
          <p class="truncate font-medium">{p.title}</p>
          <p class="truncate text-xs text-slate-500">{p.subtitle}</p>
          <div class="mt-3 h-1.5 rounded bg-slate-100">
            <div
              class="h-1.5 rounded bg-emerald-600"
              style="width: {p.duration > 0
                ? Math.min(100, (p.position / p.duration) * 100)
                : 0}%"
            ></div>
          </div>
        </a>
      {/each}
    </div>
  </section>
{/if}

<h1 class="mb-4 text-2xl font-bold">Classes</h1>
{#if loaded && classes.length === 0}
  <EmptyState title="No lessons yet">
    Add a video folder on the <a
      class="text-emerald-700 underline"
      href="/sources">Sources</a
    > page and write a pattern describing how its files are named.
  </EmptyState>
{:else}
  <div class="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4">
    {#each classes as c (c.number)}
      <a href="/class/{c.number}" class="card block hover:border-emerald-400">
        <p class="text-3xl font-bold text-emerald-800">Class {c.number}</p>
        <p class="mt-1 text-sm text-slate-600">
          {c.subjectCount} subject{c.subjectCount === 1 ? "" : "s"} · {c.lessonCount}
          lesson{c.lessonCount === 1 ? "" : "s"}
        </p>
      </a>
    {/each}
  </div>
{/if}
