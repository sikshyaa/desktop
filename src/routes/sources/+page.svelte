<script lang="ts">
  import { api, errorMessage, type Source } from "$lib/api";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import TeacherNav from "$lib/components/TeacherNav.svelte";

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
    if (!confirm(`Remove “${s.name}”? The video files are not deleted.`))
      return;
    try {
      await api.deleteSource(s.id);
      load();
    } catch (e) {
      error = errorMessage(e);
    }
  }
</script>

<TeacherNav />

<div class="mb-2 flex flex-wrap items-center gap-4">
  <h1 class="text-3xl font-extrabold">Video folders</h1>
  <a href="/sources/edit" class="btn ml-auto"
    ><Icon name="plus" /> Add a folder</a
  >
</div>
<p class="mb-6 text-ink-soft">
  Each folder has a pattern that says how its video files are named. Two entries
  may use the same folder with different patterns.
</p>

{#if error}
  <p class="mb-4 text-accent">{error}</p>
{/if}

{#if loaded && sources.length === 0}
  <EmptyState title="No folders yet">
    Add the folder that holds your lesson videos and pick a naming pattern, such
    as the DLC naming convention.
  </EmptyState>
{:else}
  <ul class="space-y-3">
    {#each sources as s (s.id)}
      <li class="sheet flex flex-wrap items-start gap-4 p-4">
        <div class="min-w-0 flex-1">
          <p class="flex items-center gap-2 text-lg font-bold">
            <Icon name="folder" size={20} />{s.name}
          </p>
          <p class="font-mono text-xs break-all text-ink-soft">{s.path}</p>
          <pre
            class="mt-2 overflow-hidden rounded-sm bg-paper p-2 font-mono text-xs text-ink-soft">{s.pattern
              .split("\n")
              .filter((l) => l.trim().startsWith("match"))
              .join("\n")}</pre>
        </div>
        <div class="flex gap-2">
          <a href="/sources/edit?id={s.id}" class="btn-small">Edit</a>
          <button class="btn-small text-accent" onclick={() => remove(s)}
            >Remove</button
          >
        </div>
      </li>
    {/each}
  </ul>
{/if}
