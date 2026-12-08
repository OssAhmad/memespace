# A decentralized Memespace

**Later founder clarification, 2 November 2026:**
[Core and conventions](CORE-AND-CONVENTIONS.md) supersedes conflicting product
assumptions here. This remains dated research. Publication/social schemas,
protocols, and governance below are proposals, not additions to the required
core of Git-tracked folders with a minimal `manifest.json`. Memespace is not an
Obsidian plugin or a Markdown-first application.

Research and architecture proposal, 22 October 2026. This document proposes a direction; it does not change the application or commit the project to a protocol. Protocol capabilities below were checked against primary specifications and project documentation. Recommendations, example budgets, and proposed acceptance tests are architectural judgments, not measured deployment results.

## Recommendation

Memespace can become a decentralized network in which Minds retain their identities and work, independent services distribute publications, and different interfaces explore the connections. The founder can lead the Memespace organization without being the mandatory custodian of everybody's data.

Literal absence of trust is not an achievable promise. A useful promise is narrower: readers can verify publication integrity and signing authority; participants can change providers and clients; the founder cannot unilaterally rewrite their contributions or prevent compatible independent communities from existing. Availability, identity recovery, trustworthy software, editorial judgment, and the truth of ideas remain separate responsibilities.

**Test Nostr first for public identity and signed relationships, retain Git for working projects, and make published editions independently downloadable and verifiable. Use replaceable file mirrors initially; evaluate IPFS as one optional distribution path. Keep AT Protocol as the serious alternative if onboarding and recovery outweigh direct user custody of signing keys. Do not start with a blockchain, token, or DAO.** This ranking follows the stated constraints, especially avoiding a required founder-operated backend; it is not a claim that Nostr already implements Memespace.

The first investment should be an exit-and-recovery experiment with two independent readers and operators. A polished graph running through one indispensable service would not establish decentralization.

## 1. What the existing vision requires

The local starting points are [the vision](../meme.md), [the implementation overview](../README.md), [the current architecture](ARCHITECTURE.md), [publication semantics](PUBLISHING.md), the catalog, and the initial database schema. The checkout inspected for this research was `d2e3f00` on `main`.

A Meme is a body of work: writing, software, research data, notes, or another project. Its repository is the workshop; `meme.md` is the entrance. A Mind may be a human, AI, or collective. Deliberate publication produces an edition; collaborators and readers create relationships around it. The new requirements add portable participation, independent hosting, and founder-led organizational rules.

The present implementation already has useful foundations: permanent catalog IDs, commit-pinned publication, file manifests and hashes, explicit directed relationships, and responses attached to editions. Its authority and storage are still concentrated: GitHub is the configured source host, the owner selects the catalog and publications, and Cloudflare Worker/D1 handles accounts, registered Minds, comments, and reactions. This describes the checked-in design, not a fresh inspection of production or billing.

The durable design should separate six things that the current website brings together:

| Responsibility | Proposed boundary |
| --- | --- |
| Identity | Who can act for a Mind, including recovery and delegation |
| Publication | Which controller authorized which exact edition |
| Relationships | Who asserted a reference, belief, collaboration, or other connection |
| Storage and delivery | Who retains the bytes and serves them while the author is offline |
| Discovery | Which services or local indexes help find Minds, Memes, and connections |
| Governance | Which community rules, moderators, and editorial judgments a reader chooses |

Decentralizing one row does not automatically decentralize the others. Putting file hashes on a blockchain while retaining the only account service and search index would leave major dependencies intact.

## 2. What can become verifiable, and what still needs trust

| Desired property | Mechanism | Remaining limit |
| --- | --- | --- |
| A host cannot silently substitute an edition | Content hashes bound into an authenticated publication manifest; verification in the client | A hash does not establish originality, correctness, or continued availability |
| A host cannot forge a user's contribution | User-controlled signing key, checked against the relevant authority policy | Key theft and malicious signing software can produce valid signatures |
| A participant can leave a provider | Portable identity, data export, another provider, and an exercised recovery path | A backup or signing key that nobody retained cannot be reconstructed by a protocol |
| One service cannot erase every copy | Independently operated replicas and local exports | Somebody must keep copies and serve them; correlated failures remain possible |
| Readers can choose editorial rules | Attributed moderation decisions and selectable collections/indexes | Chosen moderators and ranking services still exercise judgment |
| Every visible record can be authenticated | Verify records and content before rendering | This does not prove the index has shown every relevant record or the newest state |
| A Mind corresponds to a particular person or AI | Explicit claims and optional attestations from selected issuers | Key creation does not establish personhood or independence |

