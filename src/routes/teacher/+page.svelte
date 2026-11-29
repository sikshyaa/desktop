<script lang="ts">
  import { api, type LibraryStatus } from "$lib/api";
  import Icon, { type IconName } from "$lib/components/Icon.svelte";
  import TeacherNav from "$lib/components/TeacherNav.svelte";
  import { theme, type ThemeChoice } from "$lib/theme.svelte";

  let status = $state<LibraryStatus | null>(null);

  $effect(() => {
    api.libraryStatus().then((s) => (status = s));
  });

  const themes: { id: ThemeChoice; label: string; icon: IconName }[] = [
    { id: "system", label: "Same as computer", icon: "monitor" },
    { id: "light", label: "Paper (light)", icon: "sun" },
    { id: "dark", label: "Blackboard (dark)", icon: "moon" },
  ];
</script>

<TeacherNav />
<h1 class="mb-6 text-3xl font-extrabold">For teachers</h1>

<div class="grid gap-4 md:grid-cols-2">
  <a href="/library" class="sheet block p-5 hover:border-ink-soft">
    <h2 class="flex items-center gap-2 text-xl font-bold">
      <Icon name="library" /> Library
    </h2>
    {#if status}
      <p class="mt-2 text-ink-soft">
        {status.lessonCount} lessons in {status.classCount} classes.
      </p>
      {#if status.skipped.length}
        <p class="mt-1 flex items-center gap-1.5 font-semibold text-accent">
          <Icon name="warning" size={18} />
          {status.skipped.length} videos are not shown because of their names.
        </p>
      {:else if status.warnings.length}
        <p class="mt-1 flex items-center gap-1.5 font-semibold text-warn">
          <Icon name="warning" size={18} />
          {status.warnings.length} names look like mistakes.
        </p>
      {/if}
    {/if}
    <p class="mt-2 text-sm text-ink-soft">
      Look for new videos and check file names.
    </p>
  </a>

  <a href="/sources" class="sheet block p-5 hover:border-ink-soft">
    <h2 class="flex items-center gap-2 text-xl font-bold">
      <Icon name="folder" /> Video folders
    </h2>
    {#if status}
      <p class="mt-2 text-ink-soft">
        {status.sources.length}
        {status.sources.length === 1 ? "folder" : "folders"} added.
      </p>
    {/if}
    <p class="mt-2 text-sm text-ink-soft">
      Add a folder of videos and describe how its files are named.
    </p>
  </a>
</div>

<section class="sheet mt-4 p-5">
  <h2 class="mb-3 text-xl font-bold">Appearance</h2>
  <div class="flex flex-wrap gap-2" role="radiogroup" aria-label="Theme">
    {#each themes as t (t.id)}
      <button
        role="radio"
        aria-checked={theme.choice === t.id}
        class="btn-quiet {theme.choice === t.id
          ? 'border-ink bg-ink text-paper hover:border-ink'
          : ''}"
        onclick={() => theme.set(t.id)}
      >
        <Icon name={t.icon} />
        {t.label}
      </button>
    {/each}
  </div>
</section>
