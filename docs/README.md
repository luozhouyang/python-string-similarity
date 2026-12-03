# Documentation site

This directory is a [Nimbus](https://nimbus-docs.com) documentation site for
`strsimpy`. Nimbus is a Cloudflare docs framework built on Astro; the site is
fully static and deploys to GitHub Pages at:

**https://luozhouyang.github.io/python-string-similarity/**

## Requirements

- Node.js 22.23.4 or newer (CI uses 24)
- pnpm 12.25.1 (the version recorded in `package.json`)

## Local development

```bash
cd docs
pnpm install
pnpm run dev
```

The dev server serves the site under the configured base path:
`http://localhost:4321/python-string-similarity/`.

Build and verify:

```bash
pnpm run check:docs
pnpm run build
pnpm run lint:docs
```

`pnpm run build` writes the static site to `docs/dist/`. To test the exact
GitHub Pages layout locally:

```bash
rm -rf /tmp/pages-root
mkdir -p /tmp/pages-root/python-string-similarity
cp -R dist/. /tmp/pages-root/python-string-similarity/
cd /tmp/pages-root
python3 -m http.server 8000
# open http://localhost:8000/python-string-similarity/
```

## Configuration

- `site: "https://luozhouyang.github.io"` and
  `base: "/python-string-similarity"` are set in `astro.config.ts`.
- Internal links in content are written **without** the base path, for example
  `/algorithms/alignment/`. Nimbus adds the base automatically.
- `agents.discovery: true` produces the agent discovery files. Nimbus warns
  that they are generated under the site base, which is expected for a project
  Pages site.

## Deployment

The workflow is `.github/workflows/docs.yml`. It runs on changes under
`docs/**`, on pull requests (build/lint only), and manually. Deployment uses
the GitHub Pages artifact flow.

One-time repository setup:

1. GitHub → **Settings → Pages → Build and deployment → Source: GitHub Actions**.
2. Push to `master` or run the `Docs` workflow manually.

The workflow uploads `docs/dist` as the Pages artifact. It also extracts
`docs/dist/.well-known` into a `nimbus-discovery` artifact and removes it from
the Pages artifact, because those files only have meaning at the domain root.

## Agent discovery files

Nimbus generates:

- `.well-known/ard.json`
- `.well-known/ai-catalog.json`

They reference the documentation under `/python-string-similarity/`, but agents
only read `/.well-known/` at the **origin root**
(`https://luozhouyang.github.io/`). GitHub Pages project sites cannot write to
the origin root, so the files must be published from the separate
`luozhouyang.github.io` repository.

After a build:

```bash
ROOT_PAGES_DIR=../luozhouyang.github.io pnpm run sync:discovery
# or: pnpm run sync:discovery -- ../luozhouyang.github.io
```

This copies the files to `<root>/public/.well-known/`. Commit and push that
repository; its own Pages workflow publishes them at
`https://luozhouyang.github.io/.well-known/`. The CI workflow also uploads a
`nimbus-discovery` artifact if you prefer to download the files manually.

If the root site stops owning discovery, set `agents: { discovery: false }` in
`astro.config.ts`.

## Static-hosting limitations

GitHub Pages serves static files only. As a result:

- On-request rendering and the remote MCP server are not available.
- Markdown content negotiation via request headers is not available; direct
  `.md`/`.mdx` URLs, `llms.txt` and `llms-full.txt` still work.
- `_headers` is ignored by GitHub Pages.
- `robots.txt` is served from the project path, not the origin root.
- Agent discovery files require the root-repository sync described above.

## Versioning and upgrades

Nimbus is pre-1.0. `@cloudflare/nimbus-docs` is pinned to an exact version in
`package.json`, `astro` is exact, and `pnpm-lock.yaml` is committed. Before
upgrading:

```bash
pnpm exec nimbus-docs outdated
pnpm exec nimbus-docs migrate
pnpm run check:docs
pnpm run build
```

Read the `@cloudflare/nimbus-docs` changelog for breaking changes. Keep the
`nimbus.json` file committed; it records the project baseline for upgrades.

## Writing content

- Pages live in `src/content/docs/` as `.mdx`; every page needs a `title` in
  frontmatter.
- The sidebar is grouped in `astro.config.ts` with `autogenerate.directory`.
  Use `sidebar.order` and `sidebar.group` in frontmatter to tune placement.
- Built-in MDX components include `<Aside>`, `<Steps>/<Step>`,
  `<Tabs>/<TabItem>`, `<CardGrid>/<Card>` and `<Render>`.
- Write internal links without the `/python-string-similarity` prefix.
- Verify Python examples against the installed library before publishing.
