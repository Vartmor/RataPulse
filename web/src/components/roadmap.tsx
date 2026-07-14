"use client";

import { Check, Circle, Loader } from "lucide-react";
import { motion, useReducedMotion } from "framer-motion";
import { PHASES, REPO_URL, type PhaseStatus } from "@/lib/site";
import { Reveal, RevealGroup, fadeUp } from "./motion";
import { GitHubIcon } from "./icons";

const STATUS: Record<
  PhaseStatus,
  { label: string; icon: typeof Check; className: string; dot: string }
> = {
  done: {
    label: "Done",
    icon: Check,
    className: "border-accent/40 bg-accent/10 text-accent",
    dot: "bg-accent",
  },
  next: {
    label: "In progress",
    icon: Loader,
    className: "border-warning/40 bg-warning/10 text-warning",
    dot: "bg-warning",
  },
  planned: {
    label: "Planned",
    icon: Circle,
    className: "border-border bg-surface-raised text-foreground-subtle",
    dot: "bg-border-strong",
  },
};

export function Roadmap() {
  const reduced = useReducedMotion();

  return (
    <section
      id="roadmap"
      className="scroll-mt-24 border-y border-border bg-surface/30 px-5 py-24 sm:px-8"
    >
      <div className="mx-auto max-w-4xl">
        <Reveal className="max-w-2xl">
          <p className="font-mono text-xs uppercase tracking-widest text-accent">
            Built in the open
          </p>
          <h2 className="mt-4 text-3xl font-semibold tracking-tight sm:text-4xl">
            Exactly how far along this is
          </h2>
          <p className="mt-4 text-pretty leading-relaxed text-foreground-muted">
            Two phases of five are finished, so RataPulse now shows you your
            processes but cannot touch them. Here is the whole thing, including
            the parts that don&apos;t exist — you can check every claim against
            the commit log.
          </p>
        </Reveal>

        <RevealGroup as="div" className="mt-12">
          <ol className="relative space-y-3 border-l border-border pl-6 sm:pl-8">
            {PHASES.map((p) => {
              const s = STATUS[p.status];
              const Icon = s.icon;
              return (
                <motion.li
                  key={p.n}
                  variants={reduced ? undefined : fadeUp}
                  className="relative"
                >
                  <span
                    className={`absolute -left-[1.7rem] top-5 h-2.5 w-2.5 rounded-full ring-4 ring-background sm:-left-[2.2rem] ${s.dot}`}
                    aria-hidden="true"
                  />
                  <div className="rounded-xl border border-border bg-surface p-5 transition-colors duration-300 hover:border-border-strong">
                    <div className="flex flex-wrap items-center gap-3">
                      <span className="font-mono text-xs text-foreground-subtle">
                        Phase {p.n}
                      </span>
                      <h3 className="text-base font-semibold tracking-tight">
                        {p.title}
                      </h3>
                      <span
                        className={`ml-auto inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-xs font-medium ${s.className}`}
                      >
                        <Icon className="h-3 w-3" strokeWidth={2.5} aria-hidden="true" />
                        {s.label}
                      </span>
                    </div>
                    <p className="mt-2.5 text-sm leading-relaxed text-foreground-muted">
                      {p.scope}
                    </p>
                  </div>
                </motion.li>
              );
            })}
          </ol>
        </RevealGroup>

        <Reveal className="mt-10">
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="inline-flex h-11 items-center gap-2 rounded-xl border border-border bg-surface px-5 text-sm font-semibold transition-all duration-200 hover:border-border-strong active:scale-[0.97]"
          >
            <GitHubIcon className="h-4 w-4" />
            Follow the build on GitHub
          </a>
        </Reveal>
      </div>
    </section>
  );
}
