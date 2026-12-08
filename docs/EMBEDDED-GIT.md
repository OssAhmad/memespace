# Embedded Git for Memespace

Research and founder clarification, **2 November 2026**. This records a future
application requirement and possible implementations. It does not add a Rust
project, select a dependency version, or implement Git in the current website.
Read [Core and conventions](CORE-AND-CONVENTIONS.md) first.

## Confirmed intent

- Installing Memespace should provide the Git functionality it needs. Users
  should not need a separate Git installation, shell, or developer setup.
- Repository operations must respect the folders the user grants the app access
  to, together with its own permitted application data locations.
- Prefer a small implementation/build with the functionality the app needs.
  Embedding source or a library is acceptable; a custom fork is not required.
- Retain ordinary Git repositories and interoperability with external Git tools.
  A small app-facing API does not imply inventing a smaller incompatible format.

## The same repository belongs to the user

The founder explicitly requires the ordinary `.git` repository to remain usable
with other Git tools and GitHub. Embedded Git removes an installation prerequisite;
it does not give Memespace exclusive control over files, commits, branches, or
remotes. Someone may optionally install Git, use GitHub Desktop or another client,
or stop using Memespace and continue working with the same repository.

External tools must be able to read commits made in Memespace, and Memespace
must recognize compatible changes made externally when it refreshes the repository.
Do not keep a separate app-only authoritative history, require commits to have
been created by Memespace, or demand an export/conversion to use standard tools.
Derived app caches/indexes must not override actual repository state.

