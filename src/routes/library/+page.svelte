<script lang="ts">
  import { api, errorMessage, type Issue, type LibraryStatus } from "$lib/api";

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

<div class="mb-4 flex items-center gap-4">
  <h1 class="text-2xl font-bold">Library</h1>
  <button class="btn ml-auto" onclick={rescan} disabled={scanning}>
    {scanning ? "Scanning…" : "Rescan"}
  </button>
</div>

{#if error}
  <p class="mb-4 text-red-700">{error}</p>
{/if}

{#if status}
  <p class="mb-4 text-sm text-slate-600">
    {status.lessonCount} lessons in {status.classCount} classes · scanned {new Date(
      status.scannedAt,
    ).toLocaleString()} in {status.scanMillis} ms
  </p>

  <h2 class="mb-2 text-lg font-semibold">Sources</h2>
  {#if status.sources.length === 0}
    <p class="mb-6 text-sm text-slate-600">
      No sources yet. <a class="text-emerald-700 underline" href="/sources/edit"
        >Add one</a
      >.
    </p>
  {:else}
    <ul class="card mb-6 divide-y divide-slate-100 p-0">
      {#each status.sources as s (s.id)}
        <li class="flex items-center gap-4 px-4 py-3">
          <div class="flex-1">
            <a
              class="font-medium hover:underline"
              href="/sources/edit?id={s.id}">{s.name}</a
            >
            <p class="text-xs break-all text-slate-500">{s.path}</p>
          </div>
          {#if s.error}
            <span class="text-sm text-red-700">{s.error}</span>
          {:else if !s.exists}
            <span class="text-sm text-amber-700"
              >Folder not found (drive not connected?)</span
            >
          {:else}
            <span class="text-sm text-slate-600">{s.lessonCount} lessons</span>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#each [{ title: "Skipped files", hint: "These videos do not match their source's pattern and will not appear in the app.", issues: status.skipped, tone: "text-red-700" }, { title: "Warnings", hint: "These videos appear in the app, but their names look like mistakes.", issues: status.warnings, tone: "text-amber-700" }] as group (group.title)}
    <h2 class="mb-1 text-lg font-semibold">
      {group.title} ({group.issues.length})
    </h2>
    <p class="mb-2 text-sm text-slate-600">{group.hint}</p>
    {#if group.issues.length}
      {#each bySource(group.issues) as [source, issues] (source)}
        <div class="card mb-4 p-0">
          <h3 class="border-b border-slate-100 px-4 py-2 text-sm font-semibold">
            {source}
          </h3>
          <ul class="divide-y divide-slate-100">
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
      <p class="mb-6 text-sm text-slate-500">None.</p>
    {/if}
  {/each}
{/if}
