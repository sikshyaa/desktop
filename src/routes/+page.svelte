<script lang="ts">
  import {
    api,
    errorMessage,
    type ClassSummary,
    type LessonProgress,
  } from "$lib/api";
  import BookCover from "$lib/components/BookCover.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import { classColor } from "$lib/covers";

  let classes = $state<ClassSummary[]>([]);
  let resume = $state<LessonProgress[]>([]);
  let loaded = $state(false);
  let error = $state("");

  $effect(() => {
    Promise.all([api.listClasses(), api.continueWatching(3)])
      .then(([c, r]) => {
        classes = c;
        resume = r;
      })
      .catch((e) => (error = errorMessage(e)))
      .finally(() => (loaded = true));
  });

  const percent = (p: LessonProgress) =>
    p.duration > 0 ? Math.min(100, (p.position / p.duration) * 100) : 0;
</script>

{#if error}
  <p class="mb-4 text-accent">{error}</p>
{/if}

{#if resume.length}
  {@const [first, ...others] = resume}
  <section class="mb-10">
    <a
      href={first.href}
      class="sheet flex items-center gap-4 p-4 hover:border-ink-soft"
    >
      <span
        class="grid size-16 shrink-0 place-items-center rounded-full bg-accent text-accent-ink"
      >
        <Icon name="play" size={30} />
      </span>
      <span class="min-w-0 flex-1">
        <span class="block text-sm font-semibold text-ink-soft"
          >Continue watching</span
        >
        <span class="block truncate font-display text-xl font-bold"
          >{first.title}</span
        >
        <span class="block truncate text-ink-soft">{first.subtitle}</span>
        <span class="mt-2 block h-2 overflow-hidden rounded-full bg-rule">
          <span class="block h-full bg-accent" style="width: {percent(first)}%"
          ></span>
        </span>
      </span>
    </a>
    {#if others.length}
      <div class="mt-2 flex flex-wrap gap-2">
        {#each others as p (p.lessonId)}
          <a href={p.href} class="btn-small max-w-full">
            <Icon name="play" size={14} />
            <span class="truncate">{p.title}</span>
          </a>
        {/each}
      </div>
    {/if}
  </section>
{/if}

<h1 class="mb-5 text-3xl font-extrabold">Choose your class</h1>

{#if loaded && classes.length === 0}
  <EmptyState title="No lessons yet">
    Ask a teacher to add the lesson videos. Teachers can do this from
    <a class="font-semibold text-accent underline" href="/teacher"
      >For teachers</a
    >.
  </EmptyState>
{:else}
  <div class="grid grid-cols-2 gap-5 sm:grid-cols-3 md:grid-cols-4">
    {#each classes as c (c.number)}
      <BookCover
        href="/class/{c.number}"
        color={classColor(c.number)}
        kicker="Class"
        title={String(c.number)}
        note="{c.subjectCount} {c.subjectCount === 1 ? 'subject' : 'subjects'}"
        big
      />
    {/each}
  </div>
{/if}
