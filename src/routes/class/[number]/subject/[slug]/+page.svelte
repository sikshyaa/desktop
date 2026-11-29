<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import {
    api,
    errorMessage,
    subjectHref,
    syllabusLabel,
    type LessonProgress,
    type LessonView,
    type SubjectDetail,
  } from "$lib/api";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import VideoPlayer from "$lib/components/VideoPlayer.svelte";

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
    goto(subjectHref(cls, slug, l.id), {
      replaceState: lessonId !== null,
      noScroll: true,
    });
  }

  function watched(id: string) {
    const p = progress[id];
    if (!p) return 0;
    if (p.completed) return 1;
    return p.duration > 0 ? Math.min(1, p.position / p.duration) : 0;
  }
</script>

<nav class="mb-2 text-sm text-slate-500">
  <a href="/" class="hover:underline">Classes</a> /
  <a href="/class/{cls}" class="hover:underline">Class {cls}</a> /
</nav>

{#if error}
  <p class="text-red-700">{error}</p>
{:else if loaded && !subject}
  <EmptyState title="Subject not found"
    >It may have been renamed. Try rescanning the library.</EmptyState
  >
{:else if subject}
  <div class="mb-4 flex items-baseline gap-3">
    <h1 class="text-2xl font-bold">{subject.name}</h1>
    <span class="chip">{syllabusLabel(subject.syllabus)}</span>
  </div>

  <div class="grid gap-6 lg:grid-cols-[1fr_22rem]">
    <div>
      {#if current}
        <VideoPlayer
          lessonId={current.id}
          title={current.title}
          subtitle="Class {cls} · {subject.name}"
          href={subjectHref(cls, slug, current.id)}
          progress={progress[current.id]}
          onprogress={(p) => (progress = { ...progress, [p.lessonId]: p })}
          onended={() => next && open(next)}
        />
        <h2 class="mt-3 text-xl font-semibold">
          {#if current.number}<span class="text-slate-500"
              >{current.number}</span
            >{/if}
          {current.title}
        </h2>
        {#if current.teacher}<p class="text-sm text-slate-600">
            {current.teacher}
          </p>{/if}
        {#if next}
          <button class="btn-secondary mt-3" onclick={() => open(next)}
            >Next: {next.title}</button
          >
        {/if}
      {:else}
        <EmptyState title="Pick a lesson"
          >Choose a lesson from the list to start watching.</EmptyState
        >
      {/if}
    </div>

    <aside class="space-y-4">
      {#each subject.chapters as ch (`${ch.number}-${ch.title}`)}
        <section class="card p-0">
          <h3 class="border-b border-slate-100 px-4 py-2 text-sm font-semibold">
            Chapter {ch.number}{ch.title ? `: ${ch.title}` : ""}
          </h3>
          <ul>
            {#each ch.lessons as l (l.id)}
              {@const w = watched(l.id)}
              <li>
                <button
                  class="flex w-full items-start gap-3 px-4 py-2 text-left text-sm hover:bg-slate-50 {l.id ===
                  lessonId
                    ? 'bg-emerald-50'
                    : ''}"
                  onclick={() => open(l)}
                >
                  <span class="w-10 shrink-0 text-slate-500">{l.number}</span>
                  <span class="flex-1">
                    <span class="block">{l.title}</span>
                    {#if l.teacher}<span class="block text-xs text-slate-500"
                        >{l.teacher}</span
                      >{/if}
                    {#if w > 0}
                      <span class="mt-1 block h-1 rounded bg-slate-100">
                        <span
                          class="block h-1 rounded bg-emerald-600"
                          style="width: {w * 100}%"
                        ></span>
                      </span>
                    {/if}
                  </span>
                  {#if w === 1}<span class="text-emerald-700" title="Watched"
                      >✓</span
                    >{/if}
                </button>
              </li>
            {/each}
          </ul>
        </section>
      {/each}
    </aside>
  </div>
{/if}
