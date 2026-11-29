<script lang="ts">
  import { page } from "$app/state";
  import Icon, { type IconName } from "./Icon.svelte";

  const tabs: { href: string; label: string; icon: IconName }[] = [
    { href: "/teacher", label: "Overview", icon: "gear" },
    { href: "/library", label: "Library", icon: "library" },
    { href: "/sources", label: "Video folders", icon: "folder" },
  ];

  const active = (href: string) =>
    href === "/teacher"
      ? page.url.pathname === href
      : page.url.pathname.startsWith(href);
</script>

<div class="mb-6 flex flex-wrap items-center gap-2 border-b border-line pb-3">
  <a href="/" class="back mr-4"><Icon name="back" /> Back to lessons</a>
  {#each tabs as t (t.href)}
    <a
      href={t.href}
      class="btn-small {active(t.href)
        ? 'border-ink bg-ink text-paper hover:border-ink'
        : ''}"
      aria-current={active(t.href) ? "page" : undefined}
    >
      <Icon name={t.icon} size={16} />
      {t.label}
    </a>
  {/each}
</div>