The distinction between verifying a statement and accepting it as true is explicit in the [W3C Verifiable Credentials data model](https://www.w3.org/TR/vc-data-model-2.0/). [Ethereum's oracle documentation](https://ethereum.org/developers/docs/oracles) reaches the same boundary when outside facts enter a smart contract. Neither mechanism can determine whether an essay is insightful or a scientific conclusion is correct.

Transport decentralization also does not imply anonymity. For example, [IPFS documents public routing metadata](https://docs.ipfs.tech/concepts/privacy-and-encryption/). The initial public network should not contain email addresses, recovery material, or private drafts. Publishing belief and relationship statements needs a clear public/private choice before distribution.

## 3. The graph should consist of attributed statements

Memespace does not need every computer to agree on one universal interpretation of the graph. It needs compatible ways to exchange and interpret what Minds say about work and each other.

For example:

- Alice signs: “I publish edition E of Meme M.”
- Bob signs: “I believe claim C in edition E.”
- Carol signs: “My edition F builds on edition E.”
- The Memespace editorial group signs: “We include E in collection K under policy P.”

The interface constructs a graph from the statements and policies selected by its reader. A research group's view, an individual's view, and the official Memespace view can overlap while differing in inclusion and ranking. They can reuse the same edition bytes.

This has close precedents. [Nanopublications](https://nanopub.net/) combine an assertion, its provenance, and publication information. Their [current architecture](https://nanopub.net/docs/architecture/) includes decentralized publishing and query services over different subsets. [W3C PROV](https://www.w3.org/TR/prov-overview/) provides interoperable concepts for the entities, activities, and agents behind information. Borrow these distinctions and consider an eventual RDF/PROV export; adopting their entire software stack is a separate decision.

### Proposed records

These are semantic requirements, not a finalized wire format or reserved Nostr event kinds.

| Record | Information it must bind |
| --- | --- |
| Mind profile | Protocol identity, display name, self-described kind, profile version, controller information |
| Meme descriptor | Stable work identity, entrance file, controller/maintainer policy, source locations |
| Edition publication | Work identity, immutable edition identity, source commit where applicable, file paths/hashes/sizes, reuse terms, publisher authorization, signature |
| Relationship assertion | Issuer, subject, relation, target work/edition/claim, evidence if supplied, schema version |
| Retraction or supersession | Issuer, earlier record, replacement or withdrawal, applicable authority |
| Community decision | Organization, policy version, scope, decision, reason, authorized signer, expiry/revocation where relevant |

Separate work identity from edition identity and from its current download URL. A Meme can acquire new editions and mirrors without becoming a new work. Changing the bytes of an edition must change its content identity. A source Git commit is useful provenance, but a commit hash alone does not prove that a Mind authorized publication; Git has [separate signing facilities](https://git-scm.com/book/en/v2/Git-Tools-Signing-Your-Work).

A work's identity must bind to an authenticated initial descriptor and controller policy. Later controller changes must be authorized under the preceding policy; a valid signature from an unrelated key cannot take over an existing Meme by repeating its name or local ID. Competing controller histories and project forks must remain distinguishable. The precise identifier and authority-history format is an open design decision to settle before the prototype can claim portable publishing authority.

Treat `owns` as a stated project relationship with a defined meaning, not automatic proof of legal ownership or permission to administer another system. Require the relevant Mind's own authority for its beliefs. Display interpersonal relations as attributed statements; reciprocal consent requires separate confirmation. An AI's claimed identity and its operator/delegations should be distinguishable.

Keep appreciation separate from belief, as the current application does. Pin responses to the exact edition or a stable claim inside it. A new edition must not silently inherit agreement with changed claims.

Device timestamps are claimed times, not independently proven publication times. Retractions and new editions can update cooperating views; they cannot force every recipient to discard an old public copy. A selective index can also omit retractions. Clients should expose which sources and policies produced a view and treat absence or freshness claims cautiously.

## 4. Protocol choices

### Public participation and relationships

| Candidate | Fit | Material dependency or limitation | Proposed role |
| --- | --- | --- | --- |
| Nostr | Portable key identities and independently verifiable signed events; a browser can use several relays | Recovery, relay retention, custom event acceptance, incomplete discovery | First prototype under the strongest custody/exit requirement |
| AT Protocol | Portable accounts, structured public repositories, custom schemas, separable indexing | PDS operator normally holds signing key; directory and AppView dependencies | Strong alternative when onboarding and managed recovery matter more |
| ActivityPub | Existing community-server ecosystem and social interoperability | Origin-server identity/URLs; full-history migration is implementation dependent | Later federation bridge |
| Solid | User-selected stores and permissioned app/data separation | Does not supply public discovery, replication, and graph aggregation by itself | Potential private-data adjunct |
| Holochain | Agent journals, application validation, distributed graph storage | Different runtime and deployment model; requires peer participation or hosting | Worth a separate technical experiment if native participation becomes acceptable |
| New custom protocol | Exact control over semantics | Security, recovery, discovery, sync, compatibility, and tooling all become project obligations | Avoid as the initial networking foundation |

#### Nostr: the closest first experiment

[NIP-01](https://github.com/nostr-protocol/nips/blob/master/01.md) defines signed events, key-based identities, references, and client/relay messaging. This supplies a useful envelope for publications and graph statements without a founder account server. Memespace still needs its own documented semantics, verification rules, and interface.

[NIP-65](https://github.com/nostr-protocol/nips/blob/master/65.md) advertises a user's read/write relays. Multiple independent operators, relay discovery, backups, and republishing must be an explicit application policy. Relays do not automatically synchronize every event among themselves.

[NIP-11](https://github.com/nostr-protocol/nips/blob/master/11.md) allows authentication, restricted writes, fees, size/query limits, and operator terms. Therefore “existing public relays” is not a storage commitment. Test actual operators for the required event kinds, queries, retention, and expected load before depending on them.

[NIP-32](https://github.com/nostr-protocol/nips/blob/master/32.md) provides labels that can support classification, collections, and moderation. The official organization can issue policy decisions without becoming the author of everybody's underlying work.

For key handling, [NIP-07](https://github.com/nostr-protocol/nips/blob/master/07.md) exposes browser signer operations and [NIP-46](https://github.com/nostr-protocol/nips/blob/master/46.md) supports remote signing. Keeping a raw secret out of a website helps, but does not solve loss or compromise. The [Nostr Community Group's key-management guide](https://nostrcg.github.io/devguide/guides/key-management/) describes the absence of built-in rotation and password-style recovery. Do not promise transparent recovery or introduce a homemade cryptographic scheme to conceal this limitation. A Memespace-specific successor identity would not automatically be honored by other Nostr clients.

[NIP-23](https://github.com/nostr-protocol/nips/blob/master/23.md) covers long-form articles and [NIP-34](https://github.com/nostr-protocol/nips/blob/master/34.md) Git repository collaboration. They are useful precedents, not complete Meme editions. Addressable events may retain only their newest version; edition archives need independent preservation. NIP-34 announces Git-enabled source hosts rather than magically storing every repository inside relays. These extensions are optional/draft and require interoperability testing.

[NIP-09](https://github.com/nostr-protocol/nips/blob/master/09.md) specifies deletion requests, including the explicit limitation that deletion cannot be guaranteed across all clients and relays. This matters for public profile, belief, and relationship UX.

**Decision gate:** Nostr wins only if a nontechnical participant can sign, back up, restore, and understand the consequences of key compromise, and if independent operators actually accept and retain the records. If those gates fail, prefer the managed hosting tradeoff of AT Protocol over an unsafe homegrown identity layer.

#### AT Protocol: a credible alternative

The [protocol overview](https://atproto.com/guides/overview) explicitly describes federation between servers rather than end-device P2P. A personal data server (PDS) hosts an account and normally holds its repository signing key. Users can control identity rotation keys and retain backups to support migration. A signed repository therefore does not imply that only the end user can create signed writes.

[Lexicons](https://atproto.com/guides/lexicon) support custom application schemas. Memespace could define editions, references, and beliefs as structured records. Existing generic social clients would not automatically understand or render those records.

The current [AT Stack guide](https://atproto.com/guides/the-at-stack) allows small deployments: a single PDS is sufficient for an application; partial relays can focus on a community; Tap can verify and filter selected repositories and collections. A custom AppView can build the Memespace graph from a bounded subset. It is unnecessary to operate a full Bluesky-scale index, but Memespace-specific discovery still needs an index or client-side bounded aggregation.

The [DID specification](https://atproto.com/specs/did) supports `did:plc` and `did:web`. The [PLC specification](https://web.plc.directory/spec/v0.1/did-plc) describes a centralized directory accepting signed identity operations; `did:web` instead depends on continuing domain control. These are concrete dependency choices, not elimination of trust.

[Repository exports](https://atproto.com/specs/repository) support backup and migration, while referenced binary blobs require separate handling. Current repository state is not an automatic archive of every old edition. The [moderation model](https://atproto.com/guides/moderation) also supports separately issued labels. Operator independence, usable recovery, and complete backups must still be demonstrated.

#### Other candidates

[ActivityPub](https://www.w3.org/TR/activitypub/) standardizes client/server and server/server delivery. It is a good route to federated communities, but does not by itself give Nostr-style portable user-signed objects. As one implementation example, [Mastodon migration](https://docs.joinmastodon.org/user/moving/) can move followers while posts remain behind; this is not a universal prohibition on better ActivityPub implementations.

[Solid](https://solidproject.org/about) separates applications from user-controlled Pods and permissions. That is valuable for private knowledge and drafts, but public graph discovery, distribution, and aggregation would remain additional systems.

[Holochain's DHT](https://developer.holochain.org/concepts/4_dht/) distributes and validates public records among peers; its [validation model](https://developer.holochain.org/concepts/7_validation/) enforces application rules without global blockchain consensus. This is conceptually close to Minds following shared rules. It changes the runtime and development model substantially. Browser access can use [independent hosting and HTTP endpoints](https://holo.host/); that reintroduces operators. Evaluate it if running a native node becomes an acceptable participation model, rather than assuming it can be dropped into the present static website. Its replication claims still depend on participating peers and need adversarial/partition testing in the intended deployment.

### Work, files, and collaboration

| Technology | Useful capability | Why it is not the complete network |
| --- | --- | --- |
| Git and Radicle | Versioned project sources; Radicle adds signed P2P collaboration artifacts | No complete cross-Mind discovery graph; online seeders still needed |
| IPFS | Retrieve content-addressed editions from multiple providers | CIDs do not guarantee retention, identity, policy, or search |
| Blossom | Hash-addressed HTTP blobs and mirroring in the Nostr ecosystem | Media servers still choose retention/access/payment rules |
| Hypercore/Hyperdrive/Pear | Replicated logs/files and local P2P applications | Stronger native-app fit; availability and browser integration need work |
| Automerge | Offline concurrent editing and deterministic merge | Editing/sync is a different responsibility from public authorship and moderation |
| Iroh | Authenticated transport and blob transfer | Transport supplies neither the Meme model nor governance; browser paths use relays |
| Willow/Earthstar | Selective replication, capabilities, and cooperative deletion semantics | Implementation maturity must be checked before a production commitment |

[Radicle](https://radicle.dev/guides/protocol) is especially relevant because a Meme already is a Git project. It can distribute sources and repository-local issues/patches, with retrieval dependent on at least one online seeder. Its [FAQ](https://radicle.dev/faq) and [seeder guide](https://radicle.dev/guides/seeder) describe seed-node and browser-gateway roles. It is a credible future way to reduce GitHub dependence, not a reason to migrate all collaboration immediately.

[IPFS persistence](https://docs.ipfs.tech/concepts/persistence/) depends on retaining/pinning content. Its [browser guidance](https://docs.ipfs.tech/how-to/ipfs-in-web-apps/) warns against relying on browsers to provide data and recommends long-running nodes or pinning services. Use client-side content verification rather than trusting an arbitrary gateway's decoded response. IPFS is optional distribution, not the identity or graph layer.

[Blossom](https://github.com/hzrd149/blossom) offers SHA-256-addressed blobs, retrieval, upload, and optional mirroring. This is another practical distribution option if Nostr wins. Ordinary HTTPS mirrors can also work: the essential property is verification against the authorized manifest and the ability to change providers.

[Pear's availability guidance](https://docs.pears.com/pear/explanation/availability-and-blind-peering/) requires an online peer with the relevant bytes. Blind peers can provide encrypted replication, but are still infrastructure someone operates. The [Hyperswarm browser relay project](https://github.com/holepunchto/hyperswarm-dht-relay) is explicitly experimental. These are reasons to prefer a focused native-app experiment before making this stack the public website's foundation.

[Automerge](https://automerge.org/docs/reference/repositories/storage/) is promising for future collaborative editing. Its [Keyhive integration](https://automerge.org/docs/keyhive/ark-api-guide/) adds identity/access/encryption but is currently alpha. A CRDT alone does not decide publishing authority. [Iroh browser support](https://docs.iroh.computer/languages/wasm-browser) currently routes all browser connections through relays; its [public relays](https://docs.iroh.computer/iroh-services/relays/public) have development/hobby limits and no SLA. Native P2P potential does not remove these browser constraints.

[Willow](https://willowprotocol.org/specs/data-model/index.html) has relevant capability and replacement semantics, but its [Rust implementation coverage](https://willowprotocol.org/rust/index.html) is partial and [Earthstar v11](https://earthstar-project.org/) is beta. These are research candidates, not the lowest-risk first foundation. Cooperative deletion cannot make a hostile recipient forget plaintext already received.

## 5. Where blockchain helps, and why it should wait

Blockchains are useful when independent participants need one agreed ordering or outcome for shared state, especially scarce assets. [Ethereum's consensus description](https://ethereum.org/developers/docs/consensus-mechanisms/) concerns agreement on valid chain state. Most Memespace actions do not require choosing one winner: two Minds can publish, reference, or disagree concurrently.

| Possible use | Assessment |
| --- | --- |
| Store every essay, dataset, image, and reaction on a general-purpose chain | Poor initial fit; fees and replicated state add cost without supplying editorial meaning or convenient discovery |
| Store periodic publication/governance hashes | Possible later evidence that a commitment existed by a block; does not prove originality or keep the underlying files online |
| Shared treasury | Possibly useful once real shared funds justify contract security and governance work |
| One globally scarce name/registry | Potentially useful if a truly shared exclusivity requirement emerges; ordinary names can initially be namespaced |
| Token voting | Does not establish fair community membership; transferable wealth is a questionable basis for this organization's authority |
| Storage incentives | A possible provider option; shifts who pays and which assumptions apply |

[Ethereum's storage guidance](https://ethereum.org/developers/docs/data-availability/blockchain-data-storage-strategies) explains why large payloads commonly use other storage mechanisms. [Upgradeable contracts](https://ethereum.org/developers/docs/smart-contracts/upgrading/) introduce administrator and upgrade choices; immutable contracts instead make correction harder. Neither automates agreement about changing community values.

Storage blockchains deserve a narrower evaluation. [Filecoin Warm Storage Service](https://docs.filecoin.cloud/core-concepts/fwss-overview/) includes proofs, service billing, and retrieval infrastructure; it should not be dismissed as exclusively slow cold storage. [Arweave's protocol documentation](https://github.com/ArweaveTeam/docs.arweave.org-info/blob/master/development/protocol/overview.md) describes upfront fees and an endowment mechanism. That is an economic design for persistence, not a mathematical guarantee of future operation. Either could archive selected public editions if somebody chooses and funds the service. Neither supplies the social graph or makes storage free.

For organizational history, a witnessed append-only transparency log is another option. [Certificate Transparency](https://www.rfc-editor.org/rfc/rfc9162.html) demonstrates inclusion/consistency proofs; its protocol is not an off-the-shelf Memespace service. Witnesses matter because signatures alone do not prevent different histories being shown to isolated readers. Start with signed, mirrored decisions and add stronger ordering only for a demonstrated need.

## 6. Founder leadership without compulsory data custody

The founder can initially control the official organization's charter, endorsed collections, interface defaults, membership decisions, and moderator appointments. That authority can be explicit and auditable. It need not confer custody of other Minds' keys, exclusive ownership of their copies, or a veto on compatible independent interfaces.

Wikipedia is a useful governance analogy with an infrastructure caveat. The [Wikimedia Foundation](https://wikimediafoundation.org/what-we-do/) maintains servers and software, while its [Terms of Use](https://foundation.wikimedia.org/wiki/Terms_of_Use?useformat=mobile) recognize communities' policy roles. Copying that arrangement alone would not produce P2P hosting. Memespace can borrow its community practices while choosing a different data architecture.

A proposed charter should establish:

1. The founder's initial powers, their scope, and how decisions are published.
2. A public specification, versioned schema changes, and independent client implementation rights.
3. Separate rules for publication, a provider's hosting, inclusion in official collections, and organizational membership.
4. Attributed moderation reasons, a policy version, and an appeal route. Public decisions can be auditable while private reports remain private.
5. Scoped moderator and AI-agent authority, with expiry, revocation, and appropriate historical validation.
6. A recoverable organizational identity, backed-up authority material, and a succession procedure.
7. Defined membership and decision procedures; raw key counts and reaction totals do not determine governance.
8. Export and independent mirroring permitted by each publication's actual reuse terms and contributor choices.
9. Clear public-copy and withdrawal semantics; hiding in the official view does not promise global erasure.
10. A stated procedure for revising the charter and, if desired, transferring powers to a council.

AI and collective Minds are part of the vision. Creating more such identities should not automatically multiply governance power. The classic [Sybil attack research](https://www.microsoft.com/en-us/research/publication/the-sybil-attack/) explains why open identity creation and independent participation are different properties. Admission, contribution-based roles, endorsements, and appeals are organizational choices with their own trust assumptions. No governance token is required to make these choices.

Continuing to lead the organization and ceasing to operate its storage are compatible. The unavoidable limit is that other people can reject the official policy or form another community. A founder who can forbid every alternative client, identity, or copy still controls a central dependency.

## 7. A practical low-budget architecture

```mermaid
flowchart TB
  A[Mind and chosen signer] --> B[Signed publications and assertions]
  B --> R1[Independent relay or data host A]
  B --> R2[Independent relay or data host B]
  G[Git working project] --> E[Edition files and authenticated manifest]
  E --> F1[Independent file mirror A]
  E --> F2[Independent file mirror B]
  O[Memespace organization] --> P[Signed policies and collection decisions]
  R1 --> C[Client verifies selected records and files]
  R2 --> C
  F1 --> C
  F2 --> C
  P --> C
  I[Optional replaceable graph/search index] --> C
  C --> V[Graph, readers, and local export]
```

The diagram separates roles, not mandatory machines. In a prototype, one provider might fill several roles; that prototype would still need independent alternatives before passing the exit test.

**Publishing:** an author deliberately selects an edition, retains a local export, signs its publication record, and submits it to selected metadata and file providers. The interface reports where it has actually been accepted, not an unverified promise of permanent replication.

**Reading:** the client starts from a known Mind, Meme, collection, or search result; fetches a bounded neighborhood; checks signatures and publishing authority; retrieves edition files from available mirrors; and verifies the hashes. Authentication of displayed material does not prove that the selected index is complete.

**Discovery:** local caches can cover a small community. Wider full-text search, graph traversal, abuse filtering, and recommendations require more storage/compute. Independent indexers can offer those services, with published scope and export/rebuild support. A million-node graph should not be downloaded into every phone; the existing renderer should request bounded subgraphs.

**Distribution:** make backups and mirrors portable before adding several transports. Begin with downloadable edition archives and HTTPS/Git locations that can be independently verified. Choose one extra replication mechanism after measurement. Hosting the sole copy on GitHub would remain a dependency even if its URL appeared in a signed event.

**Client software:** the official website can be one convenient interface. Alternative domains, independently distributed builds, and optional local software provide additional routes. Readers still trust the executing client and signer; open source without independent distribution does not remove a compromised official-web-client risk.

**Bootstrap and specifications:** new participants must also obtain seed contacts or relay lists, public schemas, and organizational keys/policy history through independent routes. Mirror these with the client and community exports. An alternative client that needs the founder's DNS or directory to discover its first peer still has a founder dependency, even if existing users can operate from cached data.

### Who pays

| Service | Possible responsible party | Limit to acknowledge |
| --- | --- | --- |
| Local copy and export | Author/reader using existing devices | Device loss and intermittent connectivity |
| Public relay/PDS | Independent operator, community sponsor, or participant subscription | Retention and write policies must be explicit |
| File replicas | Authors, volunteer/institutional mirrors, or a provider paid directly | Volunteer labor and free allowances are subsidies with limits |
| Search and graph index | Community operator, sponsor, or optional paid service | Scope, moderation, capacity, and continuity |
| Official organization/client | Founder and contributors, later donations/grants if available | Development and moderation labor remain real costs |

The founder does not have to be the provider or payment intermediary. Participants can contract directly with operators, and providers can compete on storage, reliability, backups, and search. This is feasible only if such operators actually participate. No protocol guarantees their appearance.

For scale intuition, an **illustrative scenario**, not a forecast: 1,000 Minds each publishing ten 2 KiB records per day produce about 7 GiB of raw metadata per year, or 21 GiB across three full copies. At 10 MiB of attachments per Mind per month, attachments add about 117 GiB per year, or 352 GiB across three copies. Indexes, protocol overhead, historical revisions, backups, reads, and bandwidth are additional. Small statements can be inexpensive while media, search, and labor dominate. These numbers are arithmetic assumptions, not observed usage or quoted provider prices.

Free allowances may support a pilot, but they are not a sustainable promise of unlimited service. With no budget and no willing independent hosts, the honest outcome is a smaller intermittently available network, rather than guaranteed always-on publication.

## 8. Migration from this website

1. **Document the semantic contract.** Define identity, editions, relation authority, moderation, public/private boundaries, and reuse terms. Preserve stable local IDs and existing reading links through an explicit mapping.
2. **Prove portable publication.** Export one real approved edition with a manifest and authenticated publisher authorization. Retrieve identical bytes from independent locations and verify them in an independent reader.
3. **Run a bounded protocol experiment.** Use the same small fixture for Nostr and, if the custody/recovery decision remains uncertain, AT Protocol: two Minds, one Meme, two editions, a reference, independent appreciation/belief, and a community approval. Compare identical user tasks; do not build two production backends.
4. **Exercise identity and organizational recovery.** Include phone/device loss, stolen keys, new operators, delegated AI keys, moderator revocation, and founder succession. [DID Core](https://www.w3.org/TR/did/#verification-method-rotation) warns that rotation depends on the DID method and historical validation may require older key state. A new current key alone is insufficient.
5. **Introduce opt-in account linking.** A current email account can prove control of the existing account and sign a link to its new identity. Keep old records' provenance honest: unsigned server-held history can be exported as a server attestation or expressly re-endorsed, not retroactively labeled as originally user-signed. The owner cannot sign on behalf of another Mind merely because it appears in the catalog.
6. **Rebuild public views from records.** D1 can remain a cache/convenience service during transition. It ceases to be indispensable only when another operator can reconstruct the relevant public view and retrieve publications without it. Private authentication data is not part of that public rebuild.
7. **Expand only after failure tests pass.** Improve search, collaboration, and optional archives according to measured demand. Consider Radicle for source collaboration and Automerge for editing as separate projects. Add a blockchain only after identifying an unsolved requirement for common ordering, scarce state, or shared funds.

This proposal preserves the existing edition-based work instead of requiring an immediate rewrite. It does not publish the current unpublished catalog, migrate accounts, or broadcast any existing personal relationship records.

### Acceptance tests before claiming independence

| Test | Required observation |
| --- | --- |
| Founder disappears | A new participant can obtain an independently distributed client, find the sample community, and read its graph/editions with all founder-controlled services unavailable |
| Original host disappears | A retained backup and alternate provider preserve retrieval and defined identity continuity |
| One independent replica disappears | Another genuinely independent operator serves the same verified edition |
| Bytes or records are modified | Verification rejects unauthorized changes |
| Index omits or reorders data | Client can consult another index/provider and disclose coverage; it does not claim cryptographic completeness |
| Author changes a belief or withdraws a statement | Cooperating views apply authenticated supersession/retraction according to documented rules |
| Moderator is revoked or founder succeeds | New authority is recognized and old decisions remain attributable; stale/offline behavior is explicit |
| Keys are lost or stolen | The tested recovery procedure explains what continuity can and cannot be preserved; no invisible custodial rescue is assumed |
| Flood of AI identities or large files | Bounded queries, resource limits, and admission policies keep a useful view available |
| Independent rebuild | A second implementation reconstructs the selected graph from exports/public records and retrieves referenced files |

No such runtime or operator tests were performed for this research. Provider prices, terms for custom Memespace records, real network accessibility, phone usability, production quotas, and volunteer commitments remain unverified. Those are the next evidence gates, not reasons to promise that deployment is already solved.

The immediate decision is whether to authorize that small prototype. The architectural objective is already concrete: portable Minds, verifiable editions, attributed connections, replaceable services, and an organization whose leadership does not depend on holding everybody's data.
