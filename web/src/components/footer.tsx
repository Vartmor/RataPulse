import { REPO_SLUG, REPO_URL, TAGLINE } from "@/lib/site";
import { GitHubIcon, Logo } from "./icons";

const LINKS = [
  { href: REPO_URL, label: "Source" },
  { href: `${REPO_URL}/blob/main/PLAN.md`, label: "Roadmap" },
  { href: `${REPO_URL}/issues`, label: "Issues" },
  { href: `${REPO_URL}/blob/main/LICENSE`, label: "MIT licence" },
];

export function Footer() {
  return (
    <footer className="border-t border-border bg-surface/30 px-5 py-12 sm:px-8">
      <div className="mx-auto flex max-w-6xl flex-col gap-8 sm:flex-row sm:items-center sm:justify-between">
        <div>
          <div className="flex items-center gap-2.5 text-[15px] font-semibold tracking-tight">
            <Logo className="h-6 w-6 text-accent" />
            RataPulse
          </div>
          <p className="mt-2 text-sm text-foreground-subtle">{TAGLINE}</p>
        </div>

        <nav aria-label="Footer">
          <ul className="flex flex-wrap gap-x-6 gap-y-2">
            {LINKS.map((l) => (
              <li key={l.label}>
                <a
                  href={l.href}
                  target="_blank"
                  rel="noreferrer"
                  className="text-sm text-foreground-muted transition-colors duration-200 hover:text-foreground"
                >
                  {l.label}
                </a>
              </li>
            ))}
          </ul>
        </nav>
      </div>

      <div className="mx-auto mt-10 flex max-w-6xl flex-col gap-3 border-t border-border pt-6 sm:flex-row sm:items-center sm:justify-between">
        <p className="text-xs text-foreground-subtle">
          MIT licensed. Built with Rust and Ratatui.
        </p>
        <a
          href={REPO_URL}
          target="_blank"
          rel="noreferrer"
          className="inline-flex items-center gap-2 font-mono text-xs text-foreground-subtle transition-colors duration-200 hover:text-foreground"
        >
          <GitHubIcon className="h-3.5 w-3.5" />
          {REPO_SLUG}
        </a>
      </div>
    </footer>
  );
}
