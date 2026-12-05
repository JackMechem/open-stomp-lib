import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, watch, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig, type DefaultTheme } from "vitepress";

// The Open Stomp Manager pages live in that repository's docs/ and are copied into manager/ here (git-ignored).
// Locally the manager is a sibling checkout; CI sets OPEN_STOMP_MANAGER to where it checked it out.
const DOCS = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const LIB = resolve(DOCS, "..");
const MANAGER = resolve(process.env.OPEN_STOMP_MANAGER ?? join(LIB, "..", "open-stomp-manager"));
const GH = "https://github.com/JackMechem";

// A changelog as a site page: its links are relative to the repository root, so point them at GitHub.
function changelog(repoDir: string, repo: string, out: string) {
  const md = readFileSync(join(repoDir, "CHANGELOG.md"), "utf8").replace(
    /\]\((?!https?:|#|mailto:)([^)\s]+)\)/g,
    (_, path: string) => `](${GH}/${repo}/blob/main/${path.replace(/^\.\//, "")})`,
  );
  writeFileSync(out, md);
}

function syncManager() {
  const out = join(DOCS, "manager");
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  if (!existsSync(join(MANAGER, "docs"))) {
    console.warn(`open-stomp-manager not found at ${MANAGER}: the Manager section will be empty`);
    return;
  }
  cpSync(join(MANAGER, "docs"), out, { recursive: true });
  changelog(MANAGER, "open-stomp-manager", join(out, "changelog.md"));
}

syncManager();
changelog(LIB, "open-stomp-lib", join(DOCS, "library", "changelog.md"));
// `vitepress dev`: copy manager pages again when they change, so the preview stays live
if (process.argv.includes("dev") && existsSync(join(MANAGER, "docs"))) {
  let timer: NodeJS.Timeout | undefined;
  watch(join(MANAGER, "docs"), { recursive: true }, () => {
    clearTimeout(timer);
    timer = setTimeout(syncManager, 150);
  });
}

function version(cargoToml: string) {
  try {
    return readFileSync(cargoToml, "utf8").match(/^version = "([^"]+)"/m)?.[1] ?? "?";
  } catch {
    return "?";
  }
}
const libVersion = version(join(LIB, "Cargo.toml"));
const appVersion = version(join(MANAGER, "Cargo.toml"));

const manager: DefaultTheme.SidebarItem[] = [
  {
    text: "Get started",
    items: [
      { text: "Overview", link: "/manager/" },
      { text: "Install", link: "/manager/install" },
      { text: "Connect your pedal", link: "/manager/connect" },
    ],
  },
  {
    text: "Using the app",
    items: [
      { text: "Presets", link: "/manager/presets" },
      { text: "Signal chain and effects", link: "/manager/signal-chain" },
      { text: "NAM models and IRs", link: "/manager/nam-and-irs" },
      { text: "Tuner, looper and drums", link: "/manager/tuner-looper-drums" },
      { text: "Backup and restore", link: "/manager/backup" },
      { text: "Pedal settings", link: "/manager/settings" },
      { text: "Activity log", link: "/manager/activity-log" },
      { text: "Updates", link: "/manager/updates" },
      { text: "Themes", link: "/manager/themes" },
    ],
  },
  {
    text: "Help",
    items: [{ text: "Troubleshooting", link: "/manager/troubleshooting" }],
  },
  {
    text: "Develop the app",
    collapsed: true,
    items: [
      { text: "Building", link: "/manager/building" },
      { text: "Releasing", link: "/manager/releasing" },
      { text: "Architecture", link: "/manager/architecture" },
    ],
  },
  { text: "Changelog", link: "/manager/changelog" },
];

