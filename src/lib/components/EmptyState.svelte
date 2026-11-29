<script lang="ts">
  import type { Snippet } from "svelte";

  const { title, children }: { title: string; children?: Snippet } = $props();
</script>

<div class="card py-12 text-center">
  <h2 class="text-lg font-semibold text-slate-800">{title}</h2>
  {#if children}
    <div class="mx-auto mt-2 max-w-md text-sm text-slate-600">
      {@render children()}
    </div>
  {/if}
</div>