Users can configure ordinary remotes and push/pull through them. GitHub supports
publishing an existing local repository through the normal authenticated Git
workflow. [GitHub's existing-repository instructions](https://docs.github.com/en/migrations/importing-source-code/using-the-command-line-to-import-source-code/adding-locally-hosted-code-to-github).

Folder grants constrain the app's own access. They do not give Memespace authority
to prevent the user from accessing the repository through other programs. A
smaller embedded feature set changes which operations Memespace offers, not
whether another compatible client may use its own additional Git features.

## Researched implementation options

| Option | How it removes the user's Git installation requirement | Tradeoff |
| --- | --- | --- |
| Rust `git2` bindings plus `libgit2` | Compile the library into the distributed application | Rust app with a C dependency and platform-specific native build work |
| Rust `gix` / gitoxide | Compile a Rust Git implementation as an application dependency | Check required workflow coverage carefully; it is not a complete drop-in replacement |
| Bundle an app-local Git executable | Ship the program as an app resource and invoke it internally | A subprocess/tool distribution approach; less attractive as the common mobile baseline |
| Copy and modify Git's source | Maintain an application-specific derivative | GPL obligations, upstream maintenance, and portability work; not the first recommendation |

Provisional recommendation: **test `git2` with a vendored `libgit2` first**. The
binding documents building the C library from included source and statically
linking it. Network support is separately configurable; avoid accidentally
shipping local-only functionality when remote sync is expected. Pin compatible
versions and verify the distributed app's dependencies rather than relying on
libraries installed on the build machine. [git2 build and feature documentation](https://github.com/rust-lang/git2-rs).

`libgit2` is designed to embed Git operations. Its documentation includes desktop,
iOS, and Android build guidance, but that does not verify Memespace's toolchain,
authentication, or filesystem integration on those targets. [libgit2 overview](https://libgit2.org/),
[build/platform instructions](https://github.com/libgit2/libgit2#building-libgit2---using-cmake).

`gix` is attractive for Rust-first development and configurable components.
On the research date, its repository's status overview still marks push and
several complete workflows as unfinished. Recheck against a pinned release and
the actual required operations before choosing it; do not silently rely on a
system Git executable to fill gaps. [Workflow status](https://github.com/GitoxideLabs/gitoxide/blob/main/crate-status.md),
[component features](https://github.com/GitoxideLabs/gitoxide/blob/main/gix/Cargo.toml).

## Making it smaller

Begin with supported build features and application API choices. For example,
use a library-only distribution, omit development/example executables from the
installer, and choose only needed transports. Upstream libgit2 exposes library,
CLI, test/example, and transport build options; gix exposes selectable components.
The exact flags depend on the pinned dependency. [libgit2 build options](https://github.com/libgit2/libgit2/blob/main/CMakeLists.txt).

Release optimization, linker removal of unused code, and symbol stripping may
help; measure the actual installed size, memory use, and functionality. No size
reduction has been measured for Memespace. Do not remove integrity checks,
locking, or recovery behavior to chase a smaller binary. A stripped private fork
can create more complexity than keeping maintained upstream code.

The first operation set is a proposal to validate, not new manifest requirements:
initialize/open a repository; inspect status/history/diffs; record selected local
changes; restore deliberately; and clone/fetch/push through a chosen transport.
Branches and conflict handling need enough support for the chosen collaboration
workflow. The app can expose a small UI without implementing every Git command.

## Licensing boundaries

- Git itself is GPLv2. Modification and redistribution are permitted subject
  to its license; copying its code into a distributed combined program is not
  equivalent to adding an MIT dependency. Preserve the required notices and
  provide corresponding source as applicable. [Git license](https://github.com/git/git/blob/master/COPYING).
- libgit2 uses GPLv2 with a linking exception. The exception permits combining
  the library with differently licensed application code; it does not erase
  obligations for modifications to libgit2 itself. [libgit2 license and exception](https://github.com/libgit2/libgit2/blob/main/COPYING).
- The Rust `git2` binding and `gix` offer MIT/Apache-2.0 licensing choices. The
  binding's license does not replace the license of the C library it wraps.
  [git2 license](https://github.com/rust-lang/git2-rs#license),
  [gix package license](https://github.com/GitoxideLabs/gitoxide/blob/main/gix/Cargo.toml).

Keep notices/source obligations for the chosen distribution and its dependencies.
No existing project license is changed by this research.

## Folder grants are the app's responsibility

Proposed flow: a user selects a folder, the app retains the appropriate access
grant, and a Rust layer opens or initializes that exact repository. The Git
engine performs operations through that layer. An open/create action must not
silently discover and modify a parent repository outside the selected scope.

An embedded library runs with the native process's authority. App-level path
checks alone are not an OS sandbox. Validate resolved paths and repository
metadata locations, including linked worktrees, symlinks/junctions, and alternate
object stores; use OS sandboxing where available. Do not run untrusted hooks,
filters, credential helpers, or external commands merely because a folder's
configuration names them. Design authentication so normal use does not require
an external Git credential program.

Skins and `meme.html`/`mind.html` views should request scoped operations instead
of receiving native library handles, arbitrary paths, or a shell. Revoking a
folder grant should stop subsequent operations on that folder. Decide access to
retained caches separately and make that behavior understandable.

Mobile filesystem integration needs a real experiment. Android's directory picker
can grant a document-tree URI; this is not automatically an ordinary filesystem
path that libgit2 can consume. An app-owned working repository plus controlled
import/export or a tested bridge may be needed. iOS also has its own directory
and security-scoped resource mechanisms. [Android file access](https://developer.android.com/training/data-storage/shared/documents-files),
[Apple directory access](https://developer.apple.com/documentation/uikit/providing-access-to-directories).

Git records versions when the app invokes the relevant operations. Continuous
change detection or automatic checkpoints would be separate app behavior.
Tracking locally also does not itself authorize uploading to a remote provider.

## Focused future validation

When implementation resumes, build a small experiment with no external `git`
available on the target device:

1. Select a folder and initialize/open its repository through the app.
2. Record a file change, inspect its diff/history, and restore a selected version.
3. Clone/fetch/push a test repository with authorized credentials through the
   selected transport, without a system Git/SSH/helper dependency.
4. Open the repository with ordinary Git, inspect app-created history, commit a
   change externally, then refresh Memespace and verify that it sees that same
   history. Exercise a normal remote push/pull too. No export/conversion is needed.
5. Deny/revoke a folder grant; test parent discovery and links outside the grant.
6. Exercise an interrupted write, a conflicting change, and a retry without loss.
7. Test Windows and Android early, then the other stated targets. Record native
   build dependencies, picker/storage behavior, installed size, and limitations.

Only those results can establish that Memespace has embedded, interoperable Git
with the requested access boundary. The research alone does not establish it.
