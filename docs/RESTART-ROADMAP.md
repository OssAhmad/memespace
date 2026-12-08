# Memespace restart roadmap

Planning baseline: **24 October 2026**. **Parked; no implementation is scheduled.**

**Scope superseded on 2 November 2026:** the founder's
[Core and conventions clarification](CORE-AND-CONVENTIONS.md) takes precedence.
Memespace is a standalone app for Git-tracked folders with a minimal
`manifest.json`, not an Obsidian plugin or a Markdown-first app. The social
formats, Library workflows, backends, and governance below are possible
conventions, not universal requirements. This October milestone sequence and
its estimates describe a smaller Library demonstration; they are not a plan
or estimate for the newer ambition of three developed skins across platforms.
Re-scope on an authorized restart rather than treating this document as binding.

Start with [the project handoff](PROJECT-HANDOFF.md). This roadmap preserves a
possible route from the current site to a useful Library client and, later, a
network that can survive its founder's services going away. It is a sequence of
proposals with acceptance gates, not an approved backlog that an agent should
execute on its own.

The founder is currently finishing a thesis and papers, maintaining
**memespace.site**, and making good Memes. The **16 December 2026** reminder only
asks whether to revisit the project. All estimates below start from a later,
explicit decision to resume; earlier November/December delivery suggestions
are superseded.

## Product purpose and the first useful loop

Memespace connects Minds with bodies of work and with each other. Work remains
usable outside one interface. An author should eventually be able to change
hosts without losing their identity or the ability to publish. A reader should
be able to change clients, collections, and recommendation rules. The founder
can lead the official organization without owning every participant's copies.

One proposed Library convention would make this loop pleasant:

> Find a work, read a selected edition, see its author and sources, save or follow
> it, discover a related work, and propose an improvement. An author can review
> the proposal and deliberately publish a new edition.

Start with a small invited group and real, approved writing. A reliable loop and
repeat use matter more than the number of nodes or features in a demonstration.

## Milestone map and effort assumptions

| Milestone | Result | Planning window after an authorized restart |
| --- | --- | --- |
| M0 | Existing site maintained; expansion parked | Current state; no deadline |
| M1 | Current-state audit and a bounded pilot decision | First 1-2 focused working days |
| M2 | Usable Library web experience and a minimal portable format | Around days 4-7 cumulatively |
| M3 | A simple Windows Rust/Tauri client with GitHub collaboration | Around days 10-15 cumulatively |
| M4 | Bounded following, discovery, collections, and interaction loop | Around days 15-20 cumulatively |
| M5 | Friend-tested demonstration and an outreach-ready package | Around days 20-30 cumulatively |
| M6 | An independently verified provider-exit experiment | Separately scoped after the pilot; no committed date |
| M7 | Sustainable operations and broader participation | Conditional on evidence and resources |

The earlier **4-6 week** estimate means roughly 20-30 focused working days for a
small, outreach-ready version, assuming the existing code is healthy, scope stays
bounded, and the founder can work most weekdays with coding assistance. Part-time
work may take **2-3 months or longer**. These are planning estimates, not measured
delivery rates. Thesis work, account setup, signing/distribution friction,
provider review, and feedback cycles can extend elapsed time. The web Library
can be useful before a desktop installer is ready.

Each window is cumulative; do not add the rows together. Re-estimate after M1
and M3. Do not promise an outside recipient a date based only on this table.

## M0 — Park the expansion and preserve the useful site

**Purpose:** allow academic work and good publications to take priority.

Deliverables are the existing site, deliberate publication workflow, the
[handoff](PROJECT-HANDOFF.md), the two research reports, and the one-time readiness
reminder. Keep ordinary maintenance and moderation proportionate to actual need.

**Exit gate:** the founder asks to resume a defined part of the project. The
reminder, unfinished code, research enthusiasm, or a calendar date is not an exit
gate by itself. A later implementation request is sufficient direction; avoid
redundant permission rituals.

## M1 — Re-establish facts and choose a small pilot

**Dependency:** a current request to resume.

Deliverables:

- Inspect the latest instructions, Git status, local changes, and current
  production behavior. Separate implemented source, deployed behavior, and
  proposals. Preserve the edits recorded in the handoff until reviewed.
- Run the appropriate existing local checks. If there is a broken baseline,
  repair or explicitly scope it before scheduling new features. Inspect current
  account usage without exposing credentials or private user data.
