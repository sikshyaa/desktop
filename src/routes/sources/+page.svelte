<script lang="ts">
  import { api, errorMessage, type Source } from "$lib/api";
  import EmptyState from "$lib/components/EmptyState.svelte";

  let sources = $state<Source[]>([]);
  let loaded = $state(false);
  let error = $state("");

  function load() {
    api
      .listSources()
      .then((s) => (sources = s))
      .catch((e) => (error = errorMessage(e)))
      .finally(() => (loaded = true));
  }

  $effect(load);

  async function remove(s: Source) {
    if (
      !confirm(
        `Remove the source “${s.name}”? The video files are not deleted.`,
      )
    )
      return;
    try {
      await api.deleteSource(s.id);
      load();
    } catch (e) {
      error = errorMessage(e);
    }
  }
</script>

<div class="mb-4 flex items-center gap-4">
  <div>
    <h1 class="text-2xl font-bold">Sources</h1>
    <p class="text-sm text-slate-600">
      A source is a video folder plus a pattern describing how its files are
      named. Several sources may share a folder.
    </p>
  </div>
  <a href="/sources/edit" class="btn ml-auto">Add source</a>
</div>

{#if error}
  <p class="mb-4 text-red-700">{error}</p>
{/if}

{#if loaded && sources.length === 0}
  <EmptyState title="No sources yet">
    Add the folder holding your videos and pick a pattern, such as the DLC
    naming convention.
  </EmptyState>
{:else}
  <ul class="space-y-3">
    {#each sources as s (s.id)}
      <li class="card flex items-start gap-4">
        <div class="min-w-0 flex-1">
          <p class="font-semibold">{s.name}</p>
          <p class="text-sm break-all text-slate-600">{s.path}</p>
          <pre
            class="mt-2 max-h-24 overflow-hidden rounded bg-slate-50 p-2 text-xs text-slate-600">{s.pattern
              .split("\n")
              .filter((l) => l.trim().startsWith("match"))
              .join("\n")}</pre>
        </div>
        <a href="/sources/edit?id={s.id}" class="btn-secondary">Edit</a>
        <button class="btn-danger" onclick={() => remove(s)}>Remove</button>
      </li>
    {/each}
  </ul>
{/if}
