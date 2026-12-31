"""Bibliography register: write the derived files or check them (standard library only).

python3 -I tools/bibliography.py --write   writes works.bib, docs/pages/bibliography.md, the
                                           "# References" part of each function's rustdoc, the
                                           "Sources" line of each function in
                                           docs/pages/functions.md.
`--check` also writes works.bib and bibliography.md, which are not in git, and does not
compare them.
python3 -I tools/bibliography.py --check   fails (exit 1) with the name and what to write.
python3 -I tools/bibliography.py --root DIR  uses DIR as the repository (the tests use a sample).
"""

import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
BIB_TYPES = {"paper": "article", "book": "book", "report": "techreport"}
FN_RE = re.compile(r"^(\s*)pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")


def slug(heading: str) -> str:
    """Return the anchor of a markdown heading."""
    return re.sub(r"[^a-z0-9 _-]", "", heading.strip().lower()).replace(" ", "-")


class Register:
    """The register files and the public functions of one repository."""

    def __init__(self, root: Path) -> None:
        """Read the register files and scan src/ under root."""
        self.root = root
        self.errors: list[str] = []
        bib = root / "docs" / "bibliography"
        self.works = self.load(bib / "works.toml")
        self.funcs = self.load(bib / "functions.toml")
        self.gaps = self.pairs(root / "docs" / "missing-citations.txt", with_reason=True)
        self.first = set(self.pairs(bib / "first-gaps.txt", with_reason=False))
        self.public = self.scan()

    def load(self, path: Path) -> dict:
        """Read one TOML file; an error is recorded when it cannot be read."""
        try:
            return tomllib.loads(path.read_text(encoding="utf-8"))
        except (OSError, tomllib.TOMLDecodeError) as err:
            self.errors.append(f"{path}: cannot read: {err}")
            return {}

    def pairs(self, path: Path, *, with_reason: bool) -> dict[str, str]:
        """Read name<TAB>reason lines (or bare names)."""
        out: dict[str, str] = {}
        if not path.is_file():
            self.errors.append(f"{path}: missing; write one line `name<TAB>reason` for each gap")
            return out
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                out[name.strip()] = reason.strip()
                if with_reason and not reason.strip():
                    self.errors.append(f"{path}: `{name}` needs a reason after a tab")
        return out

    def scan(self) -> dict[str, tuple[Path, int]]:
        """Return each public function name with its file and line index."""
        found: dict[str, tuple[Path, int]] = {}
        for path in sorted((self.root / "src").rglob("*.rs")):
            # Generated forms inherit the citation of their plain function.
            if path.is_relative_to(self.root / "src" / "generated"):
                continue
            owner = None
            for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
                if line.startswith("impl"):
                    m = IMPL_RE.match(line)
                    owner = None if " for " in line or not m else m.group(1)
                m = FN_RE.match(line)
                if m:
                    name = f"{owner}::{m.group(2)}" if m.group(1) and owner else m.group(2)
                    found.setdefault(name, (path, i))
        return found

    def entry(self, name: str) -> tuple[str, dict] | None:
        """Return the key and table that cover a function, or None."""
        if name in self.funcs:
            return name, self.funcs[name]
        if "::" in name:
            wild = name.partition("::")[0] + "::*"
            if wild in self.funcs:
                return wild, self.funcs[wild]
        return None

    def heading_ok(self, method: str) -> bool:
        """Tell if docs/methods/<module>.md#<heading> exists."""
        path, _, anchor = method.partition("#")
        file = self.root / path
        if not path.startswith("docs/methods/") or not file.is_file() or not anchor:
            return False
        heads = re.findall(r"^#+\s+(.*)$", file.read_text(encoding="utf-8"), re.MULTILINE)
        return anchor in {slug(h) for h in heads}

    def complete(self, name: str, seen: frozenset = frozenset()) -> bool:
        """Tell if a function is complete by the rule of docs/bibliography/README.md."""
        found = self.entry(name)
        if not found or name in seen:
            return False
        _, table = found
        kind = table.get("kind")
        if kind == "same-as":
            return self.complete(table.get("of", ""), seen | {name})
        if not self.heading_ok(table.get("method", "")):
            return False
        if kind in ("definition", "derived"):
            return True
        refs = table.get("refs", [])
        return any(
            r.get("read") in ("direct", "via") and r.get("locator", "missing") != "missing"
            for r in refs
        )

    def check(self) -> list[str]:
        """Return the list of faults."""
        err = self.errors.copy()
        err.extend(
            f'{name}: public function has no entry; add ["{name}"] to '
            "docs/bibliography/functions.toml or a line to docs/missing-citations.txt"
            for name in sorted(self.public)
            if not self.entry(name) and name not in self.gaps
        )
        for name, table in self.funcs.items():
            err += self.check_entry(name, table)
        for name in sorted(self.gaps):
            if name not in self.public:
                err.append(
                    f"{name}: in docs/missing-citations.txt but not in src/; remove the line"
                )
            elif self.complete(name):
                err.append(f"{name}: is complete; remove it from docs/missing-citations.txt")
            if name not in self.first:
                err.append(
                    f"{name}: not in docs/bibliography/first-gaps.txt; a gap list only gets shorter"
                )
        for name in sorted(self.public):
            if self.entry(name) and not self.complete(name) and name not in self.gaps:
                err.append(
                    f"{name}: is not complete; add `{name}<TAB>reason` to "
                    "docs/missing-citations.txt"
                )
        err += self.check_specs()
        err += [
            f"{path}: differs from `--write`; run python3 -I tools/bibliography.py --write"
            for path in self.stale()
        ]
        return err

    def check_entry(self, name: str, table: dict) -> list[str]:
        """Check one entry of functions.toml."""
        err = []
        wild = name.endswith("::*")
        if not wild and name not in self.public:
            err.append(f"{name}: not a public function of src/; remove the entry")
        if wild and not any(p.startswith(name[:-1]) for p in self.public):
            err.append(f"{name}: no public function of this type in src/; remove the entry")
        kind = table.get("kind")
        if kind not in KINDS:
            err.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if table.get("of") not in self.funcs and table.get("of") not in self.public:
                err.append(f"{name}: `of` must name a plain function")
            if table.get("refs"):
                err.append(f"{name}: a same-as entry has no refs")
            return err
        if not self.heading_ok(table.get("method", "")):
            err.append(f"{name}: method heading missing; write docs/methods/<module>.md#<heading>")
        for ref in table.get("refs", []):
            err += self.check_ref(name, ref)
        return err

    def check_ref(self, name: str, ref: dict) -> list[str]:
        """Check one ref of an entry."""
        err = []
        work = ref.get("work")
        if work not in self.works:
            err.append(f"{name}: ref names no work: `{work}`; add [{work}] to works.toml")
        read = ref.get("read")
        if read not in READS:
            err.append(f"{name}: ref `{work}` needs read = direct, via or none")
        if ref.get("role") not in ROLES:
            err.append(f"{name}: ref `{work}` needs a role of {sorted(ROLES)}")
        if read == "via" and ref.get("via") not in self.works:
            err.append(f"{name}: ref `{work}` has read = via; write via = <key of the work read>")
        if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
            err.append(f"{name}: ref `{work}` is read but has no locator; write the page")
        return err

    def spec_citations(self) -> list[tuple[str, str, str]]:
        """Return (spec file, work keys, read) of each spec citation that has a work line."""
        out = []
        for path in sorted((self.root / "spec").glob("*.yaml")):
            read, work = "none", None
            for line in path.read_text(encoding="utf-8").splitlines():
                m = re.match(r"^\s*-?\s*(source|read|work):\s*(.*)$", line)
                if not m:
                    continue
                if m.group(1) == "source":
                    read, work = "none", None
                elif m.group(1) == "read":
                    read = m.group(2).strip()
                else:
                    work = m.group(2).strip().strip('"')
                    out.append((path.name, work, ""))
                    out[-1] = (path.name, work, read)
        return out

    def check_specs(self) -> list[str]:
        """Return the spec reads that say more than the register."""
        err = []
        best: dict[str, int] = {}
        for table in self.funcs.values():
            for ref in table.get("refs", []):
                best[ref.get("work", "")] = max(
                    best.get(ref.get("work", ""), 0), READS.get(ref.get("read"), 0)
                )
        for file, keys, read in self.spec_citations():
            for key in (k.strip() for k in keys.split(",")):
                if key not in self.works:
                    err.append(f"spec/{file}: work `{key}` is not in works.toml")
                elif READS.get(read, 0) > best.get(key, 0):
                    err.append(
                        f"spec/{file}: read `{read}` of `{key}` says more than the register; "
                        "fix the spec or the register"
                    )
        return err

    # ---- text of the derived files ----
    def cite(self, key: str) -> str:
        """Return a plain citation of one work."""
        w = self.works.get(key, {})
        text = (
            "; ".join(w.get("authors", [])) + f" ({w.get('year', 'n.d.')}). {w.get('title', key)}."
        )
        for part in ("container", "volume", "issue", "pages", "publisher", "edition"):
            if part in w:
                text += f" {w[part]}"
        if "doi" in w:
            text += f" doi:{w['doi']}"
        elif "url" in w:
            text += f" {w['url']}"
        return text

    def state(self, key: str) -> str:
        """Return the read state of a work in plain words."""
        top = max(
            [
                READS.get(r.get("read"), 0)
                for t in self.funcs.values()
                for r in t.get("refs", [])
                if r.get("work") == key
            ]
            or [0]
        )
        if top == 2:
            return "read directly"
        if top == 1:
            return "read through another work"
        w = self.works.get(key, {})
        base = "nobody read it for this library"
        return base + (
            f"; publication data checked: {w['checked']}"
            if w.get("checked", "no") != "no"
            else "; publication data not checked"
        )

    def bib(self) -> str:
        """Return works.bib."""
        out = []
        for key in sorted(self.works):
            w = self.works[key]
            fields = [
                ("author", " and ".join(w.get("authors", []))),
                ("title", w.get("title", "")),
                ("year", str(w.get("year", ""))),
                ("journal" if w.get("kind") == "paper" else "howpublished", w.get("container", "")),
                ("volume", str(w.get("volume", ""))),
                ("number", str(w.get("issue", ""))),
                ("pages", str(w.get("pages", ""))),
                ("publisher", w.get("publisher", "")),
                ("doi", w.get("doi", "")),
                ("url", w.get("url", "")),
                ("note", "checked: " + w.get("checked", "no")),
            ]
            body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields if v)
            out.append(f"@{BIB_TYPES.get(w.get('kind'), 'misc')}{{{key},\n{body}\n}}\n")
        return "\n".join(out)

    def page(self) -> str:
        """Return docs/pages/bibliography.md."""
        lines = [
            "# Sources and methods",
            "",
            (
                "Each work below is named by a function of the library. The read state tells "
                "whether the work was read for this library. A work that nobody read does not "
                "close a gap."
            ),
            "",
        ]
        for key in sorted(self.works):
            users = sorted(
                n for n, t in self.funcs.items() for r in t.get("refs", []) if r.get("work") == key
            )
            lines += [
                f"### {key}",
                "",
                self.cite(key),
                "",
                f"Read state: {self.state(key)}.",
                "",
                "Functions: " + (", ".join(f"`{u}`" for u in users) or "none") + ".",
                "",
            ]
        total = len(self.public)
        done = sum(self.complete(n) for n in self.public)
        lines += [
            (
                f"Complete functions: {done} of {total}. The others are in "
                "`docs/missing-citations.txt` with a reason."
            ),
            "",
        ]
        return "\n".join(lines)

    def sources_text(self, name: str) -> str:
        """Return the one-line source statement of a function."""
        found = self.entry(name)
        if not found:
            return f"Not complete: {self.gaps.get(name, 'no entry')}."
        _, t = found
        if t.get("kind") == "same-as":
            return f"Same method as `{t.get('of')}`."
        parts = []
        for r in t.get("refs", []):
            w = self.works.get(r.get("work"), {})
            parts.append(
                f"`{r.get('work')}` ({w.get('year', 'no year')}), {r.get('role')}, "
                f"locator {r.get('locator', 'missing')}, "
                f"{'read ' + r['read'] if r.get('read') != 'none' else 'not read'}"
            )
        if not parts:
            parts = [
                "no work in the register"
                if t.get("kind") not in ("definition", "derived")
                else f"{t.get('kind')} in this library, see the method section"
            ]
        text = "; ".join(parts) + "."
        if not self.complete(name):
            text += f" Not complete: {self.gaps.get(name, 'see docs/missing-citations.txt')}."
        return text

    def rustdoc(self, path: Path) -> str:
        """Return the text of a source file with the `# References` parts written."""
        lines = path.read_text(encoding="utf-8").splitlines()
        marks = {i: n for n, (p, i) in self.public.items() if p == path}
        out: list[str] = []
        for i, line in enumerate(lines):
            if i in marks:
                name = marks[i]
                top = len(out)
                while top > 0 and out[top - 1].lstrip().startswith("#["):
                    top -= 1
                indent = line[: len(line) - len(line.lstrip())]
                start = top
                while start > 0 and out[start - 1].lstrip().startswith("///"):
                    start -= 1
                heads = [j for j in range(start, top) if out[j].strip() == "/// # References"]
                if heads:
                    cut = heads[0]
                    if cut > start and out[cut - 1].strip() == "///":
                        cut -= 1
                    del out[cut:top]
                    top = cut
                if top > start:
                    method = (self.entry(name) or ("", {}))[1].get("method")
                    block = [f"{indent}///", f"{indent}/// # References", f"{indent}///"]
                    if method:
                        block.append(f"{indent}/// - Method: `{method}`.")
                    block.append(f"{indent}/// - Sources: {self.sources_text(name)}")
                    out[top:top] = block
            out.append(line)
        return "\n".join(out) + "\n"

    def functions_page(self, text: str) -> str:
        """Return functions.md with one Sources line in each function section."""
        lines = text.split("\n")
        for k in range(len(lines) - 1, -1, -1):
            if lines[k].startswith("**Sources:**"):
                del lines[k]
                if k > 0 and not lines[k - 1].strip():
                    del lines[k - 1]
        out: list[str] = []
        i = 0
        while i < len(lines):
            out.append(lines[i])
            m = re.match(r"^### (\w+)$", lines[i])
            if m and m.group(1) in self.public:
                j = i + 1
                while j < len(lines) and not lines[j].startswith("#"):
                    j += 1
                end = j
                while end > i + 1 and not lines[end - 1].strip():
                    end -= 1
                out += lines[i + 1 : end]
                out += ["", f"**Sources:** {self.sources_text(m.group(1))}"]
                out += lines[end:j]
                i = j
                continue
            i += 1
        return "\n".join(out)

    def outputs(self) -> dict[Path, str]:
        """Return each derived file with the text that `--write` gives."""
        root = self.root
        out = {
            root / "docs/bibliography/works.bib": self.bib(),
            root / "docs/pages/bibliography.md": self.page(),
        }
        for path in {p for p, _ in self.public.values()}:
            out[path] = self.rustdoc(path)
        page = root / "docs/pages/functions.md"
        if page.is_file():
            out[page] = self.functions_page(page.read_text(encoding="utf-8"))
        return out

    def stale(self) -> list[str]:
        """List the derived files that differ from what `--write` gives."""
        return sorted(
            str(path.relative_to(self.root))
            for path, text in self.outputs().items()
            if path not in self.made() and self.differs(path, text)
        )

    @staticmethod
    def differs(path: Path, text: str) -> bool:
        """Tell if a file is missing or has other text."""
        return not path.is_file() or path.read_text(encoding="utf-8") != text

    def made(self) -> set[Path]:
        """Return the files that no task commits."""
        return {self.root / "docs/bibliography/works.bib", self.root / "docs/pages/bibliography.md"}


def main(argv: list[str]) -> int:
    """Run the tool."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    reg = Register(root)
    if "--write" in argv:
        for path, text in reg.outputs().items():
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
        faults = [e for e in reg.check() if "differs from" not in e]
    elif "--check" in argv:
        for path in reg.made():
            text = reg.outputs()[path]
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
        faults = reg.check()
    else:
        print(__doc__)
        return 2
    for fault in faults:
        print(f"bibliography: {fault}")
    if not faults:
        total = len(reg.public)
        print(
            f"bibliography: ok, {sum(reg.complete(n) for n in reg.public)} of {total} "
            "public functions complete"
        )
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
