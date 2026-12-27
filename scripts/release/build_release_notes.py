#!/usr/bin/env python3
"""Accumulate project release notes from git tags.

Each project tag gets one section: commits in this repository since the
previous tag, commits in each linked crate between the versions locked at
those tags, crate versions from Cargo.lock at that tag, and checksums when
the tag has them. A later run leaves a published section as it was and
rewrites only Unreleased. The advisory record is not copied into the notes.
The GitHub release body can replace the checksum placeholder with the
staged checksums.sha256 from that release.
"""

from __future__ import annotations

import argparse
import re
import subprocess
from pathlib import Path

GITHUB = "https://github.com/BTCDecoded"


def git(repo: Path, *args: str, quiet: bool = False) -> str:
    err = subprocess.DEVNULL if quiet else None
    return subprocess.check_output(["git", "-C", str(repo), *args], text=True, stderr=err)


def classify(repo_name: str, subject: str, files: list[str]) -> str:
    lower = subject.lower()
    joined = "\n".join(files)
    consensus_repo = repo_name in {"blvm-consensus", "blvm-spec"}
    consensus_path = any(
        name.startswith("src/validation") or name in {"src/genesis.rs", "src/economic.rs", "src/network_params.rs"}
        or name.startswith("src/utxo_commitments/")
        for name in files
    )
    if consensus_repo or consensus_path or "validation_loop.rs" in joined:
        if lower.startswith("docs") or lower.startswith("style") or lower.startswith("chore") or lower.startswith("ci"):
            return "internal"
        return "consensus"
    if any(word in lower for word in ("rustsec", "security", "secret", "auth", "dos")):
        return "security"
    bang = subject.split(":", 1)[0]
    if bang.endswith("!") or lower.startswith("feat!") or "breaking" in lower:
        return "breaking"
    if lower.startswith("feat"):
        return "features"
    if lower.startswith("fix"):
        return "fixes"
    return "internal"


def collect(root: Path, since: str, names: list[str]) -> dict[str, list[str]]:
    buckets = {key: [] for key in ("consensus", "breaking", "security", "features", "fixes", "internal")}
    for name in names:
        repo = root / name
        if not (repo / ".git").exists():
            continue
        try:
            raw = git(repo, "log", f"--since={since}", "--pretty=%H\t%s", "--name-only")
        except subprocess.CalledProcessError:
            continue
        sha = ""
        subject = ""
        files: list[str] = []

        def flush() -> None:
            if not sha or subject.startswith("Merge "):
                return
            kind = classify(repo.name, subject, files)
            url = f"{GITHUB}/{repo.name}/commit/{sha}"
            buckets[kind].append(f"- {repo.name}: {subject} ([{sha[:12]}]({url}))")

        for line in raw.splitlines():
            if "\t" in line and len(line.split("\t", 1)[0]) == 40:
                flush()
                sha, subject = line.split("\t", 1)
                files = []
            elif line.strip():
                files.append(line.strip())
            else:
                flush()
                sha = ""
        flush()
    return buckets


ADVISORY_MARK = "Ids copied from the advisory JSON at this revision."


def drop_advisory_catalog(section: str) -> str:
    """Remove a pasted advisory catalog. Commit lines in the section stay."""
    if ADVISORY_MARK not in section:
        return section
    kept: list[str] = []
    skipping = False
    for line in section.splitlines(keepends=True):
        if ADVISORY_MARK in line:
            skipping = True
            continue
        if skipping:
            if line.startswith("### ") and not line.startswith("#### "):
                skipping = False
                kept.append(line)
            continue
        kept.append(line)
    text = "".join(kept)
    text = text.replace(
        "### Security\n\n### ",
        "### Security\n\n- None in this range.\n\n### ",
    )
    if text.rstrip().endswith("### Security"):
        text = text.rstrip() + "\n\n- None in this range.\n"
    return text


