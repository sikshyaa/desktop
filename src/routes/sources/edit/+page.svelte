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

  const id = $derived(page.url.searchParams.get("id"));

  let name = $state("");
  let path = $state("");
  let pattern = $state("");
  let presets = $state<Preset[]>([]);
  let error = $state("");
  let saving = $state(false);

  // Live feedback while editing the pattern.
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

  // Recompile (debounced) whenever the pattern changes.
  $effect(() => {
    const src = pattern;
    const timer = setTimeout(() => {
      api
        .checkPattern(src)
        .then((i) => {
          info = i;
          compileError = null;
        })
        .catch((e: CommandError) => {
          info = null;
          compileError = e;
        });
    }, 250);
    return () => clearTimeout(timer);
  });

  // Re-run the sample file name against the pattern.
  $effect(() => {
    const [src, name] = [pattern, sample.trim()];
    if (!name) {
      test = null;
      return;
    }
    const timer = setTimeout(() => {
      api
        .testFileName(src, name)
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
    const p = presets.find(
      (p) => p.id === (e.currentTarget as HTMLSelectElement).value,
    );
    if (
      p &&
      (!pattern.trim() ||
        confirm("Replace the current pattern with this preset?"))
    ) {
      pattern = p.pattern;
    }
    (e.currentTarget as HTMLSelectElement).value = "";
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

<nav class="mb-2 text-sm text-slate-500">
  <a href="/sources" class="hover:underline">Sources</a> /
</nav>
<h1 class="mb-4 text-2xl font-bold">{id ? "Edit source" : "Add source"}</h1>

<form class="grid gap-6 lg:grid-cols-2" onsubmit={save}>
  <div class="space-y-4">
    <div>
      <label class="label" for="name">Name</label>
      <input
        id="name"
        class="w-full rounded-lg border-slate-300"
        bind:value={name}
        required
      />
    </div>
    <div>
      <label class="label" for="path">Video folder</label>
      <div class="flex gap-2">
        <input
          id="path"
          class="w-full rounded-lg border-slate-300"
          bind:value={path}
          required
        />
        <button type="button" class="btn-secondary" onclick={browse}
          >Browse…</button
        >
      </div>
    </div>
    <div>
      <div class="mb-1 flex items-center">
        <label class="label mb-0" for="pattern">Pattern</label>
        <select
          class="ml-auto rounded-lg border-slate-300 py-1 text-sm"
          onchange={usePreset}
        >
          <option value="">Start from a preset…</option>
          {#each presets as p (p.id)}<option value={p.id}>{p.name}</option
            >{/each}
        </select>
      </div>
      <textarea
        id="pattern"
        class="h-80 w-full rounded-lg border-slate-300 font-mono text-sm {compileError
          ? 'border-red-400'
          : ''}"
        spellcheck="false"
        bind:value={pattern}></textarea>
      {#if compileError}
        <p class="mt-1 text-sm text-red-700">{errorMessage(compileError)}</p>
      {:else if info}
        <p class="mt-1 text-sm text-emerald-700">
          Pattern OK · reads .{info.extensions.join(", .")} files · {info
            .templates.length} match line{info.templates.length === 1
            ? ""
            : "s"}
        </p>
      {/if}
    </div>
    {#if error}<p class="text-red-700">{error}</p>{/if}
    <div class="flex gap-2">
      <button class="btn" disabled={saving || !!compileError}
        >{saving ? "Saving…" : "Save"}</button
      >
      <button
        type="button"
        class="btn-secondary"
        onclick={runPreview}
        disabled={previewing || !path || !!compileError}
      >
        {previewing ? "Scanning…" : "Preview folder"}
      </button>
    </div>
  </div>

  <div class="space-y-4">
    <details class="card text-sm" open={!id}>
      <summary class="cursor-pointer font-semibold">How patterns work</summary>
      <div class="prose prose-sm mt-2 max-w-none">
        <p>
          A pattern is a small program. <code>match</code> lines describe file names
          (without the extension); the first that fits wins. Inside a template:
        </p>
        <ul>
          <li>
            <code>{"{field}"}</code> captures text into a field:
            <code>teacher</code>,
            <code>class</code>, <code>subject</code>, <code>syllabus</code>,
            <code>chapter</code>,
            <code>chapter_title</code>, <code>lesson</code>,
            <code>lesson_title</code>, or the scratch field <code>rest</code>.
            <code>{"{_}"}</code> ignores text.
          </li>
          <li>
            <code>[ ... ]</code> marks an optional part. Spaces match one or more
            spaces.
          </li>
          <li>
            A capture stops at the first place the text after it appears. <code
              >class</code
            >
            and
            <code>chapter</code> must be whole numbers and <code>lesson</code> a number
            like 1.2, otherwise the next match is tried.
          </li>
        </ul>
        <p>
          After a match, these run top to bottom, each optionally ending with <code
            >when …</code
          >:
        </p>
        <ul>
          <li><code>let field = expression</code> sets a field</li>
          <li>
            <code>warn "message"</code> keeps the lesson but reports a warning
          </li>
          <li><code>reject "message"</code> skips the file</li>
        </ul>
        <p>
          Expressions support <code>+ - * / %</code>,
          <code>== != &lt; &lt;= &gt; &gt;=</code>,
          <code>and or not in</code>, lists <code>["OLD", "NEW"]</code>, strings
          with
          <code>{"{field}"}</code> inside, and functions: upper, lower, trim, title,
          len, int, text, major, minor, is_number, is_int, replace, contains, starts_with,
          ends_with, default.
        </p>
        <p>
          <code>class</code> and <code>subject</code> are required.
          <code>chapter</code>
          defaults to the whole part of <code>lesson</code>.
        </p>
      </div>
    </details>

    <div class="card">
      <label class="label" for="sample">Try a file name</label>
      <input
        id="sample"
        class="w-full rounded-lg border-slate-300 font-mono text-sm"
        placeholder="Arjun Khatiwada - 1.2 - Factorization - Polynomials - Mathematics - OLD - 8.mp4"
        bind:value={sample}
      />
      {#if test}
        {#if test.entry}
          <table class="mt-3 w-full text-sm">
            <tbody>
              {#each fieldRows(test) as [field, value] (field)}
                <tr class="border-b border-slate-100">
                  <td class="py-1 pr-4 font-mono text-slate-500">{field}</td>
                  <td class="py-1">{value}</td>
                </tr>
              {/each}
            </tbody>
          </table>
          {#each test.entry.warnings as w, i (i)}<p
              class="mt-1 text-sm text-amber-700"
            >
              ⚠ {w}
            </p>{/each}
        {:else}
          <p class="mt-2 text-sm text-red-700">Skipped: {test.message}</p>
        {/if}
      {/if}
    </div>

    {#if preview}
      <div class="card">
        <h2 class="font-semibold">
          Preview: {preview.lessonCount} lessons in {preview.classCount} classes,
          {preview.skipped.length} skipped, {preview.warnings.length} warnings
        </h2>
        {#if preview.skipped.length}
          <h3 class="mt-3 text-sm font-semibold text-red-700">Skipped</h3>
          <ul class="max-h-40 overflow-auto text-xs">
            {#each preview.skipped as s, i (i)}<li class="py-1">
                <span class="font-mono">{s.path}</span> — {s.message}
              </li>{/each}
          </ul>
        {/if}
        {#if preview.warnings.length}
          <h3 class="mt-3 text-sm font-semibold text-amber-700">Warnings</h3>
          <ul class="max-h-40 overflow-auto text-xs">
            {#each preview.warnings as w, i (i)}<li class="py-1">
                <span class="font-mono">{w.path}</span> — {w.message}
              </li>{/each}
          </ul>
        {/if}
        {#if preview.lessons.length}
          <div class="mt-3 max-h-96 overflow-auto">
            <table class="w-full text-xs">
              <thead class="sticky top-0 bg-white text-left text-slate-500">
                <tr>
                  <th class="py-1 pr-2">Class</th><th class="pr-2">Subject</th
                  ><th class="pr-2">Ch.</th><th class="pr-2">Lesson</th><th
                    >Teacher</th
                  >
                </tr>
              </thead>
              <tbody>
                {#each preview.lessons as l (l.path)}
                  <tr class="border-t border-slate-100" title={l.path}>
                    <td class="py-1 pr-2">{l.class}</td>
                    <td class="pr-2"
                      >{l.subject}
                      <span class="text-slate-400">({l.syllabus})</span></td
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
      </div>
    {/if}
  </div>
</form>
