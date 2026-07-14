export const REPO_URL = "https://github.com/Vartmor/RataPulse";
export const REPO_SLUG = "Vartmor/RataPulse";

export const TAGLINE = "Your system's pulse, right in the terminal";

/**
 * Phase status mirrors README.md / PLAN.md. Keep them in sync — this is the one
 * place the site makes a claim about how finished RataPulse is.
 */
export type PhaseStatus = "done" | "next" | "planned";

export const PHASES: {
  n: number;
  title: string;
  scope: string;
  status: PhaseStatus;
}[] = [
  {
    n: 1,
    title: "TUI skeleton",
    scope:
      "Event loop, header, table and footer. Survives a resize down to 40 columns and restores the terminal on exit — including on panic.",
    status: "done",
  },
  {
    n: 2,
    title: "Process table",
    scope:
      "Read-only process list from /proc, sorting by any column, auto refresh every 750 ms. The cursor stays on its process while the list re-orders underneath it.",
    status: "done",
  },
  {
    n: 3,
    title: "Search & details",
    scope: "Fuzzy search, per-process detail popup, help screen, pause.",
    status: "next",
  },
  {
    n: 4,
    title: "Signals",
    scope: "SIGTERM and SIGKILL, each behind its own confirmation.",
    status: "planned",
  },
  {
    n: 5,
    title: "Tests & packaging",
    scope: "Snapshot tests for the UI, release binaries, crates.io.",
    status: "planned",
  },
];

export const KEYS: { key: string; action: string }[] = [
  { key: "↑ ↓ / j k", action: "Move selection" },
  { key: "/", action: "Search" },
  { key: "s", action: "Sort menu" },
  { key: "Enter", action: "Process details" },
  { key: "t", action: "Send SIGTERM (asks first)" },
  { key: "K", action: "Send SIGKILL (asks first, louder)" },
  { key: "Space", action: "Pause auto refresh" },
  { key: "?", action: "Help" },
  { key: "q / Ctrl-C", action: "Quit" },
];

export const FAQ: { q: string; a: string }[] = [
  {
    q: "Can I use RataPulse today?",
    a: "Not as a monitor yet. Phase 1 is done — the TUI starts, draws its layout, handles resize and restores your terminal cleanly on exit. But the process table is still wired to placeholder data: reading real /proc stats is Phase 2. If you install it now, you are looking at a shell, not a working htop replacement. Star the repo and you'll know when Phase 2 lands.",
  },
  {
    q: "How is this different from htop or btop?",
    a: "Mostly, it isn't trying to beat them on features — they win that fight. The goal is a monitor that is understandable on first launch: no config file, no mode toggles, no 40-key cheatsheet. Whether that's worth another process monitor is a fair question, and the honest answer is that it's partly an exercise in writing a careful Rust TUI.",
  },
  {
    q: "Why does a process monitor need a safety model?",
    a: "Because PIDs get recycled. Between two refreshes the kernel can hand PID 4212 to a completely unrelated process, so a monitor that remembers 'the row I selected was 4212' can kill the wrong thing. RataPulse identifies a process by (pid, start_time) and re-checks the target immediately before sending a signal. Signals only ever go to a positive PID, so a process group can never be hit by accident.",
  },
  {
    q: "Which platforms are supported?",
    a: "Linux only, for now. It reads /proc through the sysinfo crate. macOS and BSD are not ruled out, but they are not on the roadmap either — no point promising ports before the Linux version reads a single real process.",
  },
  {
    q: "Is it really free?",
    a: "Yes. MIT licensed, no paid tier, no telemetry, no account. It's a terminal tool.",
  },
];