def render(
    version: str,
    buckets: dict[str, list[str]],
    manifest: str,
) -> str:
    order = [
        ("consensus", "Consensus"),
        ("breaking", "Breaking changes"),
        ("security", "Security"),
        ("features", "Features"),
        ("fixes", "Fixes"),
        ("internal", "Internal"),
    ]
    lines = [
        f"# BLVM {version}",
        "",
        "DIFFERENTIAL_RECORD_ID: pending",
        "",
        manifest,
        "",
    ]
    for key, title in order:
        lines.append(f"## {title}")
        lines.append("")
        rows = buckets[key]
        lines.extend(rows or ["- None in this range."])
        lines.append("")
    return "\n".join(lines)


HEADER = """# BLVM release notes

Each section is the commits since the previous tag, the linked crate commits between the versions locked at those tags, the linked crate versions from `Cargo.lock`, and checksums when the tag has them. Unreleased is rewritten from commits after the latest tag. A published section is left as it was.
"""

PROJECT_TAG = re.compile(r"^v(?:0\.[2-9]\.|[1-9])")
LINKED = (
    "blvm-node",
    "blvm-consensus",
    "blvm-protocol",
    "blvm-sdk",
    "blvm-spec-lock",
    "blvm-primitives",
    "blvm-secp256k1",
)


def github_name(repo: Path) -> str:
    url = git(repo, "remote", "get-url", "origin").strip()
    name = url.removesuffix(".git").split("/")[-1]
    if ":" in name:
        name = name.split(":")[-1]
    return name


def collect_range(repo: Path, revision: str) -> dict[str, list[str]]:
    buckets = {key: [] for key in ("consensus", "breaking", "security", "features", "fixes", "internal")}
    name = github_name(repo)
    try:
        raw = git(repo, "log", "--reverse", revision, "--pretty=%H\t%s", "--name-only")
    except subprocess.CalledProcessError as exc:
        raise SystemExit(f"git log {revision} failed: {exc}") from exc
    sha = ""
    subject = ""
    files: list[str] = []

    def flush() -> None:
        if not sha or subject.startswith("Merge "):
            return
        kind = classify(name, subject, files)
        url = f"{GITHUB}/{name}/commit/{sha}"
        buckets[kind].append(f"- {subject} ([{sha[:12]}]({url}))")

    for line in raw.splitlines():
        if "\t" in line and len(line.split("\t", 1)[0]) == 40:
            flush()
            sha, subject = line.split("\t", 1)
            files = []
        elif line.strip():
            files.append(line.strip())
        else:
            flush()
            sha = ""
    flush()
    return buckets


def lock_versions(lock_text: str) -> dict[str, str]:
    found: dict[str, str] = {}
    name = ""
    version = ""
    for line in lock_text.splitlines():
        if line.strip() == "[[package]]":
            if name in LINKED and name not in found and version:
                found[name] = version
            name = ""
            version = ""
            continue
        if line.startswith("name = "):
            name = line.split("=", 1)[1].strip().strip('"')
        elif line.startswith("version = ") and not version:
            version = line.split("=", 1)[1].strip().strip('"')
    if name in LINKED and name not in found and version:
        found[name] = version
    return found


def show_file(repo: Path, rev: str, path: str) -> str | None:
    try:
        return git(repo, "show", f"{rev}:{path}", quiet=True)
    except subprocess.CalledProcessError:
        return None


def sibling_checkout(repo: Path, name: str) -> Path | None:
    repo = repo.resolve()
    for candidate in (
        repo / name,
        repo.parent / name,
        repo / ".notes-siblings" / name,
    ):
        if (candidate / ".git").exists():
            return candidate
    return None


def crate_ref(sib: Path, version: str) -> str | None:
    for ref in (f"v{version}", version):
        try:
            git(sib, "rev-parse", "--verify", f"{ref}^{{commit}}", quiet=True)
            return ref
        except subprocess.CalledProcessError:
            continue
    return None


