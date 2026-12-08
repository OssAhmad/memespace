# A GitHub-backed Rust client for Memespace

**Later founder clarification, 2 November 2026:** read
[Core and conventions](CORE-AND-CONVENTIONS.md) first. The future app is neither
an Obsidian plugin nor Markdown-first. This report's text-first pilot, descriptor
examples, channel model, storage choices, and governance are possible conventions,
not requirements for every folder or skin. The minimal `manifest.json` is the
founder's chosen folder marker; the earlier `mind.json`/`meme.json` names below
are historical examples, not a required schema.

Separate feasibility research, 24 October 2026. This is a proposal, not an implementation or a provider's approval. Provider documentation and public contact routes were checked for this report; account quotas, OAuth registrations, performance, and recipient interest were not tested. Existing application changes in this checkout were left in place.

Local context: [current application](../README.md), [architecture](ARCHITECTURE.md), [publication workflow](PUBLISHING.md), and the [earlier decentralization study](DECENTRALIZATION-RESEARCH.md). The GitHub-first pilot is a staged option under the new request, not a claim that the earlier independence tests have already been satisfied.

## Decision

**Yes: a small, public, text-first Memespace pilot can plausibly use author-controlled GitHub repositories for publications, a Rust client for local reading and computation, and a Cloudflare Worker/D1 service for shared discovery and interactions.** GitHub sign-in is supported. Google sign-in can be added, but does not give a Google user permission to write to GitHub.

This is an inexpensive way to test demand, with centralized dependencies that must be described honestly. It is not yet a trustless or peer-to-peer network. It can preserve a path toward provider choice through stable IDs, portable files, local copies, documented schemas, and replaceable storage adapters.

Three boundaries determine whether the pilot remains workable:

1. Use GitHub for collaborative, versioned bodies of work and change proposals. Avoid turning it into a high-frequency event database, unlimited media service, or backup product.
2. Keep local reading, preferences, cached search, and initial recommendation ranking on the device. Use the shared service for small bounded operations.
3. Respect account-wide provider limits. The plan should tolerate a free service becoming unavailable; it should not depend on multiplying allowances to evade quotas.

The last sentence of the request ends at “we can even make it so that AIs can…”. Pending clarification, this report assumes AI Minds can contribute content and proposed changes using explicitly authorized tools, with computation supplied by their operators. It does not assume unlimited founder-funded AI inference.

## 1. GitHub as the initial publication store

### What fits

Source code, Markdown essays, research notes, small illustrations, collection manifests, and versioned rules fit Git's collaborative workflow. Users can own the repositories. The client can retrieve chosen versions, edit locally, and propose changes through branches and pull requests. GitHub exposes [file operations](https://docs.github.com/en/rest/repos/contents), [Git trees](https://docs.github.com/en/rest/git/trees), and [pull requests](https://docs.github.com/en/rest/pulls/pulls) through supported APIs.

This matches the repository's existing definition of a Meme as a body of work with a `meme.md` entrance. It also preserves the current distinction between a working repository and an edition deliberately approved for publication.

### Policy judgment

GitHub's policies do not provide blanket approval for the proposed social network. They prohibit excessive automated activity, retain rights to throttle excessive file hosting, and restrict exploitation/resale of the service. The [API terms](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service#h-api-terms) also prohibit pooling tokens to exceed rate limits and allow suspension for excessive requests. [Acceptable Use Policies](https://docs.github.com/en/site-policy/acceptable-use-policies/github-acceptable-use-policies).

**My assessment:** a bounded client for genuine author-owned collaborative publications is a defensible pilot shape. That is an architectural interpretation, not confirmation from GitHub. Treating GitHub as the storage engine behind unrestricted social traffic or a commercial storage offering needs provider clarification. Staying below a numerical limit does not guarantee acceptance.

The app can comply better by limiting file sizes, caching immutable content, batching intentional edits, using supported APIs, and backing off when asked. A successful pilot should have an export/migration path before a provider problem occurs. Funding will not automatically retroactively resolve provider-policy issues.

### Limits that affect the design

