<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import {
    api,
    errorMessage,
    subjectHref,
    type LessonProgress,
    type LessonView,
    type SubjectDetail,
  } from "$lib/api";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import VideoPlayer from "$lib/components/VideoPlayer.svelte";
  import { coverColor } from "$lib/covers";

  const cls = $derived(Number(page.params.number));
  const slug = $derived(page.params.slug ?? "");
  const lessonId = $derived(page.url.searchParams.get("lesson"));

  let subject = $state<SubjectDetail | null>(null);
  let progress = $state<Record<string, LessonProgress>>({});
  let loaded = $state(false);
  let error = $state("");

  $effect(() => {
    const [c, s] = [cls, slug];
    loaded = false;
    Promise.all([api.getSubject(c, s), api.progressMap()])
      .then(([d, p]) => {
        subject = d;
        progress = p;
      })
      .catch((e) => (error = errorMessage(e)))
      .finally(() => (loaded = true));
  });

  const lessons = $derived(subject?.chapters.flatMap((ch) => ch.lessons) ?? []);
  const currentIndex = $derived(lessons.findIndex((l) => l.id === lessonId));
  const current = $derived(currentIndex >= 0 ? lessons[currentIndex] : null);
  const next = $derived(
    currentIndex >= 0 ? lessons[currentIndex + 1] : undefined,
  );

  function open(l: LessonView) {
    goto(subjectHref(cls, slug, l.id), { replaceState: lessonId !== null });
  }

  function watched(id: string) {
    const p = progress[id];
    if (!p) return 0;
    if (p.completed) return 1;
    return p.duration > 0 ? Math.min(1, p.position / p.duration) : 0;
  }
</script>

<a href="/class/{cls}" class="back mb-2"><Icon name="back" /> Class {cls}</a>

{#if error}
  <p class="text-accent">{error}</p>
{:else if loaded && !subject}
  <EmptyState title="This book is missing">
    Ask a teacher to check the lessons.
  </EmptyState>
{:else if subject}
  <h1 class="mb-6 flex items-center gap-3 text-3xl font-extrabold">
    <span
      class="h-10 w-3 rounded-sm"
      style="background-color: {coverColor(subject.name)}"
      aria-hidden="true"
    ></span>
    {subject.name}
  </h1>

  {#if current}
    <section class="mb-8">
      <VideoPlayer
        lessonId={current.id}
        title={current.title}
        subtitle="Class {cls} · {subject.name}"
        href={subjectHref(cls, slug, current.id)}
        progress={progress[current.id]}
        onprogress={(p) => (progress = { ...progress, [p.lessonId]: p })}
      />
      <div class="mt-4 flex flex-wrap items-start gap-4">
        <div class="min-w-0 flex-1">
          <h2 class="text-2xl font-bold">{current.title}</h2>
          {#if current.teacher}
            <p class="text-ink-soft">{current.teacher}</p>
          {/if}
        </div>
        {#if next}
          <button class="btn" onclick={() => open(next)}>
            Next lesson <Icon name="next" />
          </button>
        {/if}
      </div>
    </section>
  {/if}

  <div class="space-y-6">
    {#each subject.chapters as ch (`${ch.number}-${ch.title}`)}
      <section class="notebook">
        <h2
          class="-ml-[4.5rem] border-b-2 border-rule py-3 pr-4 pl-[4.5rem] text-lg font-bold"
        >
          <span class="absolute left-0 w-14 text-center text-ink-soft"
            >{ch.number}</span
          >
          {ch.title || `Chapter ${ch.number}`}
        </h2>
        <ul class="ruled">
          {#each ch.lessons as l (l.id)}
            {@const w = watched(l.id)}
            {@const playing = l.id === lessonId}
            <li class="relative">
              <button
                class="flex min-h-16 w-full items-center gap-4 py-2 pr-4 text-left hover:bg-paper {playing
                  ? 'bg-paper'
                  : ''}"
                onclick={() => open(l)}
                aria-current={playing ? "true" : undefined}
              >
                <span
                  class="absolute left-0 w-14 text-center text-sm font-semibold text-ink-soft tabular-nums"
                  >{l.number}</span
                >
                <span
                  class="grid size-11 shrink-0 place-items-center rounded-full {w ===
                  1
                    ? 'bg-done text-paper'
                    : playing
                      ? 'bg-accent text-accent-ink'
                      : 'border-2 border-accent text-accent'}"
                >
                  <Icon name={w === 1 ? "check" : "play"} size={20} />
                </span>
                <span class="min-w-0 flex-1">
                  <span class="block text-lg leading-snug font-semibold"
                    >{l.title}</span
                  >
                  {#if l.teacher}
                    <span class="block text-sm text-ink-soft">{l.teacher}</span>
                  {/if}
                  {#if w > 0 && w < 1}
                    <span
                      class="mt-1 block h-1.5 w-32 overflow-hidden rounded-full bg-rule"
                    >
                      <span
                        class="block h-full bg-accent"
                        style="width: {w * 100}%"
                      ></span>
                    </span>
                  {/if}
                </span>
                {#if w === 1}<span class="text-sm font-semibold text-done"
                    >Watched</span
                  >{/if}
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/each}
  </div>
{/if}