def empty_buckets() -> dict[str, list[str]]:
    return {key: [] for key in ("consensus", "breaking", "security", "features", "fixes", "internal")}


def collect_linked_changes(
    repo: Path,
    prev_lock: str | None,
    lock_text: str | None,
) -> dict[str, list[str]]:
    buckets = empty_buckets()
    prev_vers = lock_versions(prev_lock or "")
    vers = lock_versions(lock_text or "")
    for name in LINKED:
        current = vers.get(name)
        if not current:
            continue
        previous = prev_vers.get(name)
        if previous == current:
            continue
        sib = sibling_checkout(repo, name)
        if sib is None:
            continue
        new_ref = crate_ref(sib, current)
        if new_ref is None:
            continue
        if previous:
            old_ref = crate_ref(sib, previous)
            revision = f"{old_ref}..{new_ref}" if old_ref else new_ref
        else:
            revision = new_ref
        part = collect_range(sib, revision)
        for key, rows in part.items():
            for row in rows:
                buckets[key].append(row.replace("- ", f"- {name}: ", 1))
    return buckets


def merge_buckets(
    left: dict[str, list[str]],
    right: dict[str, list[str]],
) -> dict[str, list[str]]:
    merged = empty_buckets()
    for key in merged:
        merged[key] = list(left.get(key, [])) + list(right.get(key, []))
    return merged


def apply_artifact_checksums(body: str, checksums: str) -> str:
    placeholder = "### Checksums\n\n- No checksum file at this revision.\n"
    filled = "### Checksums\n\n```\n" + checksums.strip() + "\n```\n"
    if placeholder in body:
        return body.replace(placeholder, filled, 1)
    return body


def section_body(
    repo: Path,
    revision: str,
    previous: str,
    lock_text: str | None,
    checksums: str | None,
    differential: str,
    prev_lock: str | None = None,
) -> str:
    buckets = collect_range(repo, revision) if previous else empty_buckets()
    buckets = merge_buckets(buckets, collect_linked_changes(repo, prev_lock, lock_text))
    lines = [
        f"Previous tag: {previous or 'none'}",
        f"DIFFERENTIAL_RECORD_ID: {differential}",
        "",
        "### Linked crates",
        "",
        "Versions read from `Cargo.lock` at this revision.",
        "",
    ]
    versions = lock_versions(lock_text or "")
    if not versions:
        lines.append("- Cargo.lock has none of the linked crates.")
    for name in LINKED:
        if name in versions:
            lines.append(f"- `{name}` {versions[name]}")
    lines.append("")
    lines.append("### Checksums")
    lines.append("")
    if checksums and checksums.strip():
        lines.append("```")
        lines.append(checksums.strip())
        lines.append("```")
    else:
        lines.append("- No checksum file at this revision.")
    lines.append("")
    order = [
        ("consensus", "Consensus"),
        ("breaking", "Breaking changes"),
        ("security", "Security"),
        ("features", "Features"),
        ("fixes", "Fixes"),
        ("internal", "Internal"),
    ]
    for key, title in order:
        lines.append(f"### {title}")
        lines.append("")
        rows = buckets[key]
        lines.extend(rows or ["- None in this range."])
        lines.append("")
    return "\n".join(lines).rstrip() + "\n"


def parse_notes(text: str) -> tuple[str, dict[str, str]]:
    sections: dict[str, str] = {}
    current = None
    chunk: list[str] = []
    header: list[str] = []
    for line in text.splitlines(keepends=True):
        if line.startswith("## ["):
            if current is None:
                header_text = "".join(header).rstrip() + "\n"
            else:
                sections[current] = "".join(chunk)
            name = line.split("]", 1)[0][4:]
            current = name
            chunk = [line if line.endswith("\n") else line + "\n"]
            continue
        if current is None:
            header.append(line)
        else:
            chunk.append(line if line.endswith("\n") else line + "\n")
    if current is None:
        header_text = "".join(header).rstrip() + "\n"
    else:
        sections[current] = "".join(chunk)
    return header_text, sections