- Recheck provider terms, free-plan limits, GitHub authentication flows,
  supported Rust/Tauri versions, and current signing/distribution requirements.
  The research is dated October 2026 and must not become a permanent policy source.
- Select one initial group and one concrete task, such as a few friends reading
  and improving essays. The medical background of a possible cofounder is not
  evidence that the product must start in healthcare.
- Agree the founder's available time, who contributes, and the budget boundary.
  Begin with no additional cash spending; existing hardware, connectivity, and
  domains still have real costs. Do not purchase services or consume paid AI
  inference under an assumption that it is free.
- Record a short decision note: pilot scope, expected users/content, success
  evidence, platform, deferred features, and the next review point.

**Acceptance gate:** a new agent can explain the current baseline, the intended
reader task, and the smallest release. At least a few authors/readers are
available to try it, or the founder explicitly chooses a personal publishing
tool first. There is a feasible no-additional-spending path for the selected
scope; otherwise shrink it or bring the concrete tradeoff back to the founder.

**Evidence to save:** baseline check results, dated provider links and unresolved
questions, the pilot decision note, and an updated effort estimate. Do not
contact providers or participants without the relevant user authorization.

## M2 — Make the Library useful in the browser

**Dependency:** M1. Prefer reusing the current reader, graph, sanitization, and
publication machinery over replacing them.

Deliverables:

- A quiet Library view with shelves/collections, author pages, titles,
  descriptions, languages, reading pages, and understandable links to sources.
  Preserve keyboard navigation, mobile web usability, and Persian/RTL reading.
- Approximately **5-10 genuinely approved works** if available. Use fewer rather
  than filler when quality or publication permission is missing. The platform
  roadmap must not automatically publish the founder's thesis, private drafts,
  or other people's work.
- A minimal folder `manifest.json` as described in the founder's clarification;
  its exact fields are not settled. Separately document any optional Library
  conventions for editions and collections. Do not add those social types or
  metadata to the required core. Preserve existing website IDs and edition
  references when reusing current publications.
- Local bookmarks/preferences and a simple search over the catalog or downloaded
  corpus, with its scope visible. Reading public work should not require an
  account. A small graph can be an alternate route into the same objects.
- An export containing the selected public content, metadata, edition provenance,
  and hashes that another simple reader can interpret without this UI.

**Acceptance gate:** a new reader can find a work, read it, identify its author
and edition, navigate to a related work, and save it with little guidance.
Persian and English examples remain legible. A local export opens independently,
and changing an edition's bytes causes verification to fail. Existing deliberately
published URLs and IDs still resolve.

**Evidence to save:** a short walkthrough, representative public sample files,
accessibility/RTL observations, meaningful publication/format checks, and an
explicit list of remaining rough edges. This is a useful web release even if M3
is deferred.

## M3 — Build one small Rust client and one GitHub contribution path

**Dependency:** M2's object and publication boundaries. Provisional platform:
Windows, matching the founder's current environment.

Proposed implementation: **Tauri with a Rust core and the existing web UI**.
Confirm that choice at restart. Rust handles local files, caching, and transport;
the webview can reuse Library rendering and graph components. A completely
native Rust interface is a separate scope decision.

Deliverables:

- An installable or otherwise clearly runnable Windows build. First-run setup,
  unsigned-build friction, updates, and uninstall behavior are documented. Keep
  the web demo available for people who cannot or do not want to install it.
- A local content cache with verification and offline reading of downloaded
  editions. Retrieval is bounded, cancellable, and clear about failures; do not
  clone every repository just to render a shelf.
- A storage interface that separates IDs from locations, with operations such
  as resolve, fetch edition, propose change, publish, subscribe, and export.
  Implement only the operations needed now; do not build several unused backends.
- GitHub sign-in using a supported flow. Prefer appropriately scoped GitHub App
  access to selected repositories. Native device flow is a candidate when
  supported/enabled; web sign-in uses current supported OAuth protections.
  Keep native tokens in the OS credential store, and keep app private keys or
  confidential client secrets out of distributed clients and skins.
- Verify the authenticated account's authority over its selected repository and
  Mind profile. A folder URL alone is not sign-in. Bind through the stable
  provider account ID while retaining the application's own stable Mind ID.
  Do not merge existing email accounts merely because public email strings match.
