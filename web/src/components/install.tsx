"use client";

import { AnimatePresence, motion } from "framer-motion";
import { Check, Copy } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { KEYS, REPO_URL } from "@/lib/site";
import { Reveal } from "./motion";

const COMMAND = "cargo install --git https://github.com/Vartmor/RataPulse";

function CopyButton() {
  const [copied, setCopied] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => () => void (timer.current && clearTimeout(timer.current)), []);

  const copy = useCallback(async () => {
    try {
      await navigator.clipboard.writeText(COMMAND);
      setCopied(true);
      timer.current = setTimeout(() => setCopied(false), 2000);
    } catch {
      // Clipboard blocked (insecure context, denied permission) — the command
      // is selectable text right next to this button, so say nothing.
    }
  }, []);

  return (
    <button
      type="button"
      onClick={copy}
      aria-label={copied ? "Command copied" : "Copy install command"}
      className="inline-flex h-11 w-11 shrink-0 items-center justify-center rounded-lg border border-border bg-surface-raised text-foreground-muted transition-all duration-200 hover:border-border-strong hover:text-foreground active:scale-95"
    >
      <AnimatePresence mode="wait" initial={false}>
        <motion.span
          key={copied ? "done" : "idle"}
          initial={{ opacity: 0, scale: 0.7 }}
          animate={{ opacity: 1, scale: 1 }}
          exit={{ opacity: 0, scale: 0.7 }}
          transition={{ duration: 0.15 }}
        >
          {copied ? (
            <Check className="h-4 w-4 text-accent" aria-hidden="true" />
          ) : (
            <Copy className="h-4 w-4" aria-hidden="true" />
          )}
        </motion.span>
      </AnimatePresence>
      <span aria-live="polite" className="sr-only">
        {copied ? "Copied to clipboard" : ""}
      </span>
    </button>
  );
}

export function Install() {
  return (
    <section id="install" className="scroll-mt-24 px-5 py-24 sm:px-8">
      <div className="mx-auto max-w-4xl">
        <Reveal className="mx-auto max-w-2xl text-center">
          <h2 className="text-3xl font-semibold tracking-tight sm:text-4xl">
            Free forever
          </h2>
          <p className="mt-4 text-pretty leading-relaxed text-foreground-muted">
            There is no paid tier and there is no plan for one. MIT licensed, so
            fork it, ship it, sell it — just keep the notice.
          </p>
        </Reveal>

        <Reveal delay={0.08} className="mt-12">
          <div className="relative overflow-hidden rounded-2xl border border-accent/30 bg-surface p-6 sm:p-10">
            <div
              aria-hidden
              className="pointer-events-none absolute inset-0 bg-[radial-gradient(70%_60%_at_50%_0%,rgba(34,197,94,0.08),transparent)]"
            />

            <div className="relative">
              <div className="flex flex-wrap items-baseline justify-center gap-x-3 gap-y-1">
                <span className="text-5xl font-semibold tracking-tight sm:text-6xl">
                  $0
                </span>
                <span className="text-foreground-muted">forever, for everything</span>
              </div>

              <ul className="mx-auto mt-8 grid max-w-md gap-2.5 text-sm">
                {[
                  "Every feature, every phase, no tiers",
                  "MIT licence — commercial use is fine",
                  "No account, no telemetry, no network calls",
                  "Single stripped binary, no daemon",
                ].map((item) => (
                  <li key={item} className="flex items-start gap-2.5">
                    <Check
                      className="mt-0.5 h-4 w-4 shrink-0 text-accent"
                      strokeWidth={2.5}
                      aria-hidden="true"
                    />
                    <span className="text-foreground-muted">{item}</span>
                  </li>
                ))}
              </ul>

              <div className="mt-9">
                <div className="flex items-center gap-2 rounded-xl border border-border bg-background p-2 pl-4">
                  <code className="flex-1 overflow-x-auto whitespace-nowrap font-mono text-xs text-foreground-muted sm:text-sm">
                    <span className="select-none text-accent">$ </span>
                    {COMMAND}
                  </code>
                  <CopyButton />
                </div>
                <p className="mt-3 text-center text-xs leading-relaxed text-foreground-subtle">
                  Requires a recent Rust toolchain and Linux. It builds, runs and
                  lists your real processes — it just can&apos;t signal them yet.
                </p>
              </div>

              <div className="mt-10 border-t border-border pt-8">
                <h3 className="text-center font-mono text-xs uppercase tracking-widest text-foreground-subtle">
                  Every key, once you&apos;re in
                </h3>
                <dl className="mt-5 grid gap-x-8 gap-y-2 sm:grid-cols-2">
                  {KEYS.map(({ key, action }) => (
                    <div
                      key={key}
                      className="flex items-baseline justify-between gap-4 border-b border-border/60 py-1.5"
                    >
                      <dt className="font-mono text-xs text-accent">{key}</dt>
                      <dd className="text-right text-sm text-foreground-muted">
                        {action}
                      </dd>
                    </div>
                  ))}
                </dl>
              </div>
            </div>
          </div>
        </Reveal>

        <Reveal delay={0.12} className="mt-8 text-center">
          <a
            href={`${REPO_URL}/blob/main/PLAN.md`}
            target="_blank"
            rel="noreferrer"
            className="text-sm text-foreground-muted underline decoration-border underline-offset-4 transition-colors duration-200 hover:text-foreground hover:decoration-accent"
          >
            Read the full development plan
          </a>
        </Reveal>
      </div>
    </section>
  );
}
