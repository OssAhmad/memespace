# Access across skins: confirmed intent and an implementation proposal

**2 November 2026.** Read [Core and conventions](CORE-AND-CONVENTIONS.md) first.
This records a further founder clarification and a possible implementation.
It does not restart platform development or change the current website.

## Confirmed intent

- Memespace works with Git-tracked folders and a very small `manifest.json`.
- When the current skin cannot render a folder's contents/conventions, clicking
  it defaults to **`meme.html`** for a Meme or **`mind.html`** for a Mind. Human
  and AI Minds use the Mind fallback.
- Skins remain complete, replaceable UX designs. Basic access to a Meme should
  not require adopting the skin that created it. Avoid islands of Memes usable
  only in Library or only in Casino.
- The founder sees Git in each folder as a helpful common foundation and is
  considering requiring the appropriate HTML entrance as well. The exact Git
  layout is unspecified. Mandatory HTML-file presence is not yet decided.
- Shared conventions deserve serious design effort. Their popularity does not
  automatically make them part of the core.

## Proposal: a common opening path owned by the app

The app could provide one opening mechanism used by every skin:

1. Resolve and obtain the selected folder/revision, subject to access and cache
   availability. Read its minimal manifest.
2. Let the current skin offer an appropriate specialized presentation.
3. If unsupported, open the folder's `meme.html` or `mind.html` in the app's
   common HTML viewer, within the current experience.
4. If the file is missing or cannot be displayed, offer an explanation and a
   file/history view. This last behavior is a recommendation, not a confirmed
   founder decision or a substitute for deciding whether HTML is required.

The current skin would not independently decide whether unknown folders deserve
any access. The shared app mechanism would retain a route to the default view.
A specialized renderer could also offer an explicit way to open that view.

A Casino-created Meme could therefore have a game-oriented native presentation
in Casino and open its own HTML presentation in Library. The same folder and
history remain underneath. No conversion into a separate Library-owned Meme is
necessary just to read or inspect it.

## What the common layer could make interoperable

These are candidate app operations, not newly approved manifest fields or a
requirement to implement every operation immediately:

| Level | Possible shared behavior | What it does not establish |
| --- | --- | --- |
| Recognition | Identify the folder from `manifest.json` | Understand every file inside it |
| Presentation | Open its default HTML and permitted local assets | Implement every interactive feature of its originating skin |
| Navigation | Open a reference to another folder/file in the current skin, using fallback as needed | Force one recommendation or discovery algorithm |
| Files and Git | Inspect files/history, obtain a copy, compare changes, or prepare a proposal where authorized | Define what a like, channel, game move, or membership means |
| Optional shared conventions | Different skins interpret an agreed social format or action | Require every skin to adopt it |
| Optional portable behavior | A folder provides its own controlled interactive view | Grant arbitrary code access to the app or the user's device |

Independent Git history makes a common family of versioning and collaboration
operations possible. It does not select a social schema, transport service,
identity/recovery system, or rendering format. Checking for a literal `.git`
directory alone would also be too narrow: Git supports layouts that reference
repository metadata elsewhere. See [Git's repository/submodule documentation](https://git-scm.com/docs/gitsubmodules).

The founder subsequently clarified that [Git should be embedded](EMBEDDED-GIT.md)
in the app, with user-granted folder access and no separate Git installation.
This applies to the common repository operations regardless of the active skin.

Any later choice of folder-reference syntax must support opening the underlying
folder rather than only an originating skin's route. No URI scheme, identifier
format, or additional manifest field is selected here.

## Presentation and actions are distinct problems

HTML can supply the common visible surface without prescribing the underlying
content format. `meme.html` may be authored directly or generated from other
files. That does not make the application Markdown-first or require authors to
store their work in a single document format.

Displaying a Like button does not specify where its result goes or how another
client interprets it. Two possible ways to make that action work across skins:

- Adopt an optional, documented convention and implement it in multiple skins.
- Provide the interaction through the folder's portable view, with narrowly
  authorized app/service access. The surrounding skin need not understand all
  of its internals.

Adapters are another way to interpret an existing convention. None of these
requires one universal likes table, channel layout, or ranking algorithm.

Arbitrary new meanings cannot become natively understood by every independent
skin without shared agreements or an implementation that travels with them.
The realistic aim is common access and useful basic operations everywhere,
with richer interoperability through shared conventions or portable behavior.
Do not promise universal native feature parity simply because every folder
contains Git and HTML.

## HTML-file presence: decision still open

Recommendation for discussion: a small, useful HTML entrance is a stronger
interoperability guarantee than Git alone. The app or creating skin could
generate it so the author need not write HTML by hand.

Before making that mandatory, decide what happens to a folder that lacks it,
whether a generated page counts, and how it stays consistent when the source
changes. Requiring an HTML file that only says "install this other skin" would
not achieve the intended useful access. That observation is a design criterion
to evaluate, not a finalized content-validation rule.

It would be possible to start with generated default views and later decide
whether the HTML is a required tracked artifact. Do not record this option as
the founder's already-selected policy.

## Rendering boundary

Implementation recommendation: begin with an isolated static HTML fallback and
links to app-owned operations. Any JavaScript, forms, network access, or native
command bridge needs a separately defined permission model. Displaying a page
must not itself grant access to tokens, unrelated folders, or native commands.

This is a relevant implementation boundary for author-supplied HTML, not a
reason to constrain all content to the current website's Markdown renderer.
The [HTML standard](https://html.spec.whatwg.org/multipage/iframe-embed-object.html#attr-iframe-sandbox)
defines sandbox restrictions and warns about combinations that undo isolation;
[Tauri capabilities](https://tauri.app/security/capabilities/) govern access to
native commands. Neither document alone is a tested cross-platform design for
Memespace. Static display also cannot be advertised as complete interactive
compatibility.

## A focused future experiment

When implementation is authorized, test this before building a large universal
social schema:

1. Make one Meme folder using a convention Library understands and a second
   using a different convention. Include meaningful HTML entrances and assets.
2. Open both in Library and Casino. Each skin specializes where it can and
   falls back for the other; neither demands a skin switch for basic access.
3. Navigate between folders and inspect the same underlying files/history.
4. Prepare an authorized change to the unfamiliar folder using common file/Git
   tools, without requiring Library to understand its social format.
5. If testing richer interaction, implement one narrowly scoped portable action
   or one convention shared by both skins. Record exactly what interoperates.
6. Exercise missing HTML, unavailable content, and denied permissions explicitly;
   keep those failure cases distinct from a skin's lack of semantic support.

The outcome should show what minimum common support buys us, what still needs
agreement, and whether HTML-file presence merits becoming a core requirement.
It must not turn an experimental Library convention into a universal rule.