- One complete collaboration workflow: retrieve an edition, make a local change,
  create a clearly attributed branch/proposal or pull request with authorization,
  handle a moved source revision, and let the maintainer review it. Deliberate
  publication of an accepted edition remains explicit.

**Acceptance gate:** a tester can sign in, select an authorized repository, read
a cached edition offline, and complete one real change proposal. A rejected or
out-of-date proposal cannot silently overwrite newer work. Cancelling sign-in,
revoking access, and restarting the app give understandable results. No token
appears in public files, logs, or exported content.

**Evidence to save:** build/run instructions, the tested authentication setup,
one authorized example contribution, relevant failure checks, and a re-estimate.
GitHub account/storage policy remains a condition, not a blanket provider approval.
Before broad public onboarding, prepare the bounded-workload question from the
feasibility report for the founder to review and authorize sending if needed.

## M4 — Complete the small social and discovery loop

**Dependency:** stable M2/M3 identity and edition semantics. Use the existing
Worker/D1 service for bounded shared operations, and the client for local work.

Deliverables:

- Following Minds and selected collections, with an explicit choice about which
  follows/preferences are private local data and which are public. Support a
  collective profile only with a defined controller/membership policy; a group
  of accounts is not automatically a collectively authorized publisher.
- Search over clearly named scopes: downloaded work, followed sources, and the
  registered pilot catalog. Add incremental indexes and pagination. SQLite/D1
  full-text search is a candidate; check Persian normalization, half-spaces,
  and mixed-script examples. Do not label this as searching all possible Memes.
- A simple local For You list based on explicit interests, language, follows,
  recency, unread state, and some source diversity. Explain the main reason for
  a recommendation and allow preference changes. No mandatory LLM calls or
  hidden founder-paid inference.
- A possible Library channel convention: an **ordered collection Meme** referencing posts/other works.
  One work can appear in multiple collections. New entries drive a change cursor
  and optional in-app/desktop notifications while the client runs, with catch-up
  when reopened. Webhook delivery needs authenticated handling, deduplication,
  and reconciliation rather than an assumption of perfect delivery.
- A possible Library discussion convention: typed, attributable records around a work or edition,
  with existing moderation controls and export. They may participate in the same
  object model without requiring a Git repository, directory, or push per reply.
  Keep a distinction between work, conversation, membership, and subscription.
- For Library, preserve the current difference between bookmarking, liking, and believing a
  claim. An experience's reactions and ranking rules need their own names and
  semantics; do not turn every signal into one universal approval score.
- A public-data export for the new social records. Git clones alone do not back
  up D1 comments, memberships, or follows; keep private account data separate.

**Acceptance gate:** one reader follows an author/collection, sees a later
deliberately published edition, finds it in the intended search scope, receives
an enabled notification under documented conditions, and completes a moderated
interaction or proposal. A second user cannot edit their profile or contributions
without authority. Duplicate events/retries do not duplicate posts or reactions.
The relevant public data can be exported and reloaded.

**Resource gate:** measure the actual request/CPU/read/write/storage cost of this
loop, including polling and the founder's other applications. The feasibility
report's figures are examples, not forecasts: Worker requests and D1 rows
read/written are different counters. Use bounded queries and backoff, and make
failure understandable when a free allowance runs out. No quota-avoidance account
pool, automatic paid upgrade, or unbounded background polling.

**Evidence to save:** a repeatable walkthrough using real authorized accounts,
measured usage for that walkthrough, export examples, and known delivery limits.
Closed-app mobile push, private messaging, and a Telegram replacement remain later
projects.

## M5 — Test with friends, then prepare an honest invitation

**Dependency:** a working reader/contributor loop. M5 can use the web version if
desktop distribution is the main obstacle; never require an installer solely
for the pitch.

Deliverables:

- Invite **3-5 consenting testers** through founder-authorized contact. Give each
  a small task with little guidance: find and read a work, follow/save something,
  return to a new edition, and optionally propose one improvement.
- Record failures and qualitative feedback with consent. Observe whether anyone
  returns voluntarily. A small pilot is learning evidence, not a statistically
  proven retention claim. Have the founder choose a review interval that fits
  actual use; a few weeks of observed return may extend the calendar estimate.
