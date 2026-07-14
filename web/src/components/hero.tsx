"use client";

import { motion, useReducedMotion } from "framer-motion";
import { ArrowRight } from "lucide-react";
import dynamic from "next/dynamic";
import { useEffect, useState } from "react";
import { REPO_URL, TAGLINE } from "@/lib/site";
import { GitHubIcon } from "./icons";
import { EASE } from "./motion";

// three.js is ~150kB gzipped and irrelevant to the LCP text. Keep it out of the
// initial bundle and off the server.
const PulseField = dynamic(() => import("./pulse-field"), { ssr: false });

/**
 * The 3D field is decoration, so it only earns its keep where it is both
 * visible and affordable: a real viewport, motion allowed, and after the page
 * has finished the work that matters. On a throttled phone it costs ~1s of
 * blocking time to render a strip most people never look at, so phones get the
 * gradient alone.
 */
function useAffordsThreeD() {
  const reduced = useReducedMotion();
  const [ok, setOk] = useState(false);

  useEffect(() => {
    if (reduced || !window.matchMedia("(min-width: 768px)").matches) return;

    const idle =
      window.requestIdleCallback ?? ((cb: () => void) => setTimeout(cb, 200));
    const handle = idle(() => setOk(true));

    return () => {
      const cancel = window.cancelIdleCallback ?? clearTimeout;
      cancel(handle as number);
    };
  }, [reduced]);

  return ok;
}

const rise = (delay: number) => ({
  initial: { opacity: 0, y: 20 },
  animate: { opacity: 1, y: 0 },
  transition: { duration: 0.6, ease: EASE, delay },
});

export function Hero() {
  const reduced = useReducedMotion();
  const showField = useAffordsThreeD();

  return (
    <section
      id="top"
      className="relative isolate overflow-hidden px-5 pb-36 pt-32 sm:px-8 sm:pb-48 sm:pt-40"
    >
      {/* The load field sits below the copy as a horizon, faded out at the top
          so it never competes with the headline for contrast. */}
      {showField && (
        <div className="pointer-events-none absolute inset-x-0 bottom-0 -z-10 h-[300px] opacity-35 [mask-image:linear-gradient(to_top,transparent,black_18%,black_45%,transparent)] sm:h-[380px]">
          <PulseField />
        </div>
      )}
      <div
        aria-hidden
        className="pointer-events-none absolute inset-x-0 bottom-0 -z-10 h-[380px] bg-[radial-gradient(60%_70%_at_50%_100%,rgba(34,197,94,0.10),transparent)]"
      />

      <div className="mx-auto max-w-3xl text-center">
        <motion.a
          {...rise(0)}
          href="#roadmap"
          className="inline-flex items-center gap-2 rounded-full border border-border bg-surface/70 px-3.5 py-1.5 text-xs font-medium text-foreground-muted backdrop-blur transition-colors duration-200 hover:border-border-strong hover:text-foreground"
        >
          <span className="relative flex h-2 w-2">
            {!reduced && (
              <span className="absolute inline-flex h-full w-full animate-ping rounded-full bg-warning opacity-70" />
            )}
            <span className="relative inline-flex h-2 w-2 rounded-full bg-warning" />
          </span>
          Phase 2 of 5 — in development
          <ArrowRight className="h-3.5 w-3.5" />
        </motion.a>

        <motion.h1
          {...rise(0.08)}
          className="mt-7 text-balance text-4xl font-semibold leading-[1.1] tracking-tight sm:text-6xl"
        >
          {TAGLINE}
        </motion.h1>

        <motion.p
          {...rise(0.16)}
          className="mx-auto mt-6 max-w-xl text-pretty text-base leading-relaxed text-foreground-muted sm:text-lg"
        >
          An htop-style Linux process monitor written in Rust with Ratatui. Built
          to be understandable on first launch, fast, and{" "}
          <span className="text-foreground">careful about what it kills</span>.
        </motion.p>

        <motion.div
          {...rise(0.24)}
          className="mt-9 flex flex-col items-center justify-center gap-3 sm:flex-row"
        >
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="inline-flex h-12 w-full items-center justify-center gap-2 rounded-xl bg-accent px-6 text-sm font-semibold text-on-accent transition-all duration-200 hover:bg-accent-hover active:scale-[0.97] sm:w-auto"
          >
            <GitHubIcon className="h-4 w-4" />
            Star on GitHub
          </a>
          <a
            href="#roadmap"
            className="inline-flex h-12 w-full items-center justify-center gap-2 rounded-xl border border-border bg-surface/60 px-6 text-sm font-semibold text-foreground backdrop-blur transition-all duration-200 hover:border-border-strong hover:bg-surface active:scale-[0.97] sm:w-auto"
          >
            See what works today
          </a>
        </motion.div>

        <motion.p
          {...rise(0.3)}
          className="mt-5 text-xs text-foreground-subtle"
        >
          MIT licensed · Linux · no telemetry, no account
        </motion.p>
      </div>
    </section>
  );
}
