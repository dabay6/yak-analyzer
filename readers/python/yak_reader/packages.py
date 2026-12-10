"""A project's packages: what its root's `pyproject.toml` publishes (yak-graph Python spec PKG-1, PKG-2a), and
what it and the requirements files anywhere in the project depend on (PKG-2), never opening a file outside
the project's root (PKG-2b)."""

import fnmatch
import posixpath
import re
import tomllib
from dataclasses import dataclass, field

from .source import OUTSIDE, Outside, load, why

REQUIREMENT = re.compile(r"^([A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?)\s*(?:\[[^\]]*\])?\s*(.*)$")
"""A requirement: its name, extras, which are dropped, and the rest."""

EGG = re.compile(r"#egg=([A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?)")
"""The name a path or URL requirement gives with `#egg=`."""

NAMELESS = "a path or URL requirement names no package, so nothing is depended on through it"
UNREADABLE = "a line could not be read and was skipped"
NOT_ROOT = "only the project root's pyproject.toml is read"


@dataclass
class Packages:
    """What a project's package files say, each file's messages by its path, and the names it depends on."""

    said: dict[str, list[dict]] = field(default_factory=dict)
    depended: dict[str, str] = field(default_factory=dict)
    """Each package depended on, by its name as PEP 503 normalises it, with its name as first listed."""


def normalised(name: str) -> str:
    """A package's name as PEP 503 normalises it: lower case, each run of `-`, `_` and `.` one `-` (yak-graph
    Python spec PKG-3)."""
    return re.sub(r"[-_.]+", "-", name).lower()


def is_package_file(path: str) -> bool:
    """Whether a file is one of the package files the reader is given by name (yak-graph Python spec HOX-1)."""
    name = path.rsplit("/", 1)[-1].lower()

    return name == "pyproject.toml" or fnmatch.fnmatchcase(name, "requirements*.txt")


def read_packages(root: str, files: list[str]) -> Packages:
    """The facts of the package files among the files given, in the order given."""
    packages = Packages()
    read: set[str] = set()
    sources = [path for path in files if path.lower().endswith(".py")]

    for path in files:
        if not is_package_file(path) or path in read:
            continue

        said: list[dict] = []

        try:
            if path.rsplit("/", 1)[-1].lower() == "pyproject.toml":
                pyproject(root, path, sources, said, packages)
            else:
                requirements(root, path, said, packages, read)
        except Exception as error:  # noqa: BLE001 - a failure of any kind is the file's (PYR-4)
            said = [{"type": "unparsed", "path": path, "reason": why(error)}]

        packages.said[path] = said

    return packages


def pyproject(root: str, path: str, sources: list[str], said: list[dict], packages: Packages) -> None:
    """A `pyproject.toml`'s facts: at the root, the package it publishes and what it depends on."""
    if path != "pyproject.toml":
        said.append(note(path, [NOT_ROOT]))
        return

    try:
        text = load(root, path).decode("utf-8")
        document = tomllib.loads(text)
    except Outside:
        said.append(note(path, [OUTSIDE]))
        return

    lines = text.splitlines()
    project = document.get("project")
    build = document.get("build-system")

    if not isinstance(project, dict):
        backend = build.get("build-backend") if isinstance(build, dict) else None
        said.append(
            note(
                path,
                [
                    "its package and dependencies were not read: it has no [project] table "
                    f"(build backend: {backend or 'none named'})"
                ],
            )
        )
        return

    name = project.get("name")

    if isinstance(name, str) and name and isinstance(build, dict):
        dynamic = project.get("dynamic")
        version = project.get("version")

        said.append(
            {
                "type": "published",
                "ecosystem": "python",
                "name": name,
                "version": "dynamic" if isinstance(dynamic, list) and "version" in dynamic else version,
                "file": path,
                "line": key_line(lines, "project", "name"),
                "modules": top_level(document, sources),
            }
        )

    dependencies = project.get("dependencies")
    listed = [item for item in dependencies if isinstance(item, str)] if isinstance(dependencies, list) else []
    optional = project.get("optional-dependencies")

    if isinstance(optional, dict):
        listed += [
            item for group in optional.values() if isinstance(group, list) for item in group if isinstance(item, str)
        ]

    for item in listed:
        found = requirement(item)

        if found is not None:
            depend(said, packages, found, path, quoted_line(lines, item))


def top_level(document: dict, sources: list[str]) -> list[str]:
    """A published package's top-level modules, by their paths from the root: those directly under the
    folders `[tool.setuptools.packages.find]`'s `where` names, else under `src/` when it holds a package,
    else under the root (yak-graph Python spec PKG-1)."""
    find = document.get("tool", {}).get("setuptools", {}).get("packages", {})
    find = find.get("find") if isinstance(find, dict) else None
    where = find.get("where") if isinstance(find, dict) else None

    if isinstance(where, list) and all(isinstance(folder, str) for folder in where):
        folders = [posixpath.normpath(folder).strip("/").removeprefix(".") for folder in where]
    elif under("src", sources):
        folders = ["src"]
    else:
        folders = [""]

    return sorted({module for folder in folders for module in under(folder, sources)}, key=str.encode)


def under(folder: str, sources: list[str]) -> list[str]:
    """The packages and modules directly under a folder, by their paths from the root: a folder with an
    `__init__.py`, or a `.py` file."""
    prefix = f"{folder}/" if folder else ""
    found = []

    for path in sources:
        if not path.startswith(prefix):
            continue

        parts = path[len(prefix) :].split("/")

        if len(parts) == 1:
            found.append(path)
        elif len(parts) == 2 and parts[1] == "__init__.py":
            found.append(prefix + parts[0])

    return found


