"use client";

import { motion, useReducedMotion } from "framer-motion";
import { Reveal, EASE } from "./motion";

type Row = {
  pid: string;
  user: string;
  cpu: string;
  mem: string;
  status: string;
  cmd: string;
};

const ROWS: Row[] = [
  { pid: "4212", user: "muhammed", cpu: "18.4", mem: "3.1", status: "Running", cmd: "firefox" },
  { pid: "1934", user: "muhammed", cpu: "7.2", mem: "1.4", status: "Sleeping", cmd: "code" },
  { pid: "2871", user: "muhammed", cpu: "3.6", mem: "0.9", status: "Running", cmd: "cargo build" },
  { pid: "892", user: "root", cpu: "1.0", mem: "0.3", status: "Sleeping", cmd: "NetworkManager" },
  { pid: "1201", user: "root", cpu: "0.4", mem: "0.2", status: "Sleeping", cmd: "systemd-journald" },
];

function StatusCell({ status }: { status: string }) {
  const running = status === "Running";
  return (
    <span className={running ? "text-accent" : "text-foreground-subtle"}>
      {status}
    </span>
  );
}

export function TerminalPreview() {
  const reduced = useReducedMotion();

  return (
    <section className="px-5 pb-24 sm:px-8">
      <Reveal className="mx-auto max-w-5xl">
        <div className="overflow-hidden rounded-2xl border border-border bg-surface shadow-2xl shadow-black/40">
          {/* Window chrome */}
          <div className="flex items-center gap-2 border-b border-border bg-surface-raised/60 px-4 py-3">
            <span className="h-3 w-3 rounded-full bg-destructive/70" />
            <span className="h-3 w-3 rounded-full bg-warning/70" />
            <span className="h-3 w-3 rounded-full bg-accent/70" />
            <span className="ml-2 font-mono text-xs text-foreground-subtle">
              ratapulse
            </span>
          </div>

          {/* The table is wide by nature; let it scroll inside its own box
              rather than pushing the page sideways on a phone. */}
          <div className="overflow-x-auto">
            <div className="min-w-[36rem] p-4 font-mono text-[13px] leading-relaxed sm:p-6 sm:text-sm">
              <div className="flex flex-wrap gap-x-6 gap-y-1 border-b border-border pb-3 text-foreground-muted">
                <span>
                  CPU <span className="tabular text-foreground">21.0%</span>
                </span>
                <span>
                  RAM <span className="tabular text-foreground">4.2 / 16.0 GB</span>
                </span>
                <span>
                  SWAP <span className="text-foreground">off</span>
                </span>
                <span>
                  LOAD <span className="tabular text-foreground">0.82</span>
                </span>
                <span>
                  UP <span className="tabular text-foreground">3h 12m</span>
                </span>
              </div>

              <div className="mt-3 grid grid-cols-[4rem_6rem_4.5rem_4.5rem_5.5rem_1fr] gap-x-3 border-b border-border pb-2 text-xs uppercase tracking-wide text-foreground-subtle">
                <span>PID</span>
                <span>User</span>
                <span className="text-right">CPU %</span>
                <span className="text-right">Mem %</span>
                <span>Status</span>
                <span>Command</span>
              </div>

              <ul className="mt-1">
                {ROWS.map((r, i) => (
                  <motion.li
                    key={r.pid}
                    initial={reduced ? false : { opacity: 0, x: -8 }}
                    whileInView={reduced ? undefined : { opacity: 1, x: 0 }}
                    viewport={{ once: true }}
                    transition={{
                      duration: 0.35,
                      ease: EASE,
                      delay: 0.15 + i * 0.07,
                    }}
                    className={`grid grid-cols-[4rem_6rem_4.5rem_4.5rem_5.5rem_1fr] gap-x-3 rounded px-1 py-1 ${
                      i === 0
                        ? "bg-accent/10 text-foreground ring-1 ring-inset ring-accent/30"
                        : "text-foreground-muted"
                    }`}
                  >
                    <span className="tabular">{r.pid}</span>
                    <span className="truncate">{r.user}</span>
                    <span className="tabular text-right">{r.cpu}</span>
                    <span className="tabular text-right">{r.mem}</span>
                    <StatusCell status={r.status} />
                    <span className="truncate">{r.cmd}</span>
                  </motion.li>
                ))}
              </ul>

              <div className="mt-3 flex flex-wrap gap-x-4 gap-y-1 border-t border-border pt-3 text-xs text-foreground-subtle">
                {[
                  ["↑↓", "Move"],
                  ["/", "Search"],
                  ["s", "Sort"],
                  ["Enter", "Details"],
                  ["t", "Term"],
                  ["?", "Help"],
                  ["q", "Quit"],
                ].map(([k, label]) => (
                  <span key={k}>
                    <span className="text-accent">{k}</span> {label}
                  </span>
                ))}
              </div>
            </div>
          </div>
        </div>

        <p className="mx-auto mt-4 max-w-2xl text-center text-xs leading-relaxed text-foreground-subtle">
          A mockup, not a screenshot — the rows above are made up. RataPulse now
          reads the real ones from{" "}
          <code className="font-mono text-foreground-muted">/proc</code>; what it
          still cannot do is signal them.
        </p>
      </Reveal>
    </section>
  );
}