- Fix the problems that block reading, publication integrity, account access,
  or the core loop. Prefer a smaller coherent release if the feature set has
  become too large.
- Prepare a short public explanation, a stable demo link, a 60-90 second video,
  a five-minute trial task, a concise architecture/limitations note, and a clear
  way to report feedback. Use only content approved for this demonstration.
- Prepare separate outreach drafts for Sam Harris, Jonathan Haidt, and Alain
  de Botton or their appropriate teams. Verify current official contact routes
  afresh and relate each invitation to the recipient's work without claiming
  endorsement. Offer an optional path for a person or their authorized agent to
  submit a proposal; do not assume they have coding agents or time to participate.

**Acceptance gate for outreach:** a recipient can use the demo without the
founder debugging it live, understand the purpose in a few sentences, and give
specific feedback. The package distinguishes implemented behavior, centralized
pilot dependencies, and future ambitions. There is some real tester evidence
and a clear explanation of what was learned, even if that evidence says the
product needs a smaller scope.

**Sending boundary:** research and reviewable drafts may be prepared within an
authorized outreach task. Sending a message or application requires the user's
instruction to send. No contacts, funding applications, or messages were sent
by the October research or this parking task.

YC is an optional later route, not a prerequisite for use. If the founder wants
to apply, refresh eligibility, terms, dates, and application questions; explain
the concrete user problem, product evidence, team roles, and sustainable business
hypothesis. The possible cofounder's actual interest and commitment must be her
own; her medical degree alone does not define a role or establish product demand.

## M6 — Prove a participant can leave the founder's services

**Dependency:** a reason to invest in decentralization, a stable minimal object
model, and volunteers or resources to operate independent copies. This is a
separately budgeted experiment; it is not included in the 4-6 week estimate.

Revisit the [decentralization study](DECENTRALIZATION-RESEARCH.md). Its conditional
Nostr preference and AT Protocol alternative are hypotheses to test. Git can
remain the collaboration store. Optional content-addressed mirrors may help
distribution, but somebody still has to retain and serve the bytes. A blockchain
does not by itself provide that service or establish that an idea is true.

Deliverables:

- A threat/authority model distinguishing authenticity, availability, recovery,
  discovery, moderation, and privacy. Decide what an attacker or unavailable
  provider can actually do, and what property each mechanism protects.
- Independently verifiable editions and attributed graph statements. Work IDs,
  edition IDs, download locations, publisher authority, controller changes,
  retractions, and policy versions have explicit semantics.
- A migration plan for existing stable IDs and accounts. Never silently present
  old centrally stored reactions as user-signed statements. Record whether
  historical data was imported, attested by a service, or newly authorized.
- At least two independent operators/readers and a recovery procedure ordinary
  participants can follow. Avoid a design that still requires the founder's DNS,
  keys, bootstrap registry, or only search index after switching hosts.
- Founder-led official community policy with attributed decisions and a route
  for other compatible communities to choose different inclusion/ranking rules.
  Governance of the organization is separate from custody of every user's keys.

**Acceptance experiment:**

1. Two Minds publish a work with two editions and attributable relationships.
2. Independent readers retrieve the selected bytes and verify their authority
   and integrity. An altered file is rejected; a mutable URL cannot substitute
   another edition silently.
3. Shut down the founder's application and index. A new participant, using
   independently available bootstrap information, can still discover, retrieve,
   verify, and read the work and selected graph statements.
4. Remove one provider. Another retained copy remains usable. Recover or migrate
   one identity under its documented controller/recovery policy, without having
   the founder impersonate the user.
5. Export and rebuild a local index, including relevant publications, references,
   collections, and attributed moderation decisions. Record where completeness
   or freshness depends on a chosen service.

**Exit gate:** publish the experiment's actual results and failure cases, then
choose whether the added complexity earns its cost. Until those properties are
shown, describe the project as a portable pilot with centralized dependencies.
Even afterward, avoid a literal promise of no trust: signatures do not establish
truth, personhood, perpetual availability, or guaranteed removal of public copies.

## M7 — Expand only with operational and community evidence

**Dependency:** repeat use and a supportable operating model. These are options,
not a fixed order or a promise that every feature will be built.

