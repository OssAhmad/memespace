# Storage decision: exact file versions, not a bespoke Git replacement

**Decision for the browser prototype:** keep immutable revision manifests and per-repository FastCDC/BLAKE3 chunk storage. Do not claim it beats Git's binary packs on space. Keep the content store independent of any particular rendering format. The experiment is for arbitrary bytes, not semantic diffs.

## What we compared

| Method | What it does well | Why we use or defer it |
| --- | --- | --- |
| Whole-file addressing (Git LFS / DVC style) | Simple integrity and standalone reads; identical files reuse one object. | Simple baseline. Even a small edit normally creates a new object for the full edited file. |
| Fixed-size chunks | Simple offsets, bounded reads, and useful locality for overwrites. | An insertion can shift all following boundaries. Compare it separately from content-defined chunking. |
| Content-defined chunks | Re-synchronizes around unchanged runs of bytes, supports cross-file reuse inside a repo, and restores a version directly from its ordered manifest. | Keep it. Chunk size still controls request count, index size, and the cost of isolated edits. At a 256 KiB mean, a 400 MB file is roughly 1,500 chunks. |
| Packed Git / VCDIFF / xdelta | Often tiny deltas when a related base is available; particularly strong for localized byte edits. | Our Git pack baseline was much smaller for many small edits. Adopting one-hop deltas remains a credible optimization, but it needs base selection, restore safeguards, garbage-collection rules, and a meaningful win on a broader corpus. Don't chain deltas now. |
| Format-aware transforms | Can visualize what changed, and some container-only media edits preserve payloads. | Not a universal tracker. A full recode or export can destroy byte similarity even if two clips look alike. Save the original bytes and leave semantic comparison to later tools. |

See the [corpus, commands, and measurements](storage-benchmark.md). Storage growth, upload payload, and wall time are different metrics. The browser sends the full bytes of each selected file to the server in a bounded-memory stream, then the server stores only new chunks. The command-line client deduplicates before upload. The browser does **not** yet promise incremental network bandwidth or resumable upload. Keep initial settings at 64/256/1024 KiB (minimum/mean/maximum) until a wider corpus justifies tuning them. Re-evaluate the backend request count with small high-latency trials rather than extrapolating from loopback.

## Operational invariants

- A published revision identifies an immutable manifest and parent. A fully received and verified file either advances the expected head once or does not publish. Partial uploads, stale parents, and unchanged content do not make a misleading snapshot.
- Browser reads reconstruct ordinary files as downloads. The storage layer has no idea whether a file is a post, video, or dataset. This doesn't implement the future handler or skins.
- Public revisions persist without app-driven pruning in this prototype, not a promise of infinite space or durability. Server backups, disk quotas, pack compaction, and unused-chunk cleanup matter before offering a shared service. Dedup stays within each repo. No physical chunk membership API should disclose unpublished file bytes.

## Twenty primary sources and project references reviewed

1. [Tridgell and Mackerras, The rsync algorithm](https://rsync.samba.org/tech_report/): rolling matches against a known basis reduce transfer, but don’t define history.
2. [Muthitacharoen et al., A Low-Bandwidth Network File System](https://sosp.org/2001/papers/mazieres.pdf): content breakpoints localize boundary changes after insertion.
3. [Xia et al., FastCDC (USENIX ATC 2016)](https://www.usenix.org/conference/atc16/technical-sessions/presentation/xia): Gear-based boundaries and normalized chunk sizes.
4. [Xia et al., The Design of Fast Content-Defined Chunking (2020)](https://ieeexplore.ieee.org/document/9055082/): newer chunking design and measured tradeoffs; benchmark against our own media.
5. [Lillibridge et al., Sparse Indexing (FAST 2009)](https://www.usenix.org/legacy/event/fast09/tech/full_papers/lillibridge/lillibridge_html/index.html): fingerprint lookup patterns become a disk bottleneck at scale.
6. [Restic design and source](https://github.com/restic/restic/blob/master/doc/design.rst): content-defined chunks, trees, snapshots, and pack boundaries are separate concepts.
7. [Borg internals](https://borgbackup.readthedocs.io/en/latest/internals.html): chunk variants, index maintenance, and compaction tradeoffs.
8. [bup](https://github.com/bup/bup): rolling chunking can coexist with Git packs; this is not an either-or algorithm choice.
9. [Kopia architecture](https://kopia.io/docs/advanced/architecture/): packing many objects behind offset/length indexes can reduce object-store operations.
10. [ZPAQ source/manual](https://github.com/zpaq/zpaq/blob/master/zpaq.pod): journaling and min/mean/max chunk tradeoffs.
11. [Git packfile format](https://git-scm.com/docs/gitformat-pack): regular binary blobs can be stored as compressed bases and deltas.
12. [Git LFS specification](https://github.com/git-lfs/git-lfs/blob/main/docs/spec.md): a Git pointer references a whole content-addressed file.
13. [DVC internal files](https://s.dvc.org/user-guide/project-structure/internal-files): a folder manifest references hashed files, a useful baseline.
14. [VCDIFF, RFC 3284](https://www.rfc-editor.org/rfc/rfc3284): binary patch format with an explicit reference basis.
15. [xdelta implementation and docs](https://github.com/jmacd/xdelta/blob/main/site/docs/commandline.md): a baseline for comparing reference-based binary deltas and exact decode.
16. [Zstandard command line](https://github.com/meta/zstd/blob/dev/programs/zstd.1.md): reference-based patching has source-size/window costs; compression alone is a different baseline.
17. [FFmpeg streamcopy docs](https://ffmpeg.org/ffmpeg.html#Streamcopy): separate remux or stream-copy tests from re-encoding tests.
18. [BLAKE3 implementation](https://github.com/BLAKE3-team/BLAKE3): a strong incremental content hash, distinct from the chunker’s fast boundary calculation.
19. [tus resumable upload protocol](https://tus.io/protocols/resumable-upload): resume only from acknowledged bytes; useful reference, not a compatibility claim.
20. [Apache Iceberg format spec](https://github.com/apache/iceberg/blob/main/format/spec.md): an analogous immutable snapshot model with a conditional metadata commit, not a dependency.
