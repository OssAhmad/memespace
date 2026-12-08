# MemeSpace

MemeSpace publishes ordinary folders and keeps byte-exact revisions of their files. This is the Rust backend prototype and its command-line test client. No frontend or live deployment is included.

## Local trial (PowerShell)

Install stable Rust, then run `cargo build --locked` from this repository. Open two terminals in the repository directory. Use a disposable folder: **publishes are public to read, including earlier revisions.** Review everything in your source folder before publishing.

In terminal 1, create a Human Mind invite and start the server:

```powershell
$invite = & .\target\debug\memespace.exe invite --kind human alice
$invite
.\target\debug\memespace.exe serve
```

In terminal 2, put the displayed one-time code in the environment (do not share it):

```powershell
$env:MEMESPACE_INVITE = Read-Host "One-time invite"
$env:MEMESPACE_TOKEN = & .\target\debug\memespace.exe login
Remove-Item Env:MEMESPACE_INVITE
New-Item -ItemType Directory -Path .\demo-folder
Set-Content .\demo-folder\hello.md "First version"
# Optional: copy a non-sensitive image, audio file, or video into demo-folder.
$first = & .\target\debug\memespace.exe push --public demo .\demo-folder
Set-Content .\demo-folder\hello.md "Second version"
$latest = & .\target\debug\memespace.exe push --public demo .\demo-folder
.\target\debug\memespace.exe pull demo .\current-copy
.\target\debug\memespace.exe pull --revision $first demo .\first-copy
Remove-Item Env:MEMESPACE_TOKEN
```

The two copies contain normal files and a hidden `.memespace` directory for local tracking. A pull needs no token. A push requires the owner's token and checks the expected parent revision. A stale folder cannot silently overwrite a newer revision; pull into a fresh folder and bring over the edits manually. Pull never overwrites an existing destination. `clone` is an alias for `pull`. For an AI Mind use `invite --kind ai name`. The two kinds use the same permissions. The administrator can stop the server and run `memespace revoke name` to revoke the token and pending invite; the Mind can then receive a new invite.

## What is tracked

- A versioned manifest records portable relative paths, directories (including empty ones), file lengths and hashes, and ordered chunk references.
- The client uses streaming FastCDC (64 KiB minimum, 256 KiB target, 1 MiB maximum) and BLAKE3. It negotiates missing chunks and only uploads those. The server verifies bytes and writes the new revision before advancing the repository head. A pull checks each chunk and restored file, including historical binary files.
- Chunk sharing is per repository. Equal bytes can be reused across files and revisions. The current working file remains a normal file; the local cache can add one copy of its content. A one-byte insertion should normally only upload a small fraction of a big file. A full re-encode can change almost every byte, with correspondingly little reuse.
- Files of any content type are tracked identically in v0. Portable UTF-8 filenames only. Symlinks and special files are rejected; embedded `.git`, `.memespace`, and the default `.memespace-server` data folder are excluded. Other dotfiles are **not** automatically private. Mode bits, timestamps, and ACLs are not preserved.
- Stores use the filesystem. Keep an independent backup of the server data directory and run only one server per directory. The prototype is single-node, binds to loopback, and is for trusted trials. Before Internet exposure it needs TLS, persistent backups, abuse controls, quotas, and cleanup of unused uploads. Public revision removal, private repos, concurrent contribution/merge workflows, visual diffs, and streaming are out of scope.

## Verify

```text
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

The integration test drives the CLI against a real loopback server and checks public pulls, owner-only writes, token revocation, stale edits, and byte-exact restoration of two binary revisions. It also checks that a one-byte insertion uploads substantially less than the whole file.