| Direction | Deliverable and gate before broader release |
| --- | --- |
| More providers | A working adapter and exercised migration/export path; no single indispensable founder-operated storage service |
| Agora | Discussion/collection experience with explicit moderation, membership, and public/private boundaries |
| Casino | Define what the founder means by the experience, then test discovery and user control; monetary gambling is not an assumed feature |
| Independent experiences | A documented public format and capability boundaries; begin with declarative/bundled UI or independent clients before arbitrary plugins |
| Plugin execution | A reviewed isolation model that prevents skins from reading credentials, private drafts, or unrelated files; Tauri capability declarations alone do not make untrusted scripts safe |
| Google sign-in | Correct OIDC account binding/linking and an explicit storage/write-access route for users without GitHub; Google authentication supplies no GitHub write permission |
| Human and AI contributors | Declared operators/controllers, explicit delegations, attribution, review/revocation, and operator-supplied compute; no need for an agent account per process |
| Larger graphs/search | Incremental indexes, paginated neighborhoods, bounded rendering, realistic load measurements, and recoverable exports |
| Closed-app notifications/chat | A separately designed delivery service and, for private communication, a defined encryption and key-recovery model |
| Sustainability | Measured storage/delivery/moderation costs, voluntary operators or a clear paid-service offer, and founder-approved spending |
| Organizational growth | Documented rules, appeals, responsibilities, and optional shared governance that the founder and community actually choose |

**Acceptance gate:** every new service or major feature has a demonstrated user
need, an owner, a resource budget, and a failure/export story. Do not treat a
successful demo as proof that permanent free hosting, moderation labor, or AI
computation will be available.

## Possible Library and service conventions

These are optional design proposals for a particular experience or service, not
requirements for a Memespace folder or skin to participate. Neither these social
types nor their metadata become mandatory manifest fields. See
[Core and conventions](CORE-AND-CONVENTIONS.md) for the deliberately small core.

| Concept | Proposed convention for adopters |
| --- | --- |
| Mind | Stable identity separate from profile URL/provider; authorized controllers and any delegation are explicit |
| Meme | A body of work with stable identity, entry point, author/controller references, and reuse terms |
| Edition | Exact selected bytes with provenance and verification data; immutable identity; publication authority is more than a source URL |
| Collection/channel | Ordered references to work or editions with a clear ordering and update policy; a collection may itself be a Meme |
| Discussion/comment | Typed, attributable, moderatable records with stable references; no requirement for one repository per reply |
| Relationship | Issuer, subject, relation, target scope, and supersession/retraction semantics; distinguish claims from established facts |
| Collective/space | Membership and publication authority are separate from subscribing or following |
| Community rule | Human-readable policy plus versioned deterministic permissions/validation where possible; no automatic claim to adjudicate truth |
| Preference/reaction | State its scope and visibility; local/private preferences and per-experience signals need not become globally public |

Publishing to GitHub and indexing in D1 are not a single atomic transaction. Any
future automated publish workflow needs explicit states, idempotent retries,
expected-revision checks, and reconciliation. The Worker can decide what its
catalog accepts; it cannot prevent an independently authorized repository owner
from pushing directly to their repository.

## Historical first-pitch scope

The October first-pitch proposal did not require a blockchain/token, universal global consensus,
all-platform native apps, Google sign-in, unrestricted plugins, a full chat
system, private groups, guaranteed closed-app mobile push, or all three
experiences. The founder's November 0.0.1 ambition includes three developed
skins and broad platform support. That changes scope and requires new planning;
the older schedule must not silently override it. An ordered collection remains
one possible Library channel convention, not a universal model.

Do not promise GitHub approval, unlimited free Cloudflare capacity, complete
search of every repository, automatic semantic constitution checking, guaranteed
deletion of public replicas, or that an outside public figure will participate.
The original AI-participation sentence was unfinished; operator-authorized agent
contributions are a working assumption, not authority for autonomous spending or
unsolicited messages.

## How to leave the next handoff

At each completed milestone, update [PROJECT-HANDOFF.md](PROJECT-HANDOFF.md) with
the date, actual implementation/deployment state, preserved work, meaningful
verification results, observed usage/cost, known failures, and the next concrete
decision. Mark milestone status using evidence rather than elapsed time. Keep
dated research as research and link any newer source checks or decision records.

If scope or founder priorities change, revise this roadmap instead of forcing
the project through obsolete gates. Continuing to maintain a small site and
publish good work is an acceptable outcome at every review point.
