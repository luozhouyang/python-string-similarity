// Copies the origin-root agent discovery files produced by `pnpm run build`
// into a checkout of the `luozhouyang.github.io` repository.
//
// Usage:
//   ROOT_PAGES_DIR=../luozhouyang.github.io pnpm run sync:discovery
//   # or: pnpm run sync:discovery -- ../luozhouyang.github.io
//
// The root site deploys from its own repository; this script only stages the
// files in <root>/public/.well-known/. Commit and push that repository to
// publish them at https://luozhouyang.github.io/.well-known/.

import { access, cp, mkdir } from "node:fs/promises";
import path from "node:path";

const rootPagesDir = process.env.ROOT_PAGES_DIR ?? process.argv[2];
if (!rootPagesDir) {
  console.error(
    "Usage: ROOT_PAGES_DIR=../luozhouyang.github.io pnpm run sync:discovery",
  );
  process.exit(1);
}

const source = path.resolve("dist/.well-known");
const target = path.resolve(rootPagesDir, "public/.well-known");

try {
  await access(source);
} catch {
  console.error(`Missing ${source}. Run \`pnpm run build\` first.`);
  process.exit(1);
}

await mkdir(target, { recursive: true });
await cp(source, target, { recursive: true });
console.log(`Copied ${source} -> ${target}`);
console.log(
  "Next: commit and push the root pages repository so the files are served at /.well-known/.",
);
