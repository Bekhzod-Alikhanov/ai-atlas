# How to publish

An ordinary push to GitHub publishes nothing. It only checks and builds the site. Publishing is started by a separate button.

## Once

**Two secrets in GitHub**: Settings → Secrets and variables → Actions → New repository secret.

| Name | Where to get it |
|---|---|
| `VERCEL_TOKEN` | Vercel → Account Settings → Tokens |
| `VERCEL_ORG_ID` | Vercel → Settings of the team → Team ID |

Never send the values in a chat or write them into files. The first release creates the project `ai-atlas` on Vercel; it does not have to be connected to GitHub.

## Every release

GitHub → Actions → Site → Run workflow, then choose:

- `nowhere`: only check and build;
- `preview`: a temporary address for a look;
- `production`: the main address, only from the branch `main`.

**Vercel always makes the very first release of a new project the main one**, even if `preview` is chosen. The main address is open to everyone who has the link. Who can see `preview` addresses is set in the project under Settings → Deployment Protection.

The site is closed to search engines for now: the page carries `noindex`. To open it, remove one line in `src/app.rs`.

## What protects against accidents

- `vercel.json` forbids Vercel to publish on every push, even if someone connects the project to GitHub.
- `tools/package.mjs` stops the build if an extra file, such as a PDF, got into the package. Only one table is allowed, `ai-readiness-2026.csv`. It also counts the pages: 196 countries and 9 regions.
- The same script puts fonts and program files into folders that carry a fingerprint of their contents, for example `pkg-66f5555cf6ec5626`. The browser keeps them for a year without asking again. New contents get a new name, so old files never show up. The pages themselves are checked every time.
- `tools/smoke.mjs` opens the package in Chrome with the same security headers. If a rank, a score or the dossier is wrong, nothing is published.
- The versions of Rust, cargo-leptos, the Vercel CLI and all GitHub steps are pinned.

## How to release a new version

The redesign was released this way. Every step needs the owner's consent.

1. Commit to a branch and push it to GitHub. Then Actions → Site → Run workflow, choose this branch and `nowhere`: a check only.
2. When the check is green, merge the branch into `main`.
3. Actions → Site → Run workflow → `production`.
4. Check the live address: `node tools/smoke.mjs --3d --url=https://ai-atlas-one-silk.vercel.app`.

**If something is wrong:** in Vercel open the project → Deployments → the previous release → Promote to Production. The previous version is back within a minute, the code does not have to be touched.

An unknown address gets the page `404.html` with the code 404. Files are kept for a year, pages are not. Both were confirmed on the live site on 27 December 2026; `tools/smoke.mjs --url=…` checks them after every release.

## Speed

Measured on 27 December 2026: Chrome, processor slowed down four times, network 1.6 Mbit/s with a delay of 150 ms, our own server with compression as on Vercel.

| What | Before | After |
|---|---|---|
| Page of weights, coming from the home page: last part loaded | 2.2 s | 0.6 s |
| The same: text appears | 0.87 s | 0.25 s |
| Page of weights, opened first: the sliders work | 2.4 s | 2.3 s |
| Country page, opened first: last part loaded | 2.6 s | 2.0 s |

On the live site the way from the home page to the weights took 0.56–0.81 s to the first text and 0.95–1.19 s to the last part.

Three reasons: files stay in the browser, a page names the parts of the program it needs at once, and Chrome and Edge fetch the next page while the mouse rests on its link (the rule `AHEAD` in `src/app.rs`).

## The first build

On 26 December 2026 the code went to the private repository. The build on Linux passed at the first attempt: 85 tests, a package of 1,168 KB, a check in Chrome. It took 11 minutes without a cache. 3D is not checked on GitHub, there is no graphics card; the relief is checked on a computer.

## The first release

26 December 2026: https://ai-atlas-one-silk.vercel.app, the release itself created the project `ai-atlas` on Vercel. With the cache, checking, building and sending took 3.5 minutes.

The live site was checked in Chrome: the relief, links, story, dossier and Web Worker worked, the security headers were in place, the numbers of all modes matched the separate calculation. To repeat it:

```bash
node tools/smoke.mjs --3d --url=https://ai-atlas-one-silk.vercel.app
```
