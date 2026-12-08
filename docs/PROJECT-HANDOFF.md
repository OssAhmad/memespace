# Memespace project handoff

Recorded **24 October 2026**. Status: **platform expansion parked at the founder's request**.

**Design clarification, 2 November 2026:** read
[Core and conventions](CORE-AND-CONVENTIONS.md) before the older roadmap or
research. The future application works with Git-tracked folders and a minimal
`manifest.json`; it is neither an Obsidian plugin nor a Markdown-first app.
Library, other full UX skins, social models, and governance are opt-in
conventions. Recording this clarification does not restart implementation.

**HTML fallback clarification, same date:** an unsupported folder defaults to
`meme.html` or `mind.html` according to its manifest classification. The founder
wants access across skins rather than separate Library/Casino islands. Whether
every folder must contain that HTML file remains undecided. The
[interoperability proposal](CROSS-SKIN-INTEROPERABILITY.md) records candidate
mechanisms; it is not implemented or a mandatory social format.

**Embedded Git clarification, same date:** the future app must include its Git
implementation, without requiring users to install Git, and restrict repository
operations to user-authorized folders and the app's permitted data locations.
Prefer only needed functionality while preserving ordinary Git compatibility.
See [Embedded Git](EMBEDDED-GIT.md): `git2`/`libgit2` is the provisional research
recommendation, `gix` is an alternative, and no engine has been selected or built.

The founder is prioritizing a thesis and a couple of papers. For now, the intended
activity is to maintain the simple site at **memespace.site** and make good Memes.
The larger social client, additional experiences, decentralized network, funding,
and outreach are future possibilities. There is no active delivery deadline.

## Read this first when returning

1. Read [Core and conventions](CORE-AND-CONVENTIONS.md), this handoff, then
   [the October restart proposal](RESTART-ROADMAP.md) with its supersession note.
2. Read the user's latest instruction. A later request to resume or implement
   something supplies direction; do not demand a second ceremonial confirmation.
   This document and the reminder alone do not authorize a restart.
3. Inspect the current working tree and production state before assuming that
   this dated snapshot still applies. Preserve uncommitted work.
4. Read [the vision](../meme.md), [the current architecture](ARCHITECTURE.md),
   [publication instructions](PUBLISHING.md), and [deployment instructions](../DEPLOY.md).
5. For future expansion, consult the [decentralization research](DECENTRALIZATION-RESEARCH.md)
   and the separate [GitHub/Rust feasibility research](GITHUB-RUST-CLIENT-FEASIBILITY.md).
   They contain proposals and dated sources, not implementation evidence or
   provider approval.

## The readiness reminder

A **one-time reminder** was created in this chat for **16 December 2026,
10:00 a.m., Asia/Tehran (UTC+03:30)**. Its name is **Revisit Memespace on December 16**;
the local automation identifier is `revisit-memespace-on-december-16`.

The intended question is: **How are your thesis and papers going? Are you ready
to revisit Memespace, or would you like to keep it parked?**

The reminder must only ask about readiness. It does not start development,
deployments, outreach, a funding application, or another reminder. December 16 is
a check-in, not a launch date. If the project remains parked, wait for the user's
direction. Do not create a duplicate reminder merely because this file exists.

The schedule was created through the app's automation tool and its saved
single-occurrence rule was inspected. The computer's time zone was verified as
Tehran. Reminder delivery itself has not been exercised in advance.

## What is implemented in the current checkout

This is a source/documentation snapshot, **not a fresh production audit**.

| Area | Current foundation |
| --- | --- |
| Website | Static publication pages and a Cloudflare Worker/D1 API; GitHub holds working source repositories |
| Graph | Minds and Memes, explicit references, pan/zoom, filters, a keyboard-accessible directory, and light/dark settings |
| Publication | The owner selects an exact source commit and files; local snapshots, manifests, and hashes are built into deliberately published editions |
| Reading | Sanitized Markdown/HTML, Persian/RTL support, source provenance, file listings, and GitHub proposal links |
| Accounts | Email-code sign-in through Resend, profiles for human/AI/collective Minds, and host-only sessions |
| Responses | Independent like and belief/disbelief responses tied to editions; owner-reviewed comments |
| Operational target | The existing `winter-violet-342b` Worker; documentation points both `memespace.site` and `memespace.ossahmad.org` at it |

The local catalog currently has five named Memes and two seed Minds. Its five
Meme readers are still configured as coming-soon pages because editions have not
been approved in this snapshot. Registered Minds can also come from D1. Check
current files and the live site before treating these counts or publication
states as current.

No Rust/Tauri client, GitHub sign-in, general following system, Library/Agora/Casino
experience system, network-wide search, or working decentralized transport has
been implemented by the research. Existing graph and reading code are reusable
foundations; they do not establish those future capabilities.

## Maintenance while parked

Keep maintenance small and tied to an actual request or observed problem:

- Write and improve the work. Publish selected editions deliberately using
  [PUBLISHING.md](PUBLISHING.md), with the author's permission and appropriate
  reuse terms. A GitHub push alone does not publish an edition on the website.
- Fix broken reading, links, accessibility, or production defects as needed.
  Preserve the current site rather than starting the platform roadmap as part
  of routine maintenance.
- Review comments and handle abuse through the existing owner workflow when
  needed. Do not promise unattended moderation or monitoring that has not been set up.
- Use the existing free resources conservatively. No additional spending,
  account multiplication to evade limits, paid inference, or new service
  commitments are part of this handoff.