def assemble(sections: dict[str, str], order: list[str]) -> str:
    parts = [HEADER.rstrip(), ""]
    for name in order:
        body = sections.get(name)
        if body:
            parts.append(body.rstrip())
            parts.append("")
    return "\n".join(parts).rstrip() + "\n"


def project_tags(repo: Path, head: str) -> list[str]:
    raw = git(repo, "tag", "--merged", head, "--sort=creatordate")
    found = []
    for name in raw.splitlines():
        if PROJECT_TAG.match(name) and "prerelease" not in name:
            found.append(name)
    return found


def previous_tag(repo: Path, rev: str) -> str:
    try:
        return git(repo, "describe", "--tags", "--abbrev=0", f"{rev}^").strip()
    except subprocess.CalledProcessError as exc:
        raise SystemExit(f"no previous tag before {rev}") from exc


def tag_date(repo: Path, rev: str) -> str:
    return git(repo, "log", "-1", "--format=%cs", rev).strip()


RECORD_PATH = "docs/release/DIFFERENTIAL_RECORD_ID"


def differential_id(text: str | None) -> str | None:
    if not text or not text.strip():
        return None
    token = text.strip().split()
    return token[0] if token else None


def first_differential_id(*texts: str | None) -> str:
    for text in texts:
        found = differential_id(text)
        if found:
            return found
    return "pending"


def differential_at(repo: Path, rev: str) -> str:
    """The differential that still applies.

    A tag cut before ``docs/release/DIFFERENTIAL_RECORD_ID`` existed does not
    contain the file. Published sections are kept, so the HEAD copy fills only
    a section that has not been written yet. The working tree is last so a
    local accumulate sees the file before it is committed.
    """
    at_rev = show_file(repo, rev, RECORD_PATH)
    at_head = None if rev == "HEAD" else show_file(repo, "HEAD", RECORD_PATH)
    on_disk = None
    path = repo / RECORD_PATH
    if path.is_file():
        on_disk = path.read_text()
    return first_differential_id(at_rev, at_head, on_disk)


def accumulate(repo: Path) -> str:
    head = git(repo, "rev-parse", "HEAD").strip()
    existing = ""
    path = repo / "docs" / "release" / "RELEASE_NOTES.md"
    if path.is_file():
        existing = path.read_text()
    _, kept = parse_notes(existing) if existing else ("", {})
    kept = {name: drop_advisory_catalog(body) for name, body in kept.items()}
    tags = project_tags(repo, head)
    order = ["Unreleased"]
    sections: dict[str, str] = {}
    for tag in reversed(tags):
        version = tag[1:] if tag.startswith("v") else tag
        order.append(version)
        if version in kept:
            sections[version] = kept[version]
            continue
        prev = previous_tag(repo, tag)
        lock = show_file(repo, tag, "Cargo.lock")
        sums_path = f"docs/release/{version}/SHA256SUMS"
        body = section_body(
            repo,
            f"{prev}..{tag}",
            prev,
            lock,
            show_file(repo, tag, sums_path),
            differential_at(repo, tag),
            show_file(repo, prev, "Cargo.lock"),
        )
        heading = f"## [{version}] - {tag_date(repo, tag)}\n\n"
        sections[version] = heading + body
    latest = tags[-1] if tags else ""
    unreleased_rev = f"{latest}..HEAD" if latest else "HEAD"
    unreleased = section_body(
        repo,
        unreleased_rev,
        latest,
        show_file(repo, "HEAD", "Cargo.lock"),
        None,
        differential_at(repo, "HEAD"),
        show_file(repo, latest, "Cargo.lock") if latest else None,
    )
    sections["Unreleased"] = "## [Unreleased]\n\n" + unreleased
    return assemble(sections, order)