def requirements(root: str, path: str, said: list[dict], packages: Packages, read: set[str]) -> None:
    """A requirements file's facts: each package it names, with an include followed inside the project and
    not outside it, and what it could not read noted once (yak-graph Python spec PKG-2, PKG-2b)."""
    noted: list[str] = []
    read.add(path)

    try:
        text = load(root, path).decode("utf-8-sig")
    except Outside:
        said.append(note(path, [OUTSIDE]))
        return

    for number, line in logical_lines(text):
        words = line.split()

        if line.startswith("-"):
            option(root, path, words, said, packages, read, noted, number)
            continue

        if "://" in words[0] or words[0].startswith((".", "/", "~")) or "\\" in words[0]:
            egg = EGG.search(line)

            if egg is not None:
                depend(said, packages, (egg.group(1), None), path, number)
            elif "@" in line and requirement(line.split("@", 1)[0]) is not None:
                depend(said, packages, (requirement(line.split("@", 1)[0])[0], None), path, number)
            else:
                remember(noted, NAMELESS)

            continue

        found = requirement(re.split(r"\s+-", line, maxsplit=1)[0])

        if found is None:
            remember(noted, UNREADABLE)
        else:
            depend(said, packages, found, path, number)

    if noted:
        said.append(note(path, noted))


def option(
    root: str,
    path: str,
    words: list[str],
    said: list[dict],
    packages: Packages,
    read: set[str],
    noted: list[str],
    number: int,
) -> None:
    """A requirements file's option line: an include followed, an editable requirement read, and any other
    option read past."""
    first, rest = split_option(words)

    if first in ("-r", "--requirement"):
        if rest is None:
            remember(noted, UNREADABLE)
            return

        included = posixpath.normpath(posixpath.join(posixpath.dirname(path), rest))

        if included in read:
            return

        try:
            load(root, included)
        except Outside:
            remember(noted, f"an include outside the project was not followed: {rest}")
            return
        except OSError:
            remember(noted, f"an include that is not a file of the project was not followed: {rest}")
            return

        requirements(root, included, said, packages, read)
    elif first in ("-e", "--editable"):
        target = rest or ""
        egg = EGG.search(target)
        named = requirement(target.split("@", 1)[0]) if "@" in target else None

        if egg is not None:
            depend(said, packages, (egg.group(1), None), path, number)
        elif named is not None:
            depend(said, packages, (named[0], None), path, number)
        else:
            remember(noted, NAMELESS)


def split_option(words: list[str]) -> tuple[str, str | None]:
    """An option line's option and its value, written `-r x`, `-rx` or `--requirement=x`."""
    first = words[0]

    if first.startswith("--") and "=" in first:
        name, value = first.split("=", 1)
        return name, value

    if first.startswith("-") and not first.startswith("--") and len(first) > 2:
        return first[:2], first[2:]

    return first, words[1] if len(words) > 1 else None


def logical_lines(text: str) -> list[tuple[int, str]]:
    """A requirements file's lines, each with its first line's number, comments dropped and lines ending in
    `\\` joined to the next."""
    found = []
    pending = ""
    start = 0

    for number, raw in enumerate(text.splitlines(), 1):
        line = re.sub(r"(^|\s)#.*$", "", raw).rstrip()

        if not pending:
            start = number

        if line.endswith("\\"):
            pending += line[:-1] + " "
            continue

        line = (pending + line).strip()
        pending = ""

        if line:
            found.append((start, line))

    if pending.strip():
        found.append((start, pending.strip()))

    return found


def requirement(text: str) -> tuple[str, str | None] | None:
    """A requirement's name and the range of versions it gives, markers and extras dropped; a URL gives none."""
    match = REQUIREMENT.match(text.split(";", 1)[0].strip())

    if match is None:
        return None

    rest = match.group(2).strip()

    if rest.startswith("@"):
        return match.group(1), None

    if rest and not re.match(r"^\(?\s*(===|==|~=|!=|<=|>=|<|>)\s*[A-Za-z0-9*]", rest):
        return None

    return match.group(1), rest.strip("() ") or None


def depend(said: list[dict], packages: Packages, found: tuple[str, str | None], path: str, line: int) -> None:
    """A dependency's message, and its name among those depended on."""
    name, version_range = found
    packages.depended.setdefault(normalised(name), name)
    said.append(
        {"type": "dependency", "ecosystem": "python", "name": name, "range": version_range, "file": path, "line": line}
    )


def note(path: str, texts: list[str]) -> dict:
    """A file's note, said once, of everything the reader did not follow in it."""
    return {"type": "note", "path": path, "text": "; ".join(texts)}


def remember(noted: list[str], text: str) -> None:
    """Adds a text to a file's note once."""
    if text not in noted:
        noted.append(text)


def key_line(lines: list[str], table: str, key: str) -> int:
    """The line of a key in a TOML table, from 1; the first line when it is not found."""
    current = None

    for number, line in enumerate(lines, 1):
        header = re.match(r"^\s*\[([^\[\]]+)\]\s*(#.*)?$", line)

        if header is not None:
            current = header.group(1).strip()
        elif current == table and re.match(rf"^\s*{re.escape(key)}\s*=", line):
            return number

    return 1


def quoted_line(lines: list[str], text: str) -> int:
    """The first line holding a quoted string, from 1; the first line when none does."""
    for number, line in enumerate(lines, 1):
        if f'"{text}"' in line or f"'{text}'" in line:
            return number

    return 1