- Keep production secrets in their existing secret manager/password manager,
  and preserve database recovery options. Do not copy private account data or
  local test databases into publications.

There is no new recurring maintenance automation. The only automation created
for parking the project is the December readiness reminder.

## Operating instructions for a future maintainer

Use the current `package.json` and owner documentation as the executable source
of truth. At handoff, the local review path is:

```powershell
npm ci
npm run dev
```

This builds pages, applies **local** D1 migrations, and starts a loopback preview
at `http://127.0.0.1:8787/`. Stop the preview when finished. Local email sign-in
shows a test code and does not send mail. `.wrangler/state/` is local test data.

For later code or publication changes, run the checks appropriate to the change:

```powershell
npm test
npm run check:deploy
```

`check:deploy` bundles and performs a dry run; it does not publish. With a local
server running, `npm run verify` checks routes and assets without writing data.
These commands were **not rerun for this documentation-only parking change**.

Deployment remains owner-run under [DEPLOY.md](../DEPLOY.md). This handoff does
not deploy, change DNS, provision another Worker/database, apply remote
migrations, or rotate secrets. A later deployment request should be handled
according to the authorization and repository instructions then in force.

Keep these operational distinctions:

- `content/catalog.json`, `web/`, `worker/`, `lib/`, `scripts/`, and `migrations/`
  are source inputs. `dist/` and `generated/` are generated outputs.
- `snapshots/` contains versioned publication inputs; preserve selected snapshot
  files together with their catalog publication pointers.
- Cloudflare and mail limits can be shared with other applications in the same
  account. A separate Worker/database does not create another account allowance.
- Keep `AUTH_SECRET` stable and backed up. It participates in account lookup;
  replacing it casually is not routine key rotation.
- Website code rollback and database rollback are separate. Back up/export
  production data before a future migration; this handoff has not made a backup.
- Do not change the unrelated personal website or its database while maintaining
  Memespace. Both Memespace domains use the documented Memespace target, while
  sessions remain host-specific.

## Uncommitted work that must survive the pause

At the start of the parking task, the branch was `main`, tracking `origin/main`,
with HEAD `d2e3f00af831d5f6c4ca81bdd9f34475ac3580f1`.

The following files were **already modified** before this handoff was written:

```text
README.md
content/catalog.json
docs/ARCHITECTURE.md
docs/PUBLISHING.md
lib/catalog.mjs
scripts/build.mjs
tests/publication.test.mjs
web/graph.js
```

The two research documents were already present as untracked files:

```text
docs/DECENTRALIZATION-RESEARCH.md
docs/GITHUB-RUST-CLIENT-FEASIBILITY.md
```

This parking task adds this handoff and the restart roadmap, and adds a status
pointer to the README. It leaves the existing application edits intact. No
commit, push, or deployment is included. Git's HEAD alone therefore does not
capture the complete handoff. Preserve the working directory or deliberately
review and save all intended files before moving machines or cleaning the tree;
do not reset or discard the listed changes to get a clean starting point.

The modified-file list records a moment in time. Reinspect it on return; it is
not a perpetual instruction to retain a particular diff unchanged.

## Durable intent and unresolved choices

- The future app's core is interaction with Git-tracked folders identified by
  a minimal `manifest.json`. A Meme can hold any kind of work; human and AI Minds
  participate. Writing and deliberate publication describe the current site's
  focus, not a Markdown-first requirement for the future app. The network should
  connect work and participants without making the founder the permanent
  custodian of everyone's data.
- The founder intends to lead the Memespace organization initially and set its
  community rules. Provider choice and compatible independent communities can
  coexist with that role. No mandatory transfer of leadership or DAO is agreed.
- A bounded GitHub-backed pilot is a plausible bootstrap. It is centralized in
  important ways. Repository ownership, sign-in, stable application identity,
  publication authority, hosting, and discovery are separate responsibilities.
- Rust is a preference. Tauri with a Rust core and reusable web UI is a proposed
  route, not an installed stack or a requirement to rewrite all UI code in Rust.
- Library is the founder's own full UX skin, influenced by Wikipedia, Telegram,
  and Obsidian. Agora, Casino, and independently developed skins remain possible
  experiences. The November 0.0.1 ambition includes at least three developed
  skins and broad platform support. UX, ranking, reactions, chats/channels,
  constitutions, and federations are conventions, not mandatory core semantics.
  Exact implementations and manifest field names remain undecided. Prefer
  simplicity even when achieving it means more manual hassle.
- Decentralization research conditionally favors a small Nostr experiment, with
  AT Protocol a serious alternative. No production protocol has been selected.
  Hashes/signatures cannot guarantee truth, availability, recovery, or erasure.
- The desired cofounder is the founder's girlfriend, a medical doctor from SBMU.
  Her own interest, role, availability, equity, and commitment have not been
  established here. Do not assign duties or redirect the product into medicine
  on the strength of her degree.
- YC and feedback from Sam Harris, Jonathan Haidt, and Alain de Botton were
  explored as possibilities. No application or outreach was sent. Any future
  submission, contact route, recipient interest, or use of their agents needs
  fresh verification and the user's instruction to send.

## First handoff back to the founder

On an authorized return, report what is actually working now, what changed while
parked, and the smallest next milestone. Use the roadmap's acceptance criteria
to make the next result reviewable. Keep thesis/paper commitments and available
time in view. If the founder still wants only the simple site, that remains a
complete and valid direction.