def release_section(text: str, version: str) -> str:
    """The notes for one release: its heading and the commits in that range.

    A tag that does not exist yet has no published section. The GitHub release
    body is the Unreleased range, which is the commits since the previous tag.
    """
    if version.startswith("v"):
        version = version[1:]
    _, sections = parse_notes(text)
    body = sections.get(version)
    if body is None:
        body = sections.get("Unreleased")
        if body is None:
            raise SystemExit(f"no release section for {version}")
        body = body.replace("## [Unreleased]", f"## [{version}]", 1)
    return body if body.endswith("\n") else body + "\n"


def published(text: str) -> dict[str, str]:
    _, sections = parse_notes(text)
    return {name: body for name, body in sections.items() if name != "Unreleased"}


def check_notes(path: Path, fresh: str) -> int:
    if not path.is_file():
        print(f"missing {path}")
        return 1
    disk = published(path.read_text())
    generated = published(fresh)
    if disk.keys() != generated.keys():
        print("published sections:", ", ".join(sorted(disk)))
        print("regenerated sections:", ", ".join(sorted(generated)))
        return 1
    for name in sorted(generated):
        if disk[name] != generated[name]:
            print(f"published section {name} does not match regeneration")
            return 1
    print("published sections match")
    return 0


def self_test() -> int:
    buckets = {key: [] for key in ("consensus", "breaking", "security", "features", "fixes", "internal")}
    buckets["security"] = [
        "- stop a leaked secret ([abcdefabcdef](https://github.com/BTCDecoded/blvm/commit/abcdefabcdef))"
    ]
    buckets["fixes"] = [
        "- resume from the checkpoint ([111111111111](https://github.com/BTCDecoded/blvm/commit/111111111111))"
    ]
    text = render("0.3.0", buckets, "manifest")
    if "BLVM-2026" in text or "advisory" in text.lower():
        print("advisory catalog leaked into the notes")
        return 1
    if "stop a leaked secret" not in text or "resume from the checkpoint" not in text:
        print("release commits missing")
        return 1
    catalog = (
        "### Security\n\n"
        "Ids copied from the advisory JSON at this revision.\n\n"
        "#### Closed\n\n"
        "- BLVM-2026-0001\n\n"
        "#### Open\n\n"
        "- BLVM-2026-0101 still applies\n\n"
        "### Features\n\n"
        "- a fix\n"
    )
    stripped = drop_advisory_catalog(catalog)
    if "BLVM-2026" in stripped or "None in this range." not in stripped or "a fix" not in stripped:
        print("advisory catalog was not removed")
        return 1
    plain = "### Security\n\n- stop a leaked secret\n\n### Features\n\n- a fix\n"
    if drop_advisory_catalog(plain) != plain:
        print("a commit line was treated as an advisory")
        return 1
    if "DIFFERENTIAL_RECORD_ID: pending" not in text:
        print("differential placeholder missing")
        return 1
    if "dry run" in text or "person reviews" in text:
        print("generated notes still ask for a hand rewrite")
        return 1
    first = "## [0.2.0-beta.1] - 2026-11-15\n\nkept\n"
    notes = HEADER + "\n" + "## [Unreleased]\n\nold\n\n" + first
    _, parsed = parse_notes(notes)
    if parsed.get("0.2.0-beta.1") != first:
        print("published section was not kept intact")
        return 1
    parsed["Unreleased"] = "## [Unreleased]\n\nnew\n"
    again = assemble(parsed, ["Unreleased", "0.2.0-beta.1"])
    _, parsed_again = parse_notes(again)
    if parsed_again.get("0.2.0-beta.1") != first:
        print("assembling Unreleased rewrote a published section")
        return 1
    if "new" not in parsed_again["Unreleased"] or "old" in parsed_again["Unreleased"]:
        print("Unreleased was not replaced")
        return 1
    sample = Path("/tmp/blvm-notes-check.md")
    sample.write_text(again)
    if check_notes(sample, again) != 0:
        print("check rejected a file that matches")
        return 1
    sample.write_text(again.replace("kept", "edited"))
    if check_notes(sample, again) != 1:
        print("check accepted an edited published section")
        return 1
    one = release_section(again, "v0.2.0-beta.1")
    if one != first:
        print("one release section was not extracted")
        return 1
    if "Unreleased" in one or "old" in one:
        print("one release section included another release")
        return 1
    pending = release_section(again, "v0.3.0-rc.1")
    if not pending.startswith("## [0.3.0-rc.1]\n"):
        print("a tag that is not published yet did not use Unreleased")
        return 1
    if "kept" in pending or "0.2.0-beta.1" in pending:
        print("an unpublished tag included another release")
        return 1
    filled = apply_artifact_checksums(
        "## [0.3.0-rc.1]\n\n### Checksums\n\n- No checksum file at this revision.\n",
        "abc  blvm\n",
    )
    if "abc  blvm" not in filled or "No checksum file" in filled:
        print("artifact checksums did not replace the placeholder")
        return 1
    if differential_id(None) is not None or differential_id(" \n") is not None:
        print("an empty differential record produced an id")
        return 1
    if differential_id("f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d\n") != "f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d":
        print("the differential id was not the first token")
        return 1
    if first_differential_id(None, "at-head extra", "on-disk") != "at-head":
        print("a missing tag record did not use the later id")
        return 1
    if first_differential_id("at-tag", "at-head") != "at-tag":
        print("a record stored on the tag was replaced")
        return 1
    if first_differential_id(None, None) != "pending":
        print("a missing differential record was not pending")
        return 1
    print("self-test passed")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path)
    parser.add_argument("--version")
    parser.add_argument("--since", default="2026-11-01")
    parser.add_argument("--manifest", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument(
        "--repos",
        default="blvm,blvm-node,blvm-consensus,blvm-protocol,blvm-spec,blvm-spec-lock,blvm-primitives",
    )
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument(
        "--accumulate",
        action="store_true",
        help="Rewrite Unreleased and add any missing project-tag section. Leave published sections as they are.",
    )
    parser.add_argument("--repo", type=Path, help="Repository whose tags and Cargo.lock are the source. Used with --accumulate and --check.")
    parser.add_argument(
        "--check",
        action="store_true",
        help="Fail when a published section differs from regeneration. Unreleased may be behind HEAD.",
    )
    parser.add_argument(
        "--body",
        help="Write only this version's section. Accepts the tag with or without a leading v.",
    )
    parser.add_argument("--body-out", type=Path, help="Where --body writes. Defaults to stdout.")
    parser.add_argument(
        "--checksums",
        type=Path,
        help="Release checksums.sha256. With --body, replace the missing-checksum placeholder.",
    )
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    repo = args.repo or Path.cwd()
    if args.body:
        notes = repo / "docs" / "release" / "RELEASE_NOTES.md"
        if not notes.is_file():
            print(f"missing {notes}")
            return 1
        body = release_section(notes.read_text(), args.body)
        if args.checksums:
            if not args.checksums.is_file():
                print(f"missing {args.checksums}")
                return 1
            body = apply_artifact_checksums(body, args.checksums.read_text())
        if args.body_out:
            args.body_out.parent.mkdir(parents=True, exist_ok=True)
            args.body_out.write_text(body)
            print(args.body_out)
        else:
            print(body, end="")
        return 0
    if args.accumulate or args.check:
        text = accumulate(repo)
        out = repo / "docs" / "release" / "RELEASE_NOTES.md"
        if args.check:
            return check_notes(out, text)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(text)
        print(out)
        return 0
    if not args.root or not args.version or not args.manifest or not args.out:
        parser.error("--root, --version, --manifest, and --out are required")
    buckets = collect(args.root, args.since, [name for name in args.repos.split(",") if name])
    text = render(args.version, buckets, args.manifest.read_text().strip())
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(text)
    print(args.out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
