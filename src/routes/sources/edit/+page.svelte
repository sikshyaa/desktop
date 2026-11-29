<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { open } from "@tauri-apps/plugin-dialog";
  import {
    api,
    errorMessage,
    type CommandError,
    type FileNameTest,
    type PatternInfo,
    type Preset,
    type Preview,
  } from "$lib/api";
  import Icon from "$lib/components/Icon.svelte";
  import PatternEditor from "$lib/components/PatternEditor.svelte";
  import TeacherNav from "$lib/components/TeacherNav.svelte";

  const id = $derived(page.url.searchParams.get("id"));

  let name = $state("");
  let path = $state("");
  let pattern = $state("");
  let presets = $state<Preset[]>([]);
  let error = $state("");
  let saving = $state(false);

  let info = $state<PatternInfo | null>(null);
  let compileError = $state<CommandError | null>(null);
  let sample = $state("");
  let test = $state<FileNameTest | null>(null);
  let preview = $state<Preview | null>(null);
  let previewing = $state(false);

  $effect(() => {
    api.presets().then((p) => {
      presets = p;
      if (!id && !pattern) pattern = p[0]?.pattern ?? "";
    });
  });

  $effect(() => {
    if (!id) return;
    api
      .getSource(id)
      .then((s) => {
        name = s.name;
        path = s.path;
        pattern = s.pattern;
      })
      .catch((e) => (error = errorMessage(e)));
  });

  /** Used by the editor's linter; also keeps the summary line up to date. */
  async function check(src: string) {
    try {
      info = await api.checkPattern(src);
      compileError = null;
      return info;
    } catch (e) {
      info = null;
      compileError = e as CommandError;
      throw e;
    }
  }

  // Re-run the sample file name whenever it or the pattern changes.
  $effect(() => {
    const [src, file] = [pattern, sample.trim()];
    if (!file) {
      test = null;
      return;
    }
    const timer = setTimeout(() => {
      api
        .testFileName(src, file)
        .then((t) => (test = t))
        .catch(() => (test = null));
    }, 250);
    return () => clearTimeout(timer);
  });

  async function browse() {
    const picked = await open({
      directory: true,
      multiple: false,
      defaultPath: path || undefined,
    });
    if (typeof picked === "string") {
      path = picked;
      if (!name) name = picked.split(/[\\/]/).filter(Boolean).pop() ?? "";
    }
  }

  function usePreset(e: Event) {
    const select = e.currentTarget as HTMLSelectElement;
    const p = presets.find((p) => p.id === select.value);
    if (
      p &&
      (!pattern.trim() ||
        confirm("Replace the current pattern with this preset?"))
    ) {
      pattern = p.pattern;
    }
    select.value = "";
  }

  async function runPreview() {
    previewing = true;
    error = "";
    try {
      preview = await api.previewSource(path, pattern, 200);
    } catch (e) {
      error = errorMessage(e);
      preview = null;
    } finally {
      previewing = false;
    }
  }

  async function save(e: SubmitEvent) {
    e.preventDefault();
    saving = true;
    error = "";
    try {
      const source = { name, path, pattern };
      if (id) await api.editSource(id, source);
      else await api.createSource(source);
      goto("/sources");
    } catch (e) {
      error = errorMessage(e);
    } finally {
      saving = false;
    }
  }

  const fieldRows = (t: FileNameTest) =>
    t.entry
      ? [
          ["class", t.entry.class],
          ["subject", t.entry.subject],
          ["syllabus", t.entry.syllabus],
          ["chapter", t.entry.chapter],
          ["chapter_title", t.entry.chapterTitle],
          ["lesson", t.entry.lesson],
          ["lesson_title", t.entry.lessonTitle],
          ["teacher", t.entry.teacher],
        ]
      : [];
</script>

<TeacherNav />
<h1 class="mb-6 text-3xl font-extrabold">
  {id ? "Edit video folder" : "Add a video folder"}
</h1>

