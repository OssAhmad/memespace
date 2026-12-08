#!/usr/bin/env python3
"""Generate synthetic file revisions and measure actual MemeSpace/Git storage."""
from __future__ import annotations

import argparse
import gzip
import json
import os
from pathlib import Path
import random
import re
import shutil
import struct
import subprocess
import tempfile
import time
import zlib


def run(*args, cwd=None, env=None) -> str:
    res = subprocess.run(args, cwd=cwd, env=env, text=True, capture_output=True)
    if res.returncode:
        raise RuntimeError(f"{args[0]} failed: {res.stderr.strip()}")
    return res.stdout.strip()


def ff(*args) -> None:
    run("ffmpeg", "-nostdin", "-v", "error", "-filter_threads", "1", "-threads", "2", "-y", *args)


def png_chunk(tag: bytes, payload: bytes) -> bytes:
    return (struct.pack(">I", len(payload)) + tag + payload
            + struct.pack(">I", zlib.crc32(tag + payload)))


def pdf_stream(data: bytes, attrs: bytes) -> bytes:
    return (b"<< /Length %d " % len(data) + attrs + b" >>\nstream\n"
            + data + b"\nendstream")


def pdf_page(image: bytes, label: bytes, level: int) -> tuple[bytes, int]:
    content = b"q 400 0 0 300 30 180 cm /Img Do Q\nBT /F1 14 Tf 30 140 Td (" + label + b") Tj ET\n"
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 480 530] /Resources "
        b"<< /XObject << /Img 4 0 R >> /Font << /F1 6 0 R >> >> /Contents 5 0 R >>",
        pdf_stream(zlib.compress(image, level),
                   b"/Type /XObject /Subtype /Image /Width 1024 /Height 768 "
                   b"/ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode"),
        pdf_stream(content, b""),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
    ]
    doc = bytearray(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n")
    offsets = []
    for index, obj in enumerate(objects, 1):
        offsets.append(len(doc))
        doc += b"%d 0 obj\n" % index + obj + b"\nendobj\n"
    xref = len(doc)
    doc += b"xref\n0 7\n0000000000 65535 f \n"
    doc += b"".join(b"%010d 00000 n \n" % n for n in offsets)
    doc += b"trailer\n<< /Size 7 /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % xref
    return bytes(doc), xref


def pairs(root: Path):
    root.mkdir()
    rng = random.Random(758_204)
    original = root / "text-before.md"
    content = [f"- Entry {i}: observed sample {rng.getrandbits(64):016x}\n" for i in range(25_000)]
    original.write_text("".join(content), encoding="utf-8")
    content.insert(8_000, "- One added paragraph.\n")
    changed = root / "text-after.md"
    changed.write_text("".join(content), encoding="utf-8")
    yield "text-insert", original, changed

    # A real raster shared by the PDF and PNG; enough entropy to avoid misleading zero-byte samples.
    raster = rng.randbytes(1024 * 768 * 3)
    original_pdf = root / "pdf-before.pdf"
    document, xref = pdf_page(raster, b"First caption", 6)
    original_pdf.write_bytes(document)
    changed_pdf = root / "pdf-increment.pdf"
    new_page = pdf_stream(
        b"q 400 0 0 300 30 180 cm /Img Do Q\nBT /F1 14 Tf 30 140 Td (Second caption) Tj ET\n", b"")
    obj = b"5 0 obj\n" + new_page + b"\nendobj\n"
    changed_pdf.write_bytes(document + obj
                            + b"xref\n5 1\n%010d 00000 n \n" % len(document)
                            + b"trailer\n<< /Size 7 /Root 1 0 R /Prev %d >>\nstartxref\n%d\n%%%%EOF\n"
                            % (xref, len(document) + len(obj)))
    full_pdf = root / "pdf-rewrite.pdf"
    # Simulate a PDF optimizer exporting the same page image using scanline prediction.
    original_rows = [raster[i:i+3072] for i in range(0, len(raster), 3072)]
    predicted = b"".join(b"\x01" + bytes((value - row[j-3] if j >= 3 else value) & 255
                                         for j, value in enumerate(row)) for row in original_rows)
    # Construct a second valid PDF, replacing the image dictionary and recomputing its xref.
    rebuilt_doc, _ = pdf_page(raster, b"Second caption", 6)
    image_start = rebuilt_doc.index(b"4 0 obj\n")
    image_end = rebuilt_doc.index(b"\nendobj", image_start)
    alternate = pdf_stream(zlib.compress(predicted, 6),
                           b"/Type /XObject /Subtype /Image /Width 1024 /Height 768 /ColorSpace /DeviceRGB "
                           b"/BitsPerComponent 8 /Filter /FlateDecode "
                           b"/DecodeParms << /Predictor 15 /Columns 1024 /Colors 3 /BitsPerComponent 8 >>")
    prefix = rebuilt_doc[:image_start] + b"4 0 obj\n" + alternate + rebuilt_doc[image_end:]
    stream_end = prefix.rindex(b"\nxref\n") + 1
    offsets = [prefix.index(f"{i} 0 obj\n".encode()) for i in range(1, 7)]
    full_pdf.write_bytes(prefix[:stream_end] + b"xref\n0 7\n0000000000 65535 f \n"
                         + b"".join(b"%010d 00000 n \n" % n for n in offsets)
                         + b"trailer\n<< /Size 7 /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % stream_end)
    if shutil.which("pdftotext"):
        for path, phrase in ((original_pdf, "First caption"), (changed_pdf, "Second caption"), (full_pdf, "Second caption")):
            assert phrase in run("pdftotext", path, "-"), path
    if shutil.which("pdfimages"):
        # Poppler decodes the predictor; compare the extracted raster against the original.
        for path in (original_pdf, full_pdf):
            run("pdfimages", path, root / path.stem)
        assert (root / f"{original_pdf.stem}-000.ppm").read_bytes() == (
            root / f"{full_pdf.stem}-000.ppm").read_bytes()
    yield "pdf-incremental", original_pdf, changed_pdf
    yield "pdf-stream-rewrite", original_pdf, full_pdf

    original_png = root / "image-before.png"
    head = (b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", struct.pack(">IIBBBBB", 1024, 768, 8, 2, 0, 0, 0)))
    tail = png_chunk(b"IEND", b"")
    original_png.write_bytes(head + png_chunk(b"IDAT", zlib.compress(b"".join(b"\x00" + row for row in original_rows), 6)) + tail)
    changed_png = root / "image-meta.png"
    raw = original_png.read_bytes()
    changed_png.write_bytes(raw[:-len(tail)] + png_chunk(b"tEXt", b"Title\x00MemeSpace benchmark") + tail)
    reencoded_png = root / "image-reencode.png"
    reencoded_png.write_bytes(head + png_chunk(b"IDAT", zlib.compress(predicted, 6)) + tail)
    hashes = [run("ffmpeg", "-nostdin", "-v", "error", "-filter_threads", "1",
                  "-i", path, "-threads", "1", "-f", "md5", "-")
              for path in (original_png, changed_png, reencoded_png)]
    assert len(set(hashes)) == 1, "PNG variants must decode to identical pixels"
    yield "png-metadata", original_png, changed_png
    yield "png-predictor-rewrite", original_png, reencoded_png

    original_mp3 = root / "audio-before.mp3"
    ff("-f", "lavfi", "-i", "anoisesrc=color=pink:seed=721",
       "-t", "24", "-ac", "2", "-c:a", "libmp3lame", "-b:a", "192k", original_mp3)
    changed_mp3 = root / "audio-tag.mp3"
    # A valid trailing ID3v1 tag, leaving the audio frames untouched.
    tag = (b"TAG" + b"Benchmark revision".ljust(30, b"\x00") + bytes(60)
           + b"2026" + bytes(30) + b"\xff")
    assert len(tag) == 128
    changed_mp3.write_bytes(original_mp3.read_bytes() + tag)
    reencoded_mp3 = root / "audio-reencode.mp3"
    ff("-i", original_mp3, "-c:a", "libmp3lame", "-b:a", "160k", reencoded_mp3)
    for variant in (changed_mp3, reencoded_mp3):
        ff("-i", variant, "-f", "null", "-")
    yield "mp3-tag", original_mp3, changed_mp3
    yield "mp3-reencode", original_mp3, reencoded_mp3

    original_mp4 = root / "video-before.mp4"
    ff("-f", "lavfi", "-i", "testsrc2=size=480x270:rate=24:duration=20",
       "-c:v", "libx264", "-threads", "2", "-preset", "ultrafast", "-crf", "19", original_mp4)
    changed_mp4 = root / "video-remux.mp4"
    ff("-i", original_mp4, "-t", "15", "-c", "copy", "-movflags", "+faststart", changed_mp4)
    reencoded_mp4 = root / "video-reencode.mp4"
    ff("-i", original_mp4, "-t", "15", "-c:v", "libx264", "-threads", "2",
       "-preset", "fast", "-crf", "22", reencoded_mp4)
    for variant in (changed_mp4, reencoded_mp4):
        ff("-i", variant, "-f", "null", "-")
    yield "mp4-trim-copy", original_mp4, changed_mp4
    yield "mp4-trim-reencode", original_mp4, reencoded_mp4


def git_blob_bytes(repo: Path, keys: list[str]) -> int:
    run("git", "-c", "pack.window=50", "-c", "pack.depth=50", "repack", "-a", "-d", "-f", cwd=repo)
    packed = {}
    for idx in (repo / ".git" / "objects" / "pack").glob("*.idx"):
        for line in run("git", "verify-pack", "-v", idx, cwd=repo).splitlines():
            parts = line.split()
            if len(parts) >= 5 and parts[1] == "blob":
                packed[parts[0]] = int(parts[3])
    return sum(packed[key] for key in set(keys))


def git_baseline(root: Path, original: Path, edited: Path, filename: str) -> tuple[int, int]:
    root.mkdir()
    run("git", "init", "-q", cwd=root)
    run("git", "config", "user.name", "Benchmark", cwd=root)
    run("git", "config", "user.email", "benchmark@example.invalid", cwd=root)
    run("git", "config", "commit.gpgsign", "false", cwd=root)
    run("git", "config", "core.autocrlf", "false", cwd=root)
    run("git", "config", "core.bigFileThreshold", "1g", cwd=root)
    keys = []
    for n, source in enumerate((original, edited), 1):
        shutil.copyfile(source, root / filename)
        run("git", "add", "--", filename, cwd=root)
        run("git", "commit", "-qm", f"Revision {n}", cwd=root)
        key = run("git", "rev-parse", f"HEAD:{filename}", cwd=root)
        assert subprocess.check_output(["git", "cat-file", "blob", key], cwd=root) == source.read_bytes()
        keys.append(key)
        packed = git_blob_bytes(root, keys)
        if n == 1:
            first_pack = packed
    return packed - first_pack, packed


def fixed_baseline(original: Path, edited: Path, size: int = 256 * 1024) -> int:
    def blocks(path: Path):
        with path.open("rb") as stream:
            return set(iter(lambda: stream.read(size), b""))
    return sum(map(len, blocks(edited) - blocks(original)))


def measure(binary: Path, storage: Path, server: str, env: dict, root: Path,
            name: str, initial: Path, edit: Path) -> dict:
    src = root / "input"
    src.mkdir(parents=True)
    file_name = f"fixture{initial.suffix}"
    chunk_dir = storage / "repos" / name / "chunks"
    def stored():
        return sum(p.stat().st_size for p in chunk_dir.iterdir() if p.is_file())
    revisions = []
    initial_bytes = 0
    uploaded = 0
    push_ms = 0
    for source in (initial, edit):
        shutil.copyfile(source, src / file_name)
        start = time.perf_counter()
        res = subprocess.run([binary, "push", "--server", server, "--public", name, src],
                             env=env, capture_output=True, check=True, text=True)
        push_ms = round((time.perf_counter() - start) * 1000)
        revisions.append(res.stdout.strip())
        uploaded = int(re.search(r"Uploaded (\d+) new chunk bytes\.", res.stderr)[1])
        if len(revisions) == 1:
            initial_bytes = stored()
    growth = stored() - initial_bytes
    assert growth == uploaded, (name, growth, uploaded)
    restore_ms = []
    for i, (revision, expected) in enumerate(zip(revisions, (initial, edit), strict=True)):
        destination = root / f"restore-{i}"
        start = time.perf_counter()
        actual = run(binary, "pull", "--server", server, "--revision", revision, name, destination)
        restore_ms.append(round((time.perf_counter() - start) * 1000))
        assert actual == revision and (destination / file_name).read_bytes() == expected.read_bytes(), name
    git_delta, git_total = git_baseline(root / "git", initial, edit, file_name)
    return {
        "case": name, "original_bytes": initial.stat().st_size, "new_file_bytes": edit.stat().st_size,
        "new_gzip_bytes": len(gzip.compress(edit.read_bytes(), compresslevel=6, mtime=0)),
        "git_pack_growth_bytes": git_delta, "git_two_revision_blob_bytes": git_total,
        "fixed_256kib_chunk_growth_bytes": fixed_baseline(initial, edit),
        "memespace_chunk_growth_bytes": growth, "memespace_two_revision_chunk_bytes": stored(),
        "memespace_second_push_ms_local": push_ms, "memespace_latest_pull_ms_local": restore_ms[1],
        "byte_exact_both_revisions": True,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=Path("target/release/memespace"))
    parser.add_argument("--json", type=Path, help="optionally save detailed results")
    options = parser.parse_args()
    binary = options.binary.resolve()
    for executable in (binary, "git", "ffmpeg"):
        if not shutil.which(executable):
            parser.error(f"not executable: {executable}")
    with tempfile.TemporaryDirectory(prefix="memespace-bench-") as directory:
        root = Path(directory)
        storage = root / "storage"
        invite = run(binary, "invite", "--data", storage, "--kind", "human", "benchmark")
        with subprocess.Popen([binary, "serve", "--data", storage, "--bind", "127.0.0.1:0"],
                              stdout=subprocess.PIPE, text=True) as server:
            try:
                line = server.stdout.readline().strip()
                address = line.removeprefix("MemeSpace listening on ")
                assert address.startswith("http://127.0.0.1:"), f"server startup: {line!r}"
                token = run(binary, "login", "--server", address, env={**os.environ, "MEMESPACE_INVITE": invite})
                env = {**os.environ, "MEMESPACE_TOKEN": token}
                results = []
                for name, before, after in pairs(root / "fixtures"):
                    result = measure(binary, storage, address, env, root / name, name, before, after)
                    results.append(result)
                    print(json.dumps(result), flush=True)
                if options.json:
                    options.json.write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
            finally:
                server.terminate()


if __name__ == "__main__":
    main()
