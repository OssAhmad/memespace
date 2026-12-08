# Arbitrary-file version storage benchmark

The current FastCDC store saves substantial space over storing whole files when edits preserve the underlying bytes. It is not a generally better binary delta encoder: tuned Git packfiles were smaller in seven cases here and effectively tied in the two full image-stream rewrites. Keep the content-addressed format for the prototype's chunk negotiation and independently restorable revisions. Revisit optional compression or bounded byte deltas only after measuring the storage and decode trade-off on a larger corpus.

## Results

All sizes below are incremental payload bytes to retain a second version. Lower is better. Each row is an independent two-version store.

| Edit | Whole file | Whole gzip | Fixed 256 KiB | Git packed blobs | MemeSpace FastCDC |
| --- | ---: | ---: | ---: | ---: | ---: |
| Markdown: insert a paragraph | 1,188,913 | 341,954 | 926,769 | 99 | 390,481 |
| PDF: append an incremental caption update | 2,361,108 | 2,361,479 | 1,812 | 132 | 160,891 |
| PDF: re-save with a different image predictor | 2,361,722 | 2,362,226 | 2,361,722 | 2,362,218 | 2,361,722 |
| PNG: append metadata | 2,360,884 | 2,361,627 | 1,588 | 135 | 160,339 |
| PNG: rewrite with a different filter | 2,360,847 | 2,361,590 | 2,360,847 | 2,361,582 | 2,360,847 |
| MP3: append an ID3 tag | 577,324 | 561,131 | 53,036 | 75 | 242,534 |
| MP3: re-encode | 481,004 | 465,000 | 481,004 | 464,992 | 481,004 |
| MP4: trim and remux without re-encoding | 2,720,166 | 2,685,238 | 2,720,166 | 318 | 334,862 |
| MP4: trim and re-encode | 921,577 | 918,619 | 921,577 | 918,611 | 921,577 |

Three implications:

- **Shifts are where content-defined boundaries help.** The text insertion needs 390,481 FastCDC bytes versus 926,769 fixed-block bytes. The fast-start MP4 remux moves data even though the video encoding is unchanged; FastCDC saves about 88% relative to the whole edited file, while fixed blocks reuse none. This is not a re-encode.
- **Tail-only edits need not favor FastCDC.** Fixed chunks won on the PDF incremental save and PNG/MP3 metadata inserts near the end because their final short blocks were small in this corpus. Tuned Git deltas were smaller again. The exact chunk size and shape of the edit matter.
- **The representation can change while the image stays the same.** The second PNG decodes to the same pixels, but neither chunk strategy reused anything when the predictor changed. The re-encoded MP3/MP4 also needed almost the full new rendition. No byte store should promise a tiny history cost for those edits.

All **18 restored versions were byte-identical** to their saved fixtures. In this single debug-build loopback run, second pushes took 19–65 ms and latest pulls 9–66 ms, including starting the CLI process. Those timings are a smoke check, not a remote throughput comparison or stable performance target.

The previous **400 MB synthetic binary** end-to-end trial was separate: a one-byte insertion uploaded **266,021 bytes** (~260 KiB) and both revisions restored exactly. It was not a 400 MB encoded video or a re-encode benchmark.

## Reproduce

From the repository root with Rust, Python 3.10+, Git, and FFmpeg (PNG, libmp3lame and libx264):

```sh
cargo build --locked --release
python3 tools/benchmark.py --json benchmark-results.json
```

On Windows use `python tools/benchmark.py --binary target/release/memespace.exe`. To repeat the exact runtime style shown here, build without `--release` and use `--binary target/debug/memespace`. This run used Rust 1.100.1, Python 3.12.16, Git 2.56.1, FFmpeg 7.1.5, and Poppler 25.03.0. Different encoder and compressor versions may change byte counts. Fixtures are generated and validated locally; no user media or public publication is involved. Optional `pdftotext` checks the PDF captions and `pdfimages` checks that the rewritten PDF's extracted raster is identical. FFmpeg verifies the PNG decoded pixels and decodes the changed MP3/MP4 fixtures.

- **Whole** stores the raw edited file as the new independent object. **Whole gzip** independently compresses the edited file with Python gzip level 6.
- **Fixed** counts distinct equal 256 KiB blocks by bytes, comparing the original and new file. Blocks are uncompressed. The last block can be shorter.
- **Git** runs `git repack -a -d -f` with a 50-object window and depth limit after each commit. It counts only the two file objects as reported by `git verify-pack`, minus the packed blob size for the first commit alone. Git may delta in either direction and can change the first blob's representation on repack. This is a storage measurement, **not** Git upload bytes or hosted Git behavior. Exact original and edited blobs are checked separately.
- **MemeSpace** uses the actual CLI against a fresh loopback server and compares the unique server chunk size before and after the edit. The measured growth must match the second push's reported payload. It uses FastCDC at 64/256/1024 KiB (min/target/max) with uncompressed chunks. No manifests, headers, directory entries, local cache bytes, or filesystem block overhead are counted on any side. The results describe CLI chunk negotiation, not browser file-picker upload traffic.
