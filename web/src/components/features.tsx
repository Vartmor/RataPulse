"use client";

import { ShieldCheck, Keyboard, Gauge } from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { motion, useReducedMotion } from "framer-motion";
import { Reveal, RevealGroup, fadeUp } from "./motion";

const FEATURES: {
  icon: LucideIcon;
  title: string;
  body: string;
  detail: string;
}[] = [
  {
    icon: ShieldCheck,
    title: "It won't kill the wrong process",
    body: "PIDs get recycled. Between two refreshes the kernel can hand 4212 to something unrelated, and a monitor that only remembers the number kills a stranger.",
    detail: "Identified by (pid, start_time) — re-checked before every signal.",
  },
  {
    icon: Keyboard,
    title: "Understandable on first launch",
    body: "No config file, no modes to learn, no cheatsheet to keep open. The footer shows every key you need, and the ones that matter are the ones you already guessed.",
    detail: "Keyboard only. Mouse support is deliberately out of scope.",
  },
  {
    icon: Gauge,
    title: "Small, quiet, and fast",
    body: "Rust and Ratatui, refreshing only the fields actually on screen so it stays cheap to run. Release builds are LTO'd and stripped.",
    detail: "No daemon, no telemetry, no account, no network calls.",
  },
];

export function Features() {
  const reduced = useReducedMotion();

  return (
    <section id="features" className="scroll-mt-24 px-5 py-24 sm:px-8">
      <div className="mx-auto max-w-6xl">
        <Reveal className="mx-auto max-w-2xl text-center">
          <h2 className="text-3xl font-semibold tracking-tight sm:text-4xl">
            Three decisions worth defending
          </h2>
          <p className="mt-4 text-pretty leading-relaxed text-foreground-muted">
            RataPulse is not trying to out-feature htop. It&apos;s trying to be
            the monitor you can hand to someone who has never opened one.
          </p>
        </Reveal>

        <RevealGroup className="mt-14 grid gap-5 md:grid-cols-3">
          {FEATURES.map(({ icon: Icon, title, body, detail }) => (
            <motion.article
              key={title}
              variants={reduced ? undefined : fadeUp}
              whileHover={reduced ? undefined : { y: -4 }}
              transition={{ duration: 0.25, ease: [0.16, 1, 0.3, 1] }}
              className="group flex flex-col rounded-2xl border border-border bg-surface p-6 transition-colors duration-300 hover:border-accent/40"
            >
              <span className="inline-flex h-11 w-11 items-center justify-center rounded-xl border border-border bg-surface-raised text-accent transition-colors duration-300 group-hover:border-accent/40">
                <Icon className="h-5 w-5" strokeWidth={1.8} aria-hidden="true" />
              </span>

              <h3 className="mt-5 text-lg font-semibold tracking-tight">
                {title}
              </h3>
              <p className="mt-3 flex-1 text-sm leading-relaxed text-foreground-muted">
                {body}
              </p>
              <p className="mt-5 border-t border-border pt-4 font-mono text-xs leading-relaxed text-foreground-subtle">
                {detail}
              </p>
            </motion.article>
          ))}
        </RevealGroup>
      </div>
    </section>
  );
}