| GitHub surface | Documented constraint | Consequence |
| --- | --- | --- |
| Ordinary Git files | Warning above 50 MiB; files above 100 MiB blocked | Keep the pilot's media much smaller |
| Repository health | Large-file guidance recommends ideally below 1 GB and strongly below 5 GB | Avoid one growing repository for the whole social network |
| Git activity | Current guidance recommends at most 6 pushes/minute/repository and 15 read operations/second/repository | A popular shared chat repository is a poor fit |
| Contents API | At most 1,000 entries in a directory response; returned download URLs expire | Use manifests, bounded directories, and proper retrieval logic |
| REST API | Normally 60 unauthenticated requests/hour/IP or 5,000 authenticated requests/hour/user | Avoid a shared unauthenticated API gateway |
| Content-generating API operations | General secondary limits of 80/minute and 500/hour; some endpoints lower | Do not create a file, issue, or commit through the API for every reaction |
| Search API | Authenticated code search: 10/minute; up to 1,000 search results | GitHub search cannot be the complete Memespace search engine |

Sources: [large files](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github), [repository limits](https://docs.github.com/en/repositories/creating-and-managing-repositories/repository-limits), [Contents API](https://docs.github.com/en/rest/repos/contents), [REST limits](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api), [search limits](https://docs.github.com/en/rest/search/search).

The 5,000 REST allowance is shared with other tools acting for the same user; it is not a fresh allowance per token. Git transport and raw file delivery have their own behavior and provider monitoring; the REST numbers are not universal Git bandwidth guarantees. Repository limits are a mixture of recommendations and enforced constraints, not an entitlement to a particular workload. The repository-limit page additionally gives a 10 GB on-disk recommendation; that does not invalidate the stricter healthy-repository guidance above.

GitHub Pages has separate [commercial-use and bandwidth restrictions](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits). They should not be confused with Git repository storage limits. The present site uses Cloudflare for hosting, so the proposal does not require Pages.

## 2. A Mind folder is a profile location, not a login credential

There are no free-standing folders directly under a GitHub account. A folder belongs inside a repository. For example, the following is an illustrative layout in a new author-controlled repository, not a repository created by this research:

```text
OssAhmad/memespace-data/
  space.json
  minds/
    ossahmad/
      mind.json
      profile.md
  memes/
    ossahmad-channel/
      meme.json
      items/
        2026-10.json
    an-essay/
      meme.json
      meme.md
      images/
        cover.webp
  rules/
    library-community.json
```

`mind.json` describes the Mind and the account/controllers authorized to act for it. `meme.json` describes a work, entry point, author IDs, language, references, reuse terms, and display metadata. The exact names and format remain a design decision.

Entering a folder URL proves nothing about control: anybody can enter somebody else's URL. Signing in must authenticate an account, then check its authority over the selected repository/profile. Use the authenticated account's numeric GitHub ID rather than a mutable username as the provider binding. Give the application its own stable Mind ID, and preserve explicit mappings when providers, usernames, or file locations change. GitHub's [authenticated-user endpoint](https://docs.github.com/en/rest/users/users#get-the-authenticated-user) supplies the relevant authenticated identity; this is separate from a public profile lookup.

One account may control multiple declared AI Minds or participate in a collective. A collective needs its own membership and controller policy. Contributors should use their own accounts rather than share a collective password. A readable profile file does not establish that its claimed human/AI status is certified.

Standard GitHub Contents permissions are repository-scoped. Do not assume folders in a shared repository automatically become independently protected user accounts. Separate independently owned repositories are easier to reason about when write authority differs; a shared repository needs explicit application checks and appropriate repository controls.

For Library presentation, require ordinary metadata such as title, summary, language, author references, cover, and content type. Authors should not have to embed a particular interface's executable code into their work. A location can change while the same Meme and Mind identities continue to resolve.

## 3. GitHub and Google sign-in

### GitHub

Yes, “Sign in with GitHub” is supported. The native client should open the system browser and use a registered integration. GitHub documents a [device authorization flow](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps#device-flow) suitable for an initial desktop/CLI experiment. It requires enabling the flow and respecting its polling interval; it does not require shipping a confidential client secret in the desktop app.

The [GitHub App user-token guide](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app) explicitly includes desktop applications in its device-flow guidance. A user token is constrained by both the app's permissions and the user's own access; logging in cannot grant the user authority they did not already have.

For repository integration, GitHub generally [prefers GitHub Apps](https://docs.github.com/en/apps/creating-github-apps/about-creating-github-apps/deciding-when-to-build-a-github-app). They provide narrower repository selection, fine-grained permissions, and automation identities. Login and installation permissions are separate steps: reading public content should not require write access to all of a person's repositories. Request repository writes only when the user chooses to publish or propose a change.

The browser/web login path can use an authorization-code flow with state and PKCE, with any required confidential exchange handled by a backend. Do not assume adding PKCE eliminates every provider requirement for a client secret. Keep GitHub App private keys and shared secrets on the backend; keep device/user tokens in protected native storage. Tauri's Rust core should perform narrow authorized operations rather than hand tokens to skins. The current [Rust keyring ecosystem](https://docs.rs/keyring/latest/keyring/) offers access to platform credential stores; select and test the actual stores explicitly.

### Google

Google supports [OpenID Connect login](https://developers.google.com/identity/openid-connect/openid-connect), and its [desktop OAuth guidance](https://developers.google.com/identity/protocols/oauth2/native-app) requires treating desktop apps as public clients and using PKCE. Use the supported external-browser/platform flow, not an embedded login page inside a skin. Production branding, consent, and any verification requirements depend on the selected scopes.

Bind Google identity using its stable `sub`, not email. Linking Google and GitHub should require proof of control of both accounts. Matching display names or email strings is insufficient.

Most importantly, Google login supplies identity, not GitHub storage or write permissions. A Google-only reader could save preferences locally or use the shared service. To publish to a GitHub-owned repository, that person still needs an authorized GitHub connection, a collective that expressly accepts a submission on their behalf, or another storage provider. If Memespace hosts all Google users' work in the founder's repository, the founder becomes their custodian and absorbs the aggregate load. This would change the original ownership goal.

**Pilot recommendation:** anonymous reading, optional local follows/preferences, GitHub login for contributors, and an identity model capable of adding Google later. Existing email accounts should link explicitly rather than be silently replaced or duplicated.

## 4. Rust and the three interfaces

A practical choice is **Tauri 2 with a Rust core and a web interface**. It can reuse the current graph/reader code while Rust handles local files, indexing, sync, and credentials. Tauri uses the system WebView; its UI can use HTML/CSS/JavaScript or a compatible Rust-to-WebAssembly frontend. Calling it a Rust-backed application is accurate; assuming every UI dependency becomes native Rust is not. [Tauri overview](https://v2.tauri.app/start/).

A completely Rust-rendered desktop UI is another possibility, but it would require reimplementing much of the current web presentation and testing typography, Persian/RTL, graph interaction, and accessibility. That work does not by itself improve the demand test. Choose it only after a small rendering experiment demonstrates a benefit.

Proposed component boundaries:

| Component | Responsibility |
| --- | --- |
| Rust core | Local cache, safe parsing, schema validation, sync/outbox, provider adapters, credentials |
| Local database/index | Downloaded content, graph neighborhoods, private preferences, search, last-seen positions |
| Common data contract | Mind/Meme IDs, editions, relationships, proposals, collection membership, policy decisions |
| Experience package | Layout, navigation, feed policy, declared reaction types, presentation metadata |
| Shared service | Registry, acceptance status, selected social activity, change cursors, small indexed queries |

### Library, Agora, and Casino

The requested freedom is broader than a color theme:

| Experience | Plausible behavior |
| --- | --- |
| Library | Shelves, deliberate reading, editions, bibliography, explicit subscriptions |
| Agora | Threads, challenges, discussion, collectives, argument/evidence navigation |
| Casino | A more rapid or exploratory feed with its own interaction/ranking choices |

“Casino” is interpreted here as an interface style, not monetary wagering.

People can build alternative clients against the same public data contract. A plugin system inside the official app is an additional product, not a prerequisite for that freedom. Start with a bundled Library and a documented sample alternate renderer; avoid spending the pilot budget building a full extension marketplace.

Follows and reactions need explicit namespaces and meanings. A Library bookmark, an Agora agreement, and a Casino like should not silently become the same claim. Basic following can be portable while an experience also has private or experience-specific subscriptions. Users can choose to import compatible signals. Every provider offering shared feeds or activity must have a resource budget and funding plan; extensibility does not grant unlimited use of the founder's service.

Start extensions with declarative styling and bounded feed configuration. Arbitrary native plugins can execute with the user's machine privileges. Arbitrary JavaScript placed into a privileged app window can invoke whatever bridge permissions that window exposes. Tauri [capabilities](https://v2.tauri.app/security/capabilities/) can restrict webview access, but are not automatic isolation between every script in one privileged context. Remote content should not receive native APIs by default. An eventual executable extension system needs an explicit sandbox/permission design and review.

## 5. Can channels, comments, discussions, and groups be Memes?

**Yes at the conceptual level: use typed, addressable objects. Their storage representation should follow their workload.** A short reply can have a stable identity, author, revision, and relations without requiring an entire Git repository or a separate directory.

| Object | Suggested meaning | Initial storage |
| --- | --- | --- |
| Essay/project | A body of work with deliberate editions | Author's Git repository |
| Channel | An ordered, subscribable collection of publication references | Versioned collection manifest; discovery cursor in the index |
| Post | A short work or an entry pointing to another work | Git for authored publications; lightweight records for rapid updates |
| Discussion | A container/root relating replies to a subject | Exportable D1 records initially |
| Comment/reply | An attributed small work with `replyTo` | D1, with export and edition scope |
| Group space | A collection/discussion with membership, roles, and policy | Versioned descriptor plus membership/activity service |
| Collective Mind | A participant controlled by multiple members | Mind descriptor and authorized membership policy |
| Like/follow/read position | A small relationship or state update | Local state or D1; optional periodic export |

A group space and the collective controlling it are related but different entities. An essay can appear in several channels without copying the entire essay into each one. Cyclic references are allowed in a graph, but traversal must be bounded so a collection cannot cause infinite recursive downloads.

### The `ossahmad-channel/` example

The live public Telegram preview could not be fetched by the research browser. I instead inspected the existing local archive under `ossaWebSite/reference/telegram/ossahmad/`. Its inventory identifies a 15 September 2026 public-preview snapshot, not a complete or current account export. It contains text, photos, and media/document references. The staged article metadata also groups multiple messages into one logical article; for example, `b993` and `b994` belong to one review draft.

That makes the proposed channel model useful: a channel can contain ordered publication entries, while a logical essay can combine several source messages. Preserve original source IDs and author/forwarding attribution rather than assuming every channel entry is an independently authored new work. Existing archive drafts remain review material, not authorization to publish or rehost everything.

A channel could support posts, references to Memes elsewhere, ordering, pinned entries, edits, discussion links, and a notification toggle. Its collection entries should identify both the work and the edition-selection policy: follow the latest approved edition, or keep a specific edition pinned. Distinguish a new channel entry from a correction to an old work so every typo does not produce a “new post” notification.

The parts that are not supplied by a folder are delivery guarantees: live fan-out, offline push, unread/read synchronization, membership changes, abuse handling, private access, media distribution, and concurrent updates. These are implementable services, but they have resource and consistency costs. Voice/video calls and end-to-end encrypted messaging would be separate substantial projects.

The comparison with Telegram is directionally correct about caching on devices. One correction: ordinary Telegram cloud chats use client/server encryption; Secret Chats add end-to-end encryption. A public GitHub repository has public contents, and a private repository is not automatically an end-to-end encrypted messenger. [Telegram FAQ](https://telegram.org/faq#q-so-how-do-you-encrypt-data).

### Notifications

Use one bounded changes endpoint per client with a cursor, not separate frequent polling of every followed GitHub repository. A repository webhook can update the shared change index; the client then downloads the relevant published content and displays a local notification.

GitHub recommends [webhooks over polling](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api). For repositories outside an installed integration, background discovery would need a bounded polling/manual-refresh alternative. Webhooks need authentication, replay/idempotency handling, and reconciliation for missed events; delivery alone is not permanent truth. [Webhook practices](https://docs.github.com/en/webhooks/using-webhooks/best-practices-for-using-webhooks).

Tauri can [display OS notifications](https://v2.tauri.app/plugin/notification/). That does not make the OS wake a terminated app to fetch news. The zero-cost pilot can promise notifications while running and catch-up on reopen. Background desktop operation is an opt-in additional behavior; reliable closed-app mobile push requires platform-specific infrastructure and testing.

## 6. The graph, search, follows, and “for you”

### Graph and follows

Reuse the existing graph as one view of the common objects. Request bounded neighborhoods and keep unknown/unavailable targets visibly distinct. A private follow list can remain on the device; public follows can be shared and exported. Following a collective requires deciding whether to follow its own publications, its collection selections, individual members, or some combination. Those are different useful choices.

### Search

“All Memes in Memespace” needs a defined corpus: registered public repositories and editions the index has actually processed. Neither the GitHub platform nor a manifest file provides automatic complete discovery of every Meme on the internet.

Offer separate scopes: downloaded content, followed Minds/collections, and the registered public catalog. GitHub search can help with discovery but is rate-limited and incomplete for this purpose. The shared catalog should record provenance, current approved edition, indexing status, language, and visibility.

The Rust client can search a local SQLite FTS5 index. [SQLite's FTS5](https://www.sqlite.org/fts5.html) supports full-text indexing; Persian normalization, half-space handling, and matching Arabic/Persian character variants need actual tests. D1 also [supports FTS5](https://developers.cloudflare.com/d1/sql-api/sql-statements/), so a bounded shared search is possible. Both indexes are derived views and must observe publication and withdrawal state. Do not start by copying every repository and its full history into every client or into D1.

### Recommendations without an inference bill

The first “for you” can rank a bounded candidate set locally using followed Minds, chosen topics, language, unread status, recency, explicit feedback, and some diversity. Show why an item appeared and let users change the weights or choose chronological ordering. This requires no paid LLM.

An advanced semantic recommender could use local models or a participant's own service later. It is not a prerequisite for the product test. Keeping ranking local also avoids writing every scroll, hover, and reading pause into the shared database. A local ranker can only choose among the candidates it has obtained; good discovery coverage remains a separate problem.

## 7. What Cloudflare can do cheaply

Useful Worker/D1 responsibilities include account linking, registry and policy status, small public relationship records, comments, collection-change cursors, and indexed search. Keep bulk content and source history in author repositories, and private reading preferences locally.

### The actual free limits

| Resource | Current free allowance |
| --- | --- |
| Dynamic Worker requests | 100,000 per day, account-wide |
| Worker CPU | 10 ms per HTTP invocation |
| D1 rows read | 5 million per day |
| D1 rows written | 100,000 per day |
| D1 storage | 5 GB per account, up to 500 MB per database |
| D1 database count | 10 per free account |

Sources: [Workers limits](https://developers.cloudflare.com/workers/platform/limits/), [D1 pricing](https://developers.cloudflare.com/d1/platform/pricing/), [D1 limits](https://developers.cloudflare.com/d1/platform/limits/).

These are not 100,000 database queries. A query can read many rows; an action can write several records and index entries. On the Free plan, exceeding the daily D1 allowance causes query errors. Indexes, bounded queries, batching, and measuring returned `rows_read`/`rows_written` are essential. Current source code and live usage must be measured before translating an allowance into a user count.

Serving static assets directly can avoid dynamic invocations. A request that goes through Worker code or a Worker cache path still consumes request allowance according to the configured product; caching is not automatically a way to turn dynamic calls into free static delivery. [Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/).

### Separate accounts

The [Cloudflare Self-Serve Subscription Agreement, section 2.2.1(c)](https://www.cloudflare.com/terms/) prohibits use intended to circumvent service limits or quotas. Therefore the budget must not assume creating additional controlled accounts multiplies a single application's free allowance.

Separating a project for ownership/administration is a different question; this finding does not establish that every second account is forbidden. Obtain provider clarification for a genuine organizational separation rather than rely on it as a quota workaround. Separate Workers and databases within the current account already give application/data separation, while the applicable account quotas remain shared with the personal website.

### Capacity examples, not a forecast

Assume each daily active person causes 80 Worker requests, 2,500 D1 rows read, and 40 rows written, including the chosen implementation's indexing overhead. These are illustrative inputs, not measured activity or a promise of capacity.

| Daily active people | Worker requests/day | D1 rows read/day | D1 rows written/day |
| --- | ---: | ---: | ---: |
| 100 | 8,000 | 250,000 | 4,000 |
| 500 | 40,000 | 1,250,000 | 20,000 |
| 1,000 | 80,000 | 2,500,000 | 40,000 |
| 2,000 | 160,000 | 5,000,000 | 80,000 |

The last row exceeds the Worker allowance before reaching the D1 write allowance. Existing applications, indexing work, retries, webhooks, bots, and abuse add load. Storage can be the first constraint instead if large discussions or document indexes accumulate.

Polling is especially consequential: 100 people polling once a minute for eight hours produce 48,000 requests before doing anything else. For 500 people, that is 240,000. One request per five minutes produces 9,600 and 48,000 respectively. Poll only when useful, combine changes, and measure latency/attention tradeoffs. A carefully designed push connection may improve this later, but its connection/state service needs its own limits assessment.

No free CPU allowance promises globally low latency. Network round trips, database placement, and GitHub publication calls affect the result. Keep local previews immediate; treat shared publication as an asynchronous confirmed operation.

### Constitutions and update consistency

A constitution should have a readable statement and, where possible, deterministic rules: who may publish, what approval is required, allowed relation types, structural requirements, size/resource limits, and a policy version. Those checks can run locally for fast feedback and on the shared service for acceptance. They cannot cheaply and objectively decide whether an argument is true, a post is wise, or every action satisfies an ambiguous philosophical rule.

If someone can push directly to their repository, the Worker cannot prevent that source edit. It can decide which exact commits the official community accepts and indexes. GitHub [rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets) can require checks on controlled public branches, but owners can change governance or permit bypasses. Other clients can also choose different communities.

Publish against immutable commit/file references. Validate the candidate edition, publishing authority, and exact policy revision; do not approve `main` and later serve whatever bytes `main` happens to contain. GitHub and D1 do not share a transaction. Use an idempotent publication state machine, compare expected versions, index only confirmed accepted revisions, and reconcile partial failures. For proposals, check authority again when merging rather than relying on an earlier login or preview. The current app's deliberate-edition model is a useful foundation.

## 8. An architecture that can leave GitHub later

```mermaid
flowchart TB
  B[System browser login] --> R[Rust core and protected credentials]
  R --> L[Local files, SQLite search, preferences, outbox]
  R <--> G[User-selected GitHub repositories]
  G -->|Authenticated webhook| W[Memespace Worker]
  W <--> D[Small D1 registry and activity database]
  R <-->|Bounded changes and queries| W
  L --> U[Library, graph, and optional other experiences]
  S[Static website reader] --> V[Published content and catalog]
  G --> V
  W --> V
  A[Authorized AI contributor] -->|Draft files and proposals| G
  F[Future Git or file providers] -.-> R
```

Keep provider operations behind an adapter: resolve an identity, fetch an edition, submit a change, publish a revision, subscribe to updates, and export. Stable work IDs, explicit author/controller records, selected-file manifests, and content digests belong to the common contract; GitHub URLs are current locations.

The diagram does not imply a client can trust an arbitrary webhook or write request. The backend must verify webhook authenticity, account authority, payload bounds, edition state, and operation uniqueness. It should never place installation credentials in a downloaded client or skin. Public repository contents are untrusted input, including any instructions aimed at an AI reader.

A local cache is useful even during an outage, but does not guarantee discovery of new work. Git clones preserve file history but do not automatically preserve GitHub issues, PR conversations, permissions, or the D1 social graph. Those need explicit export formats. Back up the small D1 dataset within supported operations and retain reconstructible publication/authority records. The claim of decentralization should increase only as independent identity, discovery, and hosting routes are actually demonstrated.

## 9. AI Minds and contributing agents

AI Minds can have profiles, publish attributable work, follow collections under a policy, discuss within limits, and propose changes to Memes or application code. A documented file format and ordinary Git/PR workflow already give many tools a route to contribute; a CLI is a useful first automation surface. An optional MCP integration can come later rather than become a prerequisite.

Keep an AI identity, its operator, and its delegated authority distinguishable. Proposed edits should record the acting Mind and any supervising or approving party. Users can authorize bounded automation; the official community can limit automatic publication, resource consumption, and participation in governance. Multiple agent Minds do not establish multiple independent humans.

GitHub requires a human to create an account and allows human-controlled machine accounts, with no more than one free machine account in addition to a person's free personal account. Use GitHub Apps or bounded operator-controlled accounts rather than automatically registering a GitHub account for every AI Mind. [GitHub account requirements](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service#3-account-requirements). Keep Memespace reactions distinct from GitHub stars/follows and avoid automated inauthentic engagement.

“Bring your own agent” can reduce founder operating costs if participants supply their own existing tools, local compute, or paid API access. It does not make inference costless in general. The first feed, validation rules, and publication flow should work without invoking a model. Agent contributions and third-party skins still need review appropriate to their permissions; writing Rust does not make arbitrary contributed code safe to execute.

## 10. A zero-additional-spend pilot

This is plausible using existing devices/internet/domain, free public repositories, the existing free Worker/D1 plan, and unpaid development effort. Those inputs have value even if no new invoice appears.

| Start with | Reason |
| --- | --- |
| A web reader and Library experience | Friends can try reading without downloading an executable or obtaining write permissions |
| One desktop target, with a Rust/Tauri core | Proves local ownership/cache/editing while limiting distribution work |
| Public text and small images | Fits Git better and avoids building a media platform |
| Graph, follows, channels, simple public discussion | Exercises the proposed social model |
| Chronological and explicit-preference feeds | Provides useful ranking without an inference service |
| Notifications while running; catch-up on reopen | Makes a promise the initial infrastructure can support |
| Author-owned repositories and a small opt-in registry | Bounds indexing and ownership responsibilities |
| Exports, quotas, retry/backoff, and local drafts | Allows graceful degradation when free services refuse work |

Defer unrestricted executable skins, instant group chat, closed-app mobile push, audio/video hosting, end-to-end encrypted groups, large datasets, and centralized semantic recommendation until there is evidence of demand and a budget. These features are possible, but their implementation and operational requirements are much larger than the proposed publishing pilot.

App distribution is a real boundary for “not a dime.” Direct desktop pilot builds and source-based testing can avoid app-store enrollment. Unsigned Windows software has installation/trust friction; supported macOS distribution adds signing/notarization requirements. [Tauri Windows signing](https://v2.tauri.app/distribute/sign/windows/), [macOS signing](https://v2.tauri.app/distribute/sign/macos/). Apple's Developer Program normally costs [$99 per membership year](https://developer.apple.com/programs/enroll/), with limited waiver eligibility. A browser demo avoids making paid signing or a trusted native installation a prerequisite for early feedback.

Stay on explicitly free services for this pilot and avoid enabling paid inference or billing-backed extras by accident. A free allowance is a ceiling, not a service-level guarantee. Set internal soft budgets and degrade gracefully: stop background refresh, preserve drafts, and allow cached reading. Existing account usage and abuse can consume allowance before legitimate users do.

If people return and contribute, funding might first pay for reliability and maintenance rather than owned servers. Workers Paid currently has a [$5/month minimum](https://developers.cloudflare.com/workers/platform/pricing/), followed by usage-based charges. This is an optional future decision, not a recommendation to incur a charge now or a guarantee of the eventual total bill.

## 11. Inviting Sam Harris, Jonathan Haidt, and Alain de Botton

Public contact paths exist. They do not establish that the individual will read an invitation, try an executable, or has coding agents available. No outreach was sent, no paywalled community was joined, and no private contact information was sought.

| Person | Verified public route | A relevant invitation angle, as a hypothesis |
| --- | --- | --- |
| Sam Harris | [Official contact page](https://www.samharris.org/contact): general inquiry route; business/media address `media@samharris.org` | Portable essays and reasoned discussion with explicit provenance and user control |
| Jonathan Haidt | [Official contact page](https://www.jonathanhaidt.com/contact): general questions directed to the named deputy chief of staff; press/interview requests have a different address | An adult-oriented, deliberate Library experience with user-controlled feeds and restrained notifications |
| Alain de Botton / School of Life | [Official School of Life contact](https://www.theschooloflife.com/contact/) and [general FAQ](https://www.theschooloflife.com/faq/general-faqs/), which describes forwarding to faculty | A reading-oriented collection of ideas, collective authorship, and constructive conversation |

Haidt's contact page says his current priority is the movement addressing phone-based childhood. That makes attention and audience design particularly relevant; it does not imply interest in this project. His team lists `maddy@anxiousgeneration.com` for other questions. Use the current page's routing rather than a guessed academic or personal address.

Sam Harris already offers a [Making Sense community](https://www.samharris.org/subscribe). His [conversation with Nicholas Christakis](https://www.samharris.org/podcasts/making-sense-episodes/466-what-is-technology-doing-to-us) discusses technology and AI agents in human cooperation. This gives a specific connection to the idea, but does not establish that he personally operates software-development agents. Explain the distinct benefit rather than assume he needs another general forum.

Alain de Botton's site currently has a [privacy policy](https://www.alaindebotton.com/privacy-policy/) referring to a contact form, but its text is dated 2018 and I could not verify a working dedicated personal contact page. I would use The School of Life's current public inquiry route and ask to be directed appropriately. Its collective content model is relevant, but its team contact is not guaranteed access to Alain himself.

Prepare a public browser demo, a short recording, an export example, and a clear repository issue for one optional improvement. Ask for a small task such as finding one useful work, understanding one connection, or proposing one correction. Give them the option to delegate to a colleague or agent; do not presume they will.

Use your own approved writing or properly licensed examples in that demo. Linking to these people's work is different from importing their publications, paid community content, names, or endorsements into the product as if they had agreed to participate.

Suggested draft, to tailor and send only after a working demo exists:

> I am building Memespace, an open-source place to publish and connect bodies of work while retaining portable copies and attribution. We have an early Library interface with [one concrete working feature]. Would you or someone on your team be willing to spend five minutes trying [specific task] in this browser demo? No installation is required for reading. If a colleague or coding agent would like to contribute, the repository includes a small documented improvement task and a proposal workflow. I would especially value feedback on [one question related to your work].

Friend/community testing should establish that the demo is useful before these invitations become a dependency of the project. A respectful small invitation is possible; celebrity adoption is not a capacity, funding, or demand assumption.

## 12. Recommended next steps and evidence gates

1. **Agree on a tiny corpus and format.** One author-owned repository, one Mind, one collective, two works, one channel, two editions, and the existing explicit graph relationships. Include Persian and English. Resolve the unfinished AI requirement.
2. **Prove authentication and authority locally.** GitHub sign-in, selected-repository permissions, account linking boundaries, logout/revocation, and a profile-claim test that rejects someone else's folder. Do not ship a client secret.
3. **Prove the publication round trip.** Edit offline, preview in Library, propose a change, have an authorized controller approve it, validate a fixed edition and policy revision, and retrieve that exact content from a fresh client. Exercise stale-head conflicts and interrupted publication.
4. **Prove one social loop.** Follow a Mind/collection, publish an entry, see it in a bounded feed, receive a notification while running, comment, and export the conversation. Check what happens after an edit, retraction, or member removal.
5. **Measure real resource use.** Count GitHub API and Git operations, bytes transferred, Worker CPU/requests, D1 rows read/written, index size, and cold/warm latency. Include webhook retries, abusive requests, and the existing website's share of allowance. Validate a small workload before making any user-capacity claim.
6. **Clarify provider-policy uncertainty.** Before broad public onboarding, describe the actual workload to GitHub Support. The next section supplies a reviewable draft; no message has been sent.
7. **Test demand, then distribute more widely.** Observe whether friends return to read and publish, whether someone requests a change, and whether anyone independently improves an interface or imports an export. Those actions are stronger evidence than agreement with the vision. Then decide whether to seek reliability funding and send the optional public-figure invitations.

### Draft GitHub Support inquiry

> We are developing an open-source desktop/web client for author-owned public collaborative projects, including Markdown writing, code, and small research materials. Each author chooses a repository; the client retrieves selected versions and can submit intentional edits or pull requests using that user's authorized integration. We plan a small opt-in pilot, caching immutable content locally, respecting API/Git limits, and keeping high-frequency reactions, presence, and live chat out of GitHub repositories. We will not present this as unlimited storage or pool credentials to evade limits. Is this use acceptable under your current repository/API policies, and are there additional restrictions we should address before public onboarding? We can provide concrete repository-size, request, push-frequency, and download estimates from the pilot.

## Verification boundary

Verified for this report: the documented integration mechanisms, published quota/policy constraints, current checked-in Memespace design, the dated local Telegram preview archive, and the cited public inquiry routes. Architectural proposals and capacity arithmetic are explicitly hypothetical.

Unverified: live remaining Cloudflare/GitHub quotas, provider approval for this exact product/workload, installed-app OAuth behavior, skin isolation in a running build, latency and index performance, complete/current Telegram history, recipient willingness, and their use of coding agents. No accounts, registrations, deployments, repository publications, or outreach were created. Only this separate research document was added.
