<script lang="ts">
  import { api, errorMessage, type Teacher } from "$lib/api";
  import EmptyState from "$lib/components/EmptyState.svelte";

  let teachers = $state<Teacher[]>([]);
  let loaded = $state(false);
  let error = $state("");

  $effect(() => {
    api
      .listTeachers()
      .then((t) => (teachers = t))
      .catch((e) => (error = errorMessage(e)))
      .finally(() => (loaded = true));
  });
</script>

<h1 class="mb-4 text-2xl font-bold">Teachers</h1>
{#if error}
  <p class="text-red-700">{error}</p>
{:else if loaded && teachers.length === 0}
  <EmptyState title="No teachers yet"
    >Teachers appear once lessons are found.</EmptyState
  >
{:else}
  <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
    {#each teachers as t (t.name)}
      <a
        href="/search?q={encodeURIComponent(t.name)}"
        class="card block hover:border-emerald-400"
      >
        <p class="font-semibold">{t.name || "Unknown teacher"}</p>
        <p class="text-sm text-slate-600">
          {t.lessonCount} lesson{t.lessonCount === 1 ? "" : "s"}
        </p>
        <div class="mt-2 flex flex-wrap gap-1">
          {#each t.subjects as s (s)}<span class="chip">{s}</span>{/each}
        </div>
      </a>
    {/each}
  </div>
{/if}
