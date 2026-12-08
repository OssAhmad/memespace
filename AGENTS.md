# Memespace design context

Before changing the future application's architecture or requirements, read
[Core and conventions](docs/CORE-AND-CONVENTIONS.md), the founder's clarification
of 2 November 2026. It supersedes conflicting assumptions in earlier research
and the October restart roadmap.

Memespace is an application for interacting with Git-tracked folders identified
by a minimal `manifest.json`. It is not an Obsidian plugin or a Markdown-first
app. Skins are complete UX designs. Social meanings, formats, ranking, and
community governance are opt-in conventions, not automatically core rules.
Prefer a simple design even when it takes more manual effort to use.

Git must ship with the future app; users should not install it separately.
This is not exclusive access: the same ordinary `.git` repository must remain
usable with external Git clients and normal remotes such as GitHub. Folder
grants constrain Memespace's access, not the user's use of other tools.
Repository operations must respect user-granted folder access. The engine is
not selected; see [Embedded Git](docs/EMBEDDED-GIT.md) for options and caveats.

When the current skin cannot render a folder's conventions, the app defaults to
`meme.html` for a Meme or `mind.html` for a Mind. Whether those files must always
exist is still under discussion. Basic access across skins is an explicit goal;
see [the interoperability proposal](docs/CROSS-SKIN-INTEROPERABILITY.md). Its
implementation suggestions are not additional approved core requirements.

The current website has its own implementation conventions. Documenting the
future direction does not request a rewrite, migration, or deployment of it.
