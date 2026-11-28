// Typed wrappers around the Tauri commands in src-tauri/src/lib.rs.
// Keep the shapes in sync with the serde types in sikshyaa_core.

import { convertFileSrc, invoke } from "@tauri-apps/api/core";

export type Syllabus = "old" | "new";

export interface Source {
  id: string;
  name: string;
  path: string;
  pattern: string;
}

export interface NewSource {
  name: string;
  path: string;
  pattern: string;
}

export interface Preset {
  id: string;
  name: string;
  description: string;
  pattern: string;
}

export interface CommandError {
  message: string;
  line: number | null;
  column: number | null;
}

export interface PatternInfo {
  extensions: string[];
  templates: string[];
}

export interface Entry {
  teacher: string;
  lesson: string;
  chapter: number;
  chapterTitle: string;
  lessonTitle: string;
  subject: string;
  syllabus: Syllabus;
  class: number;
  warnings: string[];
}

export interface FileNameTest {
  entry: Entry | null;
  message: string | null;
}

export interface Issue {
  source: string;
  path: string;
  message: string;
}

export interface PreviewRow {
  path: string;
  class: number;
  subject: string;
  syllabus: Syllabus;
  chapter: number;
  chapterTitle: string;
  lesson: string;
  lessonTitle: string;
  teacher: string;
}

export interface Preview {
  lessonCount: number;
  classCount: number;
  lessons: PreviewRow[];
  skipped: Issue[];
  warnings: Issue[];
}

export interface SourceStatus {
  id: string;
  name: string;
  path: string;
  exists: boolean;
  lessonCount: number;
  error: string | null;
}

export interface LibraryStatus {
  scannedAt: number;
  scanMillis: number;
  classCount: number;
  lessonCount: number;
  sources: SourceStatus[];
  skipped: Issue[];
  warnings: Issue[];
}

export interface ClassSummary {
  number: number;
  subjectCount: number;
  lessonCount: number;
  syllabi: Syllabus[];
}

export interface SubjectSummary {
  slug: string;
  name: string;
  syllabus: Syllabus;
  chapterCount: number;
  lessonCount: number;
}

export interface ClassDetail {
  number: number;
  syllabi: Syllabus[];
  subjects: SubjectSummary[];
}

export interface LessonView {
  id: string;
  number: string;
  title: string;
  teacher: string;
}

export interface ChapterView {
  number: number;
  title: string;
  lessons: LessonView[];
}

export interface SubjectDetail {
  class: number;
  slug: string;
  name: string;
  syllabus: Syllabus;
  chapters: ChapterView[];
}

export interface LessonContext {
  class: number;
  subjectSlug: string;
  subjectName: string;
  syllabus: Syllabus;
  chapterNumber: number;
  chapterTitle: string;
  lesson: LessonView;
}

export interface SearchResults {
  query: string;
  total: number;
  results: LessonContext[];
}

export interface Teacher {
  name: string;
  lessonCount: number;
  subjects: string[];
}

export interface LessonProgress {
  lessonId: string;
  position: number;
  duration: number;
  completed: boolean;
  updatedAt: number;
  title: string;
  subtitle: string;
  href: string;
}

export interface ProgressUpdate {
  position: number;
  duration: number;
  title: string;
  subtitle: string;
  href: string;
}

/** Turns anything thrown by `invoke` into a displayable message. */
export function errorMessage(e: unknown): string {
  if (e && typeof e === "object" && "message" in e) {
    const err = e as CommandError;
    return err.line
      ? `Line ${err.line}, column ${err.column}: ${err.message}`
      : err.message;
  }
  return String(e);
}

/** URL of a lesson's video, served by the `media://` protocol. */
export const mediaUrl = (lessonId: string) => convertFileSrc(lessonId, "media");

export const subjectHref = (cls: number, slug: string, lessonId?: string) =>
  `/class/${cls}/subject/${encodeURIComponent(slug)}` +
  (lessonId ? `?lesson=${encodeURIComponent(lessonId)}` : "");

export const syllabusLabel = (s: Syllabus) =>
  s === "old" ? "Old syllabus" : "New syllabus";

export const api = {
  listSources: () => invoke<Source[]>("list_sources"),
  getSource: (id: string) => invoke<Source>("get_source", { id }),
  createSource: (source: NewSource) =>
    invoke<Source>("create_source", { source }),
  editSource: (id: string, source: NewSource) =>
    invoke<Source>("edit_source", { id, source }),
  deleteSource: (id: string) => invoke<void>("delete_source", { id }),

  presets: () => invoke<Preset[]>("presets"),
  checkPattern: (pattern: string) =>
    invoke<PatternInfo>("check_pattern", { pattern }),
  testFileName: (pattern: string, fileName: string) =>
    invoke<FileNameTest>("test_file_name", { pattern, fileName }),
  previewSource: (path: string, pattern: string, limit = 200) =>
    invoke<Preview>("preview_source", { path, pattern, limit }),

  rescan: () => invoke<LibraryStatus>("rescan"),
  libraryStatus: () => invoke<LibraryStatus>("library_status"),
  listClasses: () => invoke<ClassSummary[]>("list_classes"),
  getClass: (number: number, syllabus?: Syllabus) =>
    invoke<ClassDetail | null>("get_class", {
      number,
      syllabus: syllabus ?? null,
    }),
  getSubject: (cls: number, slug: string) =>
    invoke<SubjectDetail | null>("get_subject", { class: cls, slug }),
  getLesson: (id: string) => invoke<LessonContext | null>("get_lesson", { id }),
  listTeachers: () => invoke<Teacher[]>("list_teachers"),
  search: (query: string, limit = 100) =>
    invoke<SearchResults>("search", { query, limit }),

  recordProgress: (lessonId: string, update: ProgressUpdate) =>
    invoke<LessonProgress>("record_progress", { lessonId, update }),
  completeLesson: (lessonId: string, update: ProgressUpdate) =>
    invoke<LessonProgress>("complete_lesson", { lessonId, update }),
  progressMap: () => invoke<Record<string, LessonProgress>>("progress_map"),
  continueWatching: (limit = 8) =>
    invoke<LessonProgress[]>("continue_watching", { limit }),
  clearProgress: (lessonId: string) =>
    invoke<void>("clear_progress", { lessonId }),
};
