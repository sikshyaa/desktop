<script lang="ts">
  import { api, errorMessage, type Issue, type LibraryStatus } from "$lib/api";
  import Icon from "$lib/components/Icon.svelte";
  import TeacherNav from "$lib/components/TeacherNav.svelte";

  let status = $state<LibraryStatus | null>(null);
  let scanning = $state(false);
  let error = $state("");

  $effect(() => {
    api
      .libraryStatus()
      .then((s) => (status = s))
      .catch((e) => (error = errorMessage(e)));
  });

  async function rescan() {
    scanning = true;
    error = "";
    try {
      status = await api.rescan();
    } catch (e) {
      error = errorMessage(e);
    } finally {
      scanning = false;
    }
  }

  function bySource(issues: Issue[]) {
    const groups = new Map<string, Issue[]>();
    for (const i of issues)
      groups.set(i.source, [...(groups.get(i.source) ?? []), i]);
    return [...groups.entries()];
  }
</script>

<TeacherNav />

<div class="mb-2 flex flex-wrap items-center gap-4">
  <h1 class="text-3xl font-extrabold">Library</h1>
  <button class="btn ml-auto" onclick={rescan} disabled={scanning}>
    <Icon name="refresh" />
    {scanning ? "Looking…" : "Look for new videos"}
  </button>
</div>

{#if error}
  <p class="mb-4 text-accent">{error}</p>
{/if}

{#if status}
  <p class="mb-6 text-ink-soft">
    {status.lessonCount} lessons in {status.classCount} classes · checked {new Date(
      status.scannedAt,
    ).toLocaleString()}
  </p>

  <h2 class="mb-3 text-xl font-bold">Video folders</h2>
  {#if status.sources.length === 0}
    <p class="mb-8 text-ink-soft">
      No folders yet.
      <a class="font-semibold text-accent underline" href="/sources/edit"
        >Add one</a
      >.
    </p>
  {:else}
    <ul class="sheet ruled mb-8">
      {#each status.sources as s (s.id)}
        <li class="flex flex-wrap items-center gap-x-4 gap-y-1 px-4 py-3">
          <div class="min-w-0 flex-1">
            <a
              class="font-semibold hover:underline"
              href="/sources/edit?id={s.id}">{s.name}</a
            >
            <p class="font-mono text-xs break-all text-ink-soft">{s.path}</p>
          </div>
          {#if s.error}
            <span class="text-sm font-semibold text-accent">{s.error}</span>
          {:else if !s.exists}
            <span class="text-sm font-semibold text-warn"
              >Folder not found — is the drive plugged in?</span
            >
          {:else}
            <span class="text-ink-soft">{s.lessonCount} lessons</span>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#each [{ title: "Not shown", hint: "These videos do not match their folder's naming pattern, so students cannot see them.", issues: status.skipped, tone: "text-accent" }, { title: "Check these names", hint: "These videos are shown, but their names look like mistakes.", issues: status.warnings, tone: "text-warn" }] as group (group.title)}
    <h2 class="mb-1 flex items-center gap-2 text-xl font-bold">
      {#if group.issues.length}<Icon name="warning" class={group.tone} />{/if}
      {group.title} ({group.issues.length})
    </h2>
    <p class="mb-3 text-ink-soft">{group.hint}</p>
    {#if group.issues.length}
      {#each bySource(group.issues) as [source, issues] (source)}
        <div class="sheet mb-6">
          <h3 class="border-b border-line px-4 py-2 text-sm font-bold">
            {source}
          </h3>
          <ul class="ruled">
            {#each issues as i, n (n)}
              <li class="px-4 py-2 text-sm">
                <p class="font-mono break-all">{i.path}</p>
                <p class={group.tone}>{i.message}</p>
              </li>
            {/each}
          </ul>
        </div>
      {/each}
    {:else}
      <p class="mb-8 text-ink-soft">Nothing to fix.</p>
    {/if}
  {/each}
{/if}