<form class="space-y-6" onsubmit={save}>
  <div class="grid gap-4 md:grid-cols-2">
    <div>
      <label class="label" for="name">Name</label>
      <input
        id="name"
        class="min-h-12 w-full rounded-md"
        bind:value={name}
        placeholder="e.g. DLC videos"
        required
      />
    </div>
    <div>
      <label class="label" for="path">Folder</label>
      <div class="flex gap-2">
        <input
          id="path"
          class="min-h-12 w-full rounded-md font-mono text-sm"
          bind:value={path}
          required
        />
        <button type="button" class="btn-quiet" onclick={browse}>
          <Icon name="folder" /> Choose
        </button>
      </div>
    </div>
  </div>

  <div class="grid gap-6 lg:grid-cols-[1fr_20rem]">
    <div>
      <div class="mb-1 flex flex-wrap items-end gap-2">
        <span class="label mb-0">Naming pattern</span>
        <select
          class="ml-auto min-h-9 rounded-md py-1 text-sm"
          onchange={usePreset}
          aria-label="Start from a preset"
        >
          <option value="">Start from a preset…</option>
          {#each presets as p (p.id)}<option value={p.id}>{p.name}</option
            >{/each}
        </select>
      </div>
      <PatternEditor bind:value={pattern} {check} label="Naming pattern" />
      <p class="mt-2 min-h-6 text-sm" aria-live="polite">
        {#if compileError}
          <span class="font-semibold text-accent"
            >Line {compileError.line}: {compileError.message}</span
          >
        {:else if info}
          <span class="text-done"
            >✓ Pattern is correct · reads .{info.extensions.join(", .")} files</span
          >
        {/if}
      </p>
    </div>

    <details class="sheet self-start p-4 text-sm" open={!id}>
      <summary class="cursor-pointer font-bold">How patterns work</summary>
      <div class="mt-2 space-y-2 text-ink-soft">
        <p>
          <code class="text-ink">match</code> describes a file name (without
          <code>.mp4</code>). The first one that fits is used.
        </p>
        <p>
          <code class="text-ink">{"{class}"}</code> takes the text at that spot.
          Fields: teacher, class, subject, syllabus, chapter, chapter_title,
          lesson, lesson_title, rest.
          <code class="text-ink">{"{_}"}</code> ignores text.
          <code class="text-ink">[ … ]</code> is optional.
        </p>
        <p>
          <code class="text-ink">class</code> and
          <code class="text-ink">subject</code> are required.
        </p>
        <p>
          Then <code class="text-ink">let</code>,
          <code class="text-ink">warn</code> and
          <code class="text-ink">reject</code> lines can fix or check values,
          each with an optional <code class="text-ink">when …</code>.
        </p>
        <p>Press <kbd>Ctrl</kbd>+<kbd>Space</kbd> for suggestions.</p>
      </div>
    </details>
  </div>

  <div class="sheet p-4">
    <label class="label" for="sample">Try a file name</label>
    <input
      id="sample"
      class="min-h-12 w-full rounded-md font-mono text-sm"
      placeholder="Arjun Khatiwada - 1.2 - Factorization - Polynomials - Mathematics - OLD - 8.mp4"
      bind:value={sample}
    />
    {#if test}
      {#if test.entry}
        <table class="mt-3 w-full text-sm">
          <tbody class="ruled">
            {#each fieldRows(test) as [field, value] (field)}
              <tr>
                <td class="w-36 py-1 pr-4 font-mono text-(--hl-field)"
                  >{field}</td
                >
                <td class="py-1">{value}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        {#each test.entry.warnings as w, i (i)}
          <p class="mt-1 flex items-center gap-1.5 text-sm text-warn">
            <Icon name="warning" size={16} />{w}
          </p>
        {/each}
      {:else}
        <p class="mt-2 font-semibold text-accent">
          Not shown: {test.message}
        </p>
      {/if}
    {/if}
  </div>

  {#if error}<p class="font-semibold text-accent">{error}</p>{/if}

  <div class="flex flex-wrap gap-2">
    <button class="btn" disabled={saving || !!compileError}>
      <Icon name="check" />{saving ? "Saving…" : "Save"}
    </button>
    <button
      type="button"
      class="btn-quiet"
      onclick={runPreview}
      disabled={previewing || !path || !!compileError}
    >
      <Icon name="search" />
      {previewing ? "Looking…" : "Preview this folder"}
    </button>
  </div>

  {#if preview}
    <section class="sheet p-4">
      <h2 class="text-lg font-bold">
        {preview.lessonCount} lessons in {preview.classCount} classes ·
        {preview.skipped.length} not shown · {preview.warnings.length} to check
      </h2>
      {#if preview.skipped.length}
        <h3 class="mt-3 text-sm font-bold text-accent">Not shown</h3>
        <ul class="ruled max-h-40 overflow-auto text-xs">
          {#each preview.skipped as s, i (i)}
            <li class="py-1">
              <span class="font-mono">{s.path}</span> — {s.message}
            </li>
          {/each}
        </ul>
      {/if}
      {#if preview.warnings.length}
        <h3 class="mt-3 text-sm font-bold text-warn">Check these names</h3>
        <ul class="ruled max-h-40 overflow-auto text-xs">
          {#each preview.warnings as w, i (i)}
            <li class="py-1">
              <span class="font-mono">{w.path}</span> — {w.message}
            </li>
          {/each}
        </ul>
      {/if}
      {#if preview.lessons.length}
        <div class="mt-3 max-h-96 overflow-auto">
          <table class="w-full text-sm">
            <thead class="sticky top-0 bg-sheet text-left text-ink-soft">
              <tr>
                <th class="py-1 pr-2">Class</th>
                <th class="pr-2">Subject</th>
                <th class="pr-2">Chapter</th>
                <th class="pr-2">Lesson</th>
                <th>Teacher</th>
              </tr>
            </thead>
            <tbody class="ruled">
              {#each preview.lessons as l (l.path)}
                <tr title={l.path}>
                  <td class="py-1 pr-2">{l.class}</td>
                  <td class="pr-2"
                    >{l.subject}
                    <span class="text-ink-soft">({l.syllabus})</span></td
                  >
                  <td class="pr-2">{l.chapter} {l.chapterTitle}</td>
                  <td class="pr-2">{l.lesson} {l.lessonTitle}</td>
                  <td>{l.teacher}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </section>
  {/if}
</form>
