# Memespace: core and conventions

Founder clarification, **2 November 2026**. This records product intent for the
future application, not an implemented format or a request to restart development.
It supersedes conflicting assumptions in the October research and roadmap.

## The core is deliberately small

**Memespace is an application that lets Minds interact with Git-tracked folders.**
Each participating folder contains a **`manifest.json`** that identifies what the
folder represents: a Meme or a Mind, including human and AI Minds. The manifest's
requirements must remain very barebone. Its exact field names, values, and type
hierarchy have not been finalized; do not invent a required schema in the name
of implementing this note.

The founder's emphasis is: **"THAT'S IT!!!"** Do not expand that description into
a mandatory social-media ontology, publishing workflow, or list of services.

Two explicit decisions:

- **No Memespace as an Obsidian plugin.** Build an application in its own right.
- **No Memespace as a Markdown-first app.** Markdown may be one content format;
  a participating folder does not have to be a Markdown document or have a
  Markdown entrance file.

Files represent the work and participants that Minds care about. They can contain
writing, software, media, data, or other material. The application should make
interacting with those folders as straightforward as possible without prescribing
their whole internal organization or meaning.

This is a deliberately limited requirement, not an invitation to silently add
required titles, descriptions, author lists, edition records,
social records, policy files, or provider-specific account fields. Additional
manifest requirements need a concrete justification and an explicit design
decision; they are not approved merely because a first-party skin wants them.

## Git ships inside the application

**Further founder clarification, 2 November 2026:** users must not need to
install Git separately. Memespace should ship its Git implementation as part of
the app and perform repository operations within folders the user grants it
access to. Embedding a library is an acceptable way to achieve this; copying
Git's source directly into the application is a possibility, not a requirement.

The founder prefers including only the functionality needed by Memespace and
avoiding unnecessary size or complexity. The selected engine and exact build
features remain undecided. Keep ordinary Git repository compatibility; the
request is not for a proprietary replacement format or a system-wide Git install.

**Explicit interoperability clarification:** the same `.git` repository must be
usable with ordinary Git, GitHub Desktop, other compatible clients, and normal
Git remotes including GitHub. A separate Git installation is optional for people
who want those tools; Memespace must not require it or prevent its use. No
Memespace-only history format, app-created-commit requirement, or conversion step
is intended. Changes made with other clients must be recognized on refresh.
Folder grants restrict what Memespace accesses; they do not restrict the user's
other programs. Reducing the embedded feature set must not break this compatibility.

The app must enforce folder grants. A Git library does not become a filesystem
sandbox merely because it is embedded. Skins and fallback HTML must use the
app's mediated access rather than receive arbitrary filesystem/Git execution.
These are implementation boundaries, not additional social metadata requirements.

See [Embedded Git](EMBEDDED-GIT.md) for researched options, licensing, and a
proposed validation experiment. No embedded engine has been implemented here.

## Default HTML fallback and access across skins

**Further founder clarification, 2 November 2026:** when a folder is opened and
the current skin does not support its contents/conventions, the app defaults to
displaying **`meme.html`** for a Meme or **`mind.html`** for a Mind, including human
and AI Minds. This replaces the earlier suggestion that an unsupported folder
would only receive a generic file view.

The fallback is intended to give access within the current experience rather
than requiring another skin just to open the folder. Library-specific and
Casino-specific renderers may differ; Memespace should not become inaccessible
islands of Memes belonging exclusively to particular skins.

The founder is considering **requiring the appropriate HTML file to exist** as
a small common interoperability requirement. That obligation is not yet decided.
The default filename/behavior is confirmed; mandatory file presence, behavior
when it is missing, and any JavaScript/action permissions are separate questions.
Do not silently make every manifest declare a renderer, social schema, or backend.

The founder also sees independent Git support in each folder as a useful common
foundation. It supplies common versioning operations, but does not by itself
make different internal formats or social actions mutually understandable. The
exact Git layout and validation are not specified by this clarification.

See [the cross-skin interoperability proposal](CROSS-SKIN-INTEROPERABILITY.md)
for a possible implementation and its limits. The proposal distinguishes
confirmed intent from recommendations; it does not implement the future app.

## Simplicity and hassle

Low hassle matters. The founder nevertheless prefers **higher hassle with a
simple design over lower hassle with a complicated design** when those are the
real alternatives. Convenience alone is not sufficient justification for making
the core bigger.

That preference does not demand an unpleasant interface. It asks us to avoid
hiding a large mandatory framework behind an apparently easy first-run flow.

## Skins are complete experiences

A skin governs the UX: what appears, which tabs exist, navigation, interaction,
discovery, and interpretation of content. A skin is much more than a visual theme.

For example, a skin can decide whether its For You tab shows Minds, Memes, both,
or something else; which sources it considers; how it ranks them; and whether
there is a For You tab at all. None of those choices defines all of Memespace.

