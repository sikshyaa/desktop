<script lang="ts">
  import { EditorState } from "@codemirror/state";
  import { EditorView } from "@codemirror/view";
  import { onDestroy, onMount } from "svelte";
  import { patternEditorExtensions } from "$lib/pattern-lang/editor";

  interface Props {
    value: string;
    /** Compiles the pattern; rejects with a CommandError on mistakes. */
    check: (src: string) => Promise<unknown>;
    label?: string;
  }

  let { value = $bindable(), check, label = "Pattern" }: Props = $props();

  let host: HTMLDivElement;
  let view: EditorView | undefined;

  onMount(() => {
    view = new EditorView({
      parent: host,
      state: EditorState.create({
        doc: value,
        extensions: [
          patternEditorExtensions(check),
          EditorView.contentAttributes.of({ "aria-label": label }),
          EditorView.updateListener.of((u) => {
            if (u.docChanged) value = u.state.doc.toString();
          }),
        ],
      }),
    });
  });

  // Replace the document when the value changes from outside (loading a
  // source, picking a preset).
  $effect(() => {
    const v = value;
    if (view && v !== view.state.doc.toString()) {
      view.dispatch({
        changes: { from: 0, to: view.state.doc.length, insert: v },
      });
    }
  });

  onDestroy(() => view?.destroy());
</script>

<div bind:this={host} class="h-96"></div>