const library: DefaultTheme.SidebarItem[] = [
  {
    text: "Get started",
    items: [
      { text: "Overview", link: "/library/" },
      { text: "Rust quick start", link: "/library/rust" },
      { text: "Python quick start", link: "/library/python" },
    ],
  },
  {
    text: "Guides",
    items: [
      { text: "Connecting to the pedal", link: "/library/connecting" },
      { text: "Reading pedal state", link: "/library/state" },
      { text: "Live edits", link: "/library/live-edits" },
      { text: "Presets and settings", link: "/library/presets" },
      { text: "User AMP and IR slots", link: "/library/uploads" },
      { text: "Converting NAM models and IRs", link: "/library/nam" },
      { text: "Your own MIDI transport", link: "/library/transport" },
      { text: "Replaying captures", link: "/library/replay" },
    ],
  },
  {
    text: "Reference",
    items: [
      { text: "Feature flags", link: "/library/features" },
      { text: "Rust API (rustdoc)", link: "https://open-stomp.dev/api/open_stomp/", target: "_blank" },
      { text: "Python API", link: "/library/python-api" },
      { text: "Changelog", link: "/library/changelog" },
    ],
  },
];

const protocol: DefaultTheme.SidebarItem[] = [
  {
    text: "Basics",
    items: [
      { text: "Overview", link: "/protocol/" },
      { text: "MIDI CC reference", link: "/protocol/midi-cc" },
      { text: "SysEx framing", link: "/protocol/sysex" },
      { text: "Commands", link: "/protocol/commands" },
    ],
  },
  {
    text: "Data",
    items: [
      { text: "Preset record", link: "/protocol/preset" },
      { text: "Other records", link: "/protocol/records" },
      { text: "NAM and IR uploads", link: "/protocol/uploads" },
    ],
  },
  {
    text: "Reverse engineering",
    items: [
      { text: "Capturing traffic", link: "/protocol/capturing" },
      { text: "Static analysis", link: "/protocol/static-analysis" },
      { text: "Open questions", link: "/protocol/open-questions" },
    ],
  },
];

export default defineConfig<DefaultTheme.Config & { appVersion: string }>({
  title: "Open Stomp",
  description: "Open tools for the SORAN Dual Stomp Lite: Open Stomp Manager, the open-stomp library and the pedal's protocol.",
  // served at the root of the custom domain set in the repository's Pages settings
  base: "/",
  cleanUrls: true,
  lastUpdated: true,
  // the re-amp comparison's data is read from tools/pedalsim/reamp_compare
  vite: { server: { fs: { allow: [LIB] } } },
  head: [["link", { rel: "icon", href: "/logo.png" }]],
  themeConfig: {
    // the landing page's download links follow the app's version
    appVersion,
    logo: "/logo.png",
    nav: [
      { text: "Manager", link: "/manager/", activeMatch: "^/manager/" },
      { text: "Library", link: "/library/", activeMatch: "^/library/" },
      { text: "Protocol", link: "/protocol/", activeMatch: "^/protocol/" },
      { text: "NAM & IR", link: "/nam/", activeMatch: "^/nam/" },
      { text: "Compatibility", link: "/compatibility" },
      {
        text: "Versions",
        items: [
          { text: `Open Stomp Manager ${appVersion}`, link: "/manager/changelog" },
          { text: `open-stomp library ${libVersion}`, link: "/library/changelog" },
        ],
      },
    ],
    sidebar: { "/manager/": manager, "/library/": library, "/protocol/": protocol },
    socialLinks: [{ icon: "github", link: `${GH}/open-stomp-lib` }],
    search: { provider: "local" },
    outline: { level: [2, 3] },
    editLink: {
      // runs in the browser too, so no outside variables
      pattern: ({ filePath }) => {
        const gh = "https://github.com/JackMechem";
        if (filePath === "manager/changelog.md") return `${gh}/open-stomp-manager/edit/main/CHANGELOG.md`;
        if (filePath === "library/changelog.md") return `${gh}/open-stomp-lib/edit/main/CHANGELOG.md`;
        if (filePath.startsWith("manager/")) return `${gh}/open-stomp-manager/edit/main/docs/${filePath.slice(8)}`;
        return `${gh}/open-stomp-lib/edit/main/docs/${filePath}`;
      },
      text: "Edit this page on GitHub",
    },
    footer: { message: "MIT or Apache-2.0. Not affiliated with SORAN." },
  },
});