The founder's own skin is **Library**, envisioned as a blend of Wikipedia,
Telegram, and Obsidian. These are design influences, not a dependency on Obsidian
or a commitment to its file format. Library is one skin. Minds must be free to
develop other skins, adopt different conventions, and change their experiences.

The separately stated 0.0.1 ambition includes at least three fully developed
skins and broad desktop/mobile availability, with Rust preferred. That is a
product ambition; it does not justify adding each skin's semantics to the folder
contract. No new schedule, implementation, or framework choice is established here.

## Conventions are powerful, but voluntary

Conventions may account for almost everything people see and do in the app.
Setting good defaults is therefore extremely important. Being influential,
popular, useful, or first-party does not turn a convention into a core rule.

| Choice | Where it belongs |
| --- | --- |
| A skin's tabs, navigation, and reading or discussion experience | That skin's conventions |
| What a like means, whether it is a heart, and how it is represented | An adopted social/UI convention |
| A For You algorithm, its inputs, and the objects it ranks | A chosen skin or ranking convention |
| Whether a channel is an ordered collection of other Memes | One possible channel convention |
| Whether a discussion has posts, replies, threads, or another structure | The conventions used by that experience |
| Whether likes are stored in a database or a `likes.HTML` file | A convention's implementation choice, not a universal format |
| Constitutions, federations, and community rules | Voluntarily adopted governance conventions; not automatically required for a folder to participate |

These examples do not require implementing every option. The `likes.HTML` example
expresses freedom of representation; it is not a requirement to execute arbitrary
HTML or scripts. An app need not understand a skin's unknown internal format to
recognize the underlying folder and open its default `meme.html` or `mind.html`.
Full semantic interoperability depends on which conventions the participating
Minds and skins choose to share, or which portable interactions they provide.
That limit must not become an excuse to require switching skins for basic access.

Conventions can make precise commitments for those who adopt them. For example,
Library may define a channel format so Library clients can exchange channels.
Another skin is not required to adopt that definition. A participant's choice
of a community or convention can carry obligations within that scope without
making those obligations universal laws of Memespace.

## Correction to the channel proposal

Earlier assistant explanations described a channel as an ordered collection of
posts/Memes and recommended particular live-event, database, and archive designs.
Those are possible implementations for Library or another interested skin.
**They are not the definition of a channel in the Memespace core.**

Library will need a way to present chats and channels. Describe its chosen
behavior explicitly as **Library's convention**, open to criticism, improvement,
or replacement. Do not tell every other skin that it must model conversations
in that same way.

## The organization and participation

The founder wants to provide infrastructure, keep participation fair, and propose
good conventions. The founder hopes Minds will accept those conventions because
they find them useful, and improve them through pull requests and alternative
proposals. Initial conventions are expected to be imperfect.

Leading the Memespace organization does not make the founder's preferred UX or
governance mandatory throughout the network. Other Minds can choose other
conventions and create experiences the founder did not anticipate. Constitutions
and federations may be important to communities that adopt them without being
prerequisites for the smallest Memespace application.

The existing local-first and nonprofit intent remains relevant: avoid trapping
participants in a provider or interface; describe operating costs transparently.
This document does not select a backend, payment system, database, or legal form.

## Freedom in practice

Network effects, switching costs, learning curves, and structural barriers will
constrain choices even when alternatives are technically allowed. Record that
limitation honestly. Most early skins may resemble familiar social applications.

The hope is that, as participation grows, skins can diverge, become personal,
and support new ways of thinking and collaborating. Quantity and diversity of
participating Minds and Memes matter alongside the quality of individual work.
The aim is to help Minds create better Memes and collaborate more effectively.

Design discussions should distinguish an unavoidable implementation constraint
from a chosen convention. The aspiration that rules resemble physical laws is
a demand for restraint, not a claim that software design choices literally are
physical laws. Do not promote a convention to the core because enforcing one
worldwide interpretation would make implementation easier.

## Reading older project material

The current website's catalog, Markdown reader, `meme.md` entrance, edition
workflow, accounts, and responses describe a particular implementation. Maintain
them as requested, but do not infer that they are requirements for every future
folder, skin, provider, or community.

The October [research](DECENTRALIZATION-RESEARCH.md),
[GitHub/Rust feasibility report](GITHUB-RUST-CLIENT-FEASIBILITY.md), and
[restart roadmap](RESTART-ROADMAP.md) remain useful records of proposals. Their
recommended formats, social models, and schedules are subordinate to this
clarification and later user instructions. In particular, the older small
Library-demo estimate does not cover the broader 0.0.1 ambition.

For later design work: state which layer a proposed requirement belongs to, and
whether someone must adopt it to participate. If it is a Library choice, call
it a Library choice. Leave the core small.
