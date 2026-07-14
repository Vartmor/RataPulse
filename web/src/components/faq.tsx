"use client";

import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import { Plus } from "lucide-react";
import { useState } from "react";
import { FAQ as ITEMS } from "@/lib/site";
import { Reveal, EASE } from "./motion";

function Item({ q, a }: { q: string; a: string }) {
  const [open, setOpen] = useState(false);
  const reduced = useReducedMotion();

  return (
    <div className="border-b border-border">
      <h3>
        <button
          type="button"
          onClick={() => setOpen((v) => !v)}
          aria-expanded={open}
          className="flex w-full items-center justify-between gap-4 py-5 text-left transition-colors duration-200 hover:text-accent"
        >
          <span className="text-base font-medium tracking-tight">{q}</span>
          <motion.span
            animate={{ rotate: open ? 45 : 0 }}
            transition={{ duration: 0.25, ease: EASE }}
            className="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-border text-foreground-muted"
          >
            <Plus className="h-4 w-4" aria-hidden="true" />
          </motion.span>
        </button>
      </h3>

      <AnimatePresence initial={false}>
        {open && (
          <motion.div
            initial={reduced ? false : { height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            exit={reduced ? undefined : { height: 0, opacity: 0 }}
            transition={{ duration: 0.3, ease: EASE }}
            className="overflow-hidden"
          >
            <p className="max-w-2xl pb-6 pr-12 text-sm leading-relaxed text-foreground-muted">
              {a}
            </p>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}

export function Faq() {
  return (
    <section
      id="faq"
      className="scroll-mt-24 border-t border-border px-5 py-24 sm:px-8"
    >
      <div className="mx-auto grid max-w-6xl gap-12 md:grid-cols-[1fr_1.4fr]">
        <Reveal>
          <h2 className="text-3xl font-semibold tracking-tight sm:text-4xl">
            Questions you should be asking
          </h2>
          <p className="mt-4 text-pretty leading-relaxed text-foreground-muted">
            Starting with the uncomfortable one.
          </p>
        </Reveal>

        <Reveal delay={0.08}>
          <div className="border-t border-border">
            {ITEMS.map((item) => (
              <Item key={item.q} {...item} />
            ))}
          </div>
        </Reveal>
      </div>
    </section>
  );
}
