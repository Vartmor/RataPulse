import path from "node:path";
import type { NextConfig } from "next";

/**
 * GitHub Pages serves this repo at /RataPulse, not at the domain root, so every
 * asset URL needs that prefix. `next dev` runs at the root, so only apply it to
 * real builds — otherwise local dev 404s on its own CSS.
 */
const basePath = process.env.NODE_ENV === "production" ? "/RataPulse" : "";

const nextConfig: NextConfig = {
  output: "export",
  basePath,
  // Pages has no image optimizer behind it.
  images: { unoptimized: true },
  // Serve /foo as /foo/index.html so Pages resolves it without a rewrite layer.
  trailingSlash: true,
  // A stray lockfile in $HOME makes Next infer the wrong workspace root.
  turbopack: { root: path.resolve(__dirname) },
};

export default nextConfig;
