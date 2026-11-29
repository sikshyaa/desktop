<script lang="ts">
  import {
    api,
    mediaUrl,
    type LessonProgress,
    type ProgressUpdate,
  } from "$lib/api";

  interface Props {
    lessonId: string;
    title: string;
    subtitle: string;
    href: string;
    /** Saved progress, used to resume where the student stopped. */
    progress?: LessonProgress;
    onprogress?: (p: LessonProgress) => void;
    onended?: () => void;
  }

  const {
    lessonId,
    title,
    subtitle,
    href,
    progress,
    onprogress,
    onended,
  }: Props = $props();

  /** How often playback position is saved while playing. */
  const SAVE_EVERY_MS = 5000;
  const MIN_RESUME_SECONDS = 10;

  let video = $state<HTMLVideoElement>();
  let failed = $state(false);
  let lastSave = 0;

  // Reset state when the lesson changes.
  $effect(() => {
    void lessonId;
    failed = false;
    lastSave = 0;
  });

  function update(): ProgressUpdate | null {
    if (!video) return null;
    return {
      position: video.currentTime,
      duration: Number.isFinite(video.duration) ? video.duration : 0,
      title,
      subtitle,
      href,
    };
  }

  async function save(complete = false) {
    const u = update();
    if (!u) return;
    lastSave = Date.now();
    try {
      const p = complete
        ? await api.completeLesson(lessonId, u)
        : await api.recordProgress(lessonId, u);
      onprogress?.(p);
    } catch (e) {
      console.warn("could not save progress", e);
    }
  }

  function resume() {
    if (!video || !progress || progress.completed) return;
    if (
      progress.position >= MIN_RESUME_SECONDS &&
      progress.position < video.duration - 5
    ) {
      video.currentTime = progress.position;
    }
  }

  function timeupdate() {
    if (Date.now() - lastSave >= SAVE_EVERY_MS) save();
  }
</script>

<div class="overflow-hidden rounded-md border border-line bg-black">
  {#key lessonId}
    <!-- svelte-ignore a11y_media_has_caption (lesson videos ship without caption files) -->
    <video
      bind:this={video}
      src={mediaUrl(lessonId)}
      class="aspect-video w-full"
      controls
      autoplay
      onloadedmetadata={resume}
      ontimeupdate={timeupdate}
      onpause={() => save()}
      onended={() => {
        save(true);
        onended?.();
      }}
      onerror={() => (failed = true)}
    ></video>
  {/key}
</div>
{#if failed}
  <p class="mt-2 text-accent">
    This video could not be played. Check that the drive is connected and that
    the file is an H.264 MP4, then rescan the library.
  </p>
{/if}
