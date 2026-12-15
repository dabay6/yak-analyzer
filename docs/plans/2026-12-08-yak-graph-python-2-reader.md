# yak-graph Python 2: the Python reader: implementation plan

**Goal:** a Python reader in `readers/python/` that speaks the reader protocol and hands the analyzer what
a Python project's files declare, use, call and depend on, as plan 1's analyzer reads them.

**Architecture:** a Python program, standard library only, started as `<python> -I -S -B -X utf8
readers/python/main.py`. `main.py` puts its own folder on the import path and runs the session in the
package `yak_reader`: `protocol` (the session), `source` (reading and decoding files), `packages`
(`pyproject.toml` and requirements files), `scopes` (what each scope binds, and what is bound once),
`symbols` (the project's declarations), `resolve` (what a name, an attribute or an import resolves to, and
what value it holds, a receiver's class included), `values` (strings' values) and `uses` (the walk that
reports references, strings and relations). Its tests are `unittest`, in `readers/python/tests/`, each
reading made-up projects written to a temporary folder. This is plan 2 of 3, its own pull request, stacked
on plan 1's: plan 3 (the proof, CI, the npm package, release and docs) stacks on it.

**Spec:** docs/specs/2026-12-06-yak-graph-python-reader-design.md

**Implements:** PYR-1 to PYR-6, PYF-1, PYF-1a, PYF-2, PYF-2a, PYF-3 to PYF-9, PKG-1, PKG-2, PKG-2a, PKG-2b, PKG-3, PKG-4, CALL-1, TST-1

## Global constraints

- Python 3.11 or later, standard library only; nothing is installed to run the reader or its tests
  (PYR-1, PYR-2).
- The reader never runs the project's code, writes nothing inside a checkout (no bytecode either) and uses
  no network; it never opens a file whose real path is outside the project's root (READ-5, PKG-2b).
- Messages are UTF-8 bytes ending in `\n` on every platform (PYR-3).
- Output depends only on the files and the Python version: files in the order given, facts in source order,
  and every list of candidates or names sorted by UTF-8 bytes (PYR-2).
- A failure of any kind while reading one file is that file's, said with Python's message and version,
  and the rest is read (PYR-4).
- Every test uses made-up names and projects; no private name goes into a committed file.
- The tests run with `python -B -m unittest discover -s readers/python/tests -t readers/python` (DOC-1),
  on Python 3.11 or later.

## The decisions this plan makes

1. **Six tasks, by layer:** the session and reading files (1), packages (2), declarations (3), names and
   imports (4), classes and method calls (5), and calls, strings and receivers (6). Each task's tests run
   the whole suite, so a later task cannot break an earlier one unseen.
2. **Layout and names.** The main file is `readers/python/main.py`, the package `yak_reader`; the hello's
   name is `python` and its version `0.1.0`, kept in `yak_reader/__init__.py` for release-please (plan 3).
3. **The Test line runs Python 3.11 through `uv`** (`uv run --no-project --python 3.11 python -B ...`),
   since the machine's `python` may be older than 3.11; CI names its own Python in plan 3. `-B` writes no
   bytecode, and `.gitignore` gains `__pycache__/` for a run without it.
4. **A use at a module's top level is outside every symbol** (`within` left out), as the TypeScript reader
   writes it, so a change reaching module-level code does not reach every importer of the module. The
   module's own declaration is named by its dotted name, at line 1; a root `__init__.py` is named `__init__`.
5. **What a module or class declares:** every name an assignment, `with`, `for`, `:=`, an augmented
   assignment or a tuple target gives it, at its first binding; an import alone, `except ... as` and `del`
   declare nothing. A `def` or `class` is at its `def` or `class` line, not its decorator's. A class or a
   function inside a function is part of it.
6. **Which uses make no reference.** A function's own names (locals and parameters), an attribute read on a
   value of unknown class (only a method call gets candidates, PYF-7), a member missing from a class whose
   method order holds a base the reader cannot follow, an attribute of a module both the project's and the
   standard library's that the project's lacks, and a method call no class of the project has. The last
   is what PYF-7 calls external with no package: the protocol counts every use with no full name, package,
   module or candidates as unresolved, so it is left out rather than counted.
7. **What is outside the project, with the standard library:** a built-in (`print`), a method on a literal or
   a built-in's result (`join`), and a member every class has from Python itself (`__class__`, `mro`),
   named `object.<member>` in the module `builtins`; a built-in base class (`Exception`) is outside too.
8. **`import a.b` with no alias names the module `a`** for a use through it (`a.b.c.f` is in the module `a`),
   so PKG-4's landing walks the use's name out to the package's top.
9. **PYF-6's ways compose.** An instance attribute that `__init__` binds once to a parameter with a hint
   takes the hint, and a class body's annotation of an attribute (`client: Client`) is its hint.
10. **Strings.** Every argument given by name is a string use, with no value when it is no string; a
    positional one is, unless it is no string at all (a number, `None`, a boolean, a dict, a set or a
    function). `.format` and `%` templates cover keyword holes (`{name}`, `%(name)s`) as holes too: the
    spec left that open. A string a module's, class's or function's name bound once is given is a
    declared value.
11. **A call's target** carries its full name when it is the project's; a call outside the project is named
    by its dotted import name alone, which is what rules match (RULE-19).
12. **Relations** name only base classes of the project; an override is of the nearest class of the project
    after the method's own in its method order.
13. **Notes** are one per file, their texts joined by `; `. Only the root's `pyproject.toml` is read, and
    another is noted. An included requirements file's facts come where it is included, each file read once;
    a requirement with an operator and no version (`flask==`) is a line that cannot be read.
14. **A `getattr` whose name is not a constant** is reported unresolved in place of the built-in.

## Review focus

- **Time on a large project.** Reading the standard library's 678 modules took 37 seconds; candidates are
  found by walking every class for each call on a value of unknown class. No test bounds it.
- **Deeply nested code in the reader's own walk.** A `RecursionError` while walking a file is that file's
  (PYR-4), but only the parser's case is tested (`deep.py` in `test_source.py`).
- **Two files with one dotted name** (`a.py` and `a/__init__.py`): the first given names the module. No test
  writes it.
- **A common method name on values of unknown class** lists every class that has it; the narrowing by other
  methods called on the same name is tested, the size of what is left is not.
- **The output against the protocol's schema** is checked by plan 3's Rust tests; while writing this plan
  the reader's output for the standard library was checked against `tests/reader/protocol.schema.json` and
  was the same on two runs.
### Task 1: the reader's session and reading files

**Implements:** PYR-1, PYR-2, PYR-3, PYR-4, PYR-5, PYR-6, TST-1

**Test:** `uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python`

**Files:**
- Modify: `.gitignore`
- Create: `readers/python/main.py`
- Create: `readers/python/tests/__init__.py`
- Create: `readers/python/tests/projects.py`
- Create: `readers/python/tests/test_session.py`
- Create: `readers/python/tests/test_source.py`
- Create: `readers/python/yak_reader/__init__.py`
- Create: `readers/python/yak_reader/project.py`
- Create: `readers/python/yak_reader/protocol.py`
- Create: `readers/python/yak_reader/source.py`

**Interfaces:**
- Consumes: the reader protocol (`docs/reader-protocol.md`): hello, read, shutdown.
- Produces: `readers/python/main.py`; `yak_reader.protocol.{serve, answer, hello, line}`, `yak_reader.source.{real, load, decode, parse, why, dotted, Outside}`, `yak_reader.project.read_project(root, files) -> list[dict]`; the tests' `projects.{Project, facts, file_of, session}`.

The reader answers hello, read and shutdown over standard input and output, reads each file whose real path is in the project, decodes it as Python does and parses it; a file it cannot read is `unparsed` with Python's message and version, and the rest is read.

- [ ] **Step 1: Write the failing tests**

The session's tests start the reader as the analyzer does and check its hello, a read, a bad line, and that it writes nothing (no `__pycache__` either); the source's tests decode, parse, name modules and refuse a file outside the project or on another drive.

```python path=readers/python/tests/__init__.py
"""The Python reader's tests: Python's `unittest`, standard library only (yak-graph Python spec TST-1)."""
```

```python path=readers/python/tests/projects.py
"""Made-up projects for the tests: each written to a new temporary folder, read, and checked unchanged."""

import json
import os
import subprocess
import sys
import tempfile
import textwrap

from yak_reader.project import read_project

MAIN = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "main.py")
"""The reader's main file."""


class Project:
    """A made-up project in a temporary folder, its files given as text (dedented) or bytes."""

    def __init__(self, files: dict[str, str | bytes]):
        self.files = files
        self.folder = tempfile.TemporaryDirectory()
        self.root = os.path.join(self.folder.name, "project")

        for path, content in files.items():
            full = os.path.join(self.root, *path.split("/"))
            os.makedirs(os.path.dirname(full), exist_ok=True)
            data = content if isinstance(content, bytes) else textwrap.dedent(content).encode("utf-8")

            with open(full, "wb") as handle:
                handle.write(data)

    def __enter__(self) -> "Project":
        return self

    def __exit__(self, *_: object) -> None:
        self.folder.cleanup()

    def read(self, files: list[str] | None = None) -> list[dict]:
        """The reader's messages for the files given, by default every file of the project in the order
        written."""
        return read_project(self.root, list(self.files) if files is None else files)

    def snapshot(self) -> dict[str, bytes]:
        """Every file and folder under the project's root, with each file's bytes."""
        found: dict[str, bytes] = {}

        for folder, folders, names in os.walk(self.root):
            for name in folders:
                found[os.path.join(folder, name)] = b"<folder>"

            for name in names:
                with open(os.path.join(folder, name), "rb") as handle:
                    found[os.path.join(folder, name)] = handle.read()

        return found


def facts(files: dict[str, str | bytes], given: list[str] | None = None) -> list[dict]:
    """The reader's messages for a made-up project."""
    with Project(files) as project:
        return project.read(given)


def file_of(messages: list[dict], path: str) -> dict:
    """The `file` message of a path."""
    return next(message for message in messages if message.get("type") == "file" and message["path"] == path)


def session(lines: list[dict | str]) -> tuple[bytes, int]:
    """Starts the reader as yak-analyzer does (yak-graph Python spec PYR-3), sends it the lines given, and
    gives its standard output's bytes and its exit code."""
    sent = b"".join((line if isinstance(line, str) else json.dumps(line)).encode("utf-8") + b"\n" for line in lines)
    finished = subprocess.run(
        [sys.executable, "-I", "-S", "-B", "-X", "utf8", MAIN],
        input=sent,
        capture_output=True,
        timeout=120,
        check=False,
    )

    return finished.stdout, finished.returncode
```

```python path=readers/python/tests/test_session.py
"""The reader's session with the analyzer, started as yak-analyzer starts it (yak-graph Python spec PYR-1,
PYR-3, PYR-6)."""

import json
import os
import unittest

from tests.projects import Project, session
from yak_reader import VERSION


class SessionTests(unittest.TestCase):
    def test_answers_hello_with_its_extension_and_file_names_and_reads_a_project(self):
        with Project({"app/é.py": "x = 1\n", "app/__init__.py": ""}) as project:
            output, code = session(
                [
                    {"type": "hello", "protocol": 1},
                    {"type": "read", "root": project.root, "files": ["app/é.py", "app/__init__.py"]},
                    {"type": "shutdown"},
                ]
            )

        self.assertEqual(code, 0)
        # UTF-8 bytes with `\n` line ends, whatever the platform.
        self.assertNotIn(b"\r", output)
        self.assertIn("app/é.py".encode(), output)
        lines = [json.loads(line) for line in output.decode("utf-8").splitlines()]
        self.assertEqual(
            lines[0],
            {
                "type": "hello",
                "protocols": [1],
                "name": "python",
                "version": VERSION,
                "extensions": [".py"],
                "fileNames": ["pyproject.toml", "requirements*.txt"],
            },
        )
        self.assertEqual([line["type"] for line in lines[1:]], ["file", "file", "done"])
        self.assertEqual([line["path"] for line in lines[1:3]], ["app/é.py", "app/__init__.py"])

    def test_a_read_with_no_files_fails_and_the_session_goes_on(self):
        output, code = session([{"type": "read", "root": "x"}, {"type": "hello", "protocol": 1}, {"type": "shutdown"}])
        lines = [json.loads(line) for line in output.decode("utf-8").splitlines()]

        self.assertEqual(code, 0)
        self.assertEqual(lines[0], {"type": "failed", "reason": "the read request has no root or no files"})
        self.assertEqual(lines[1]["type"], "hello")

    def test_a_line_that_is_no_message_ends_the_session_with_exit_code_1(self):
        for line in ["not json", '{"type":"other"}', "[1]"]:
            with self.subTest(line=line):
                output, code = session([line, {"type": "hello", "protocol": 1}])

                self.assertEqual(code, 1)
                self.assertEqual(output, b"")

    def test_the_input_closing_ends_the_session_well(self):
        output, code = session([])

        self.assertEqual((output, code), (b"", 0))

    def test_reading_a_project_changes_no_file_in_it_and_writes_no_bytecode(self):
        files = {
            "app/__init__.py": "",
            "app/models.py": "class User:\n    pass\n",
            "app/views.py": "from app.models import User\n",
            "pyproject.toml": '[project]\nname = "app"\n',
            "requirements.txt": "flask==3.0\n",
        }

        with Project(files) as project:
            before = project.snapshot()
            output, code = session(
                [{"type": "hello", "protocol": 1}, {"type": "read", "root": project.root, "files": list(files)}]
            )
            after = project.snapshot()

        self.assertEqual(code, 0)
        self.assertIn(b'"done"', output)
        self.assertEqual(before, after)
        self.assertFalse(any(os.path.basename(path) == "__pycache__" for path in after))


if __name__ == "__main__":
    unittest.main()
```

```python path=readers/python/tests/test_source.py
"""Reading a project's files: modules by their dotted names, decoding as Python does, and a file that cannot
be read named with why while the rest is read (yak-graph Python spec PYR-2, PYR-4, PYR-5, PYF-1a, PKG-2b)."""

import platform
import unittest

from tests.projects import facts, file_of


class ModuleTests(unittest.TestCase):
    def test_declares_each_module_by_its_dotted_name_from_the_root(self):
        messages = facts({"app/models.py": "", "app/__init__.py": "", "__init__.py": "", "src/a/b.py": ""})

        self.assertEqual(
            [file_of(messages, path)["declarations"][0]["name"] for path in messages_paths(messages)],
            ["app.models", "app", "__init__", "src.a.b"],
        )

    def test_reads_the_files_given_alone_in_the_order_given(self):
        messages = facts({"a.py": "", "b.py": "", "notes.txt": "x"}, given=["b.py", "a.py", "notes.txt"])

        self.assertEqual(messages_paths(messages), ["b.py", "a.py"])


class DecodingTests(unittest.TestCase):
    def test_decodes_a_file_in_the_encoding_it_declares(self):
        text = "# -*- coding: latin-1 -*-\nNAME = 'caf\xe9'\n".encode("latin-1")

        self.assertEqual(facts({"a.py": text})[0]["type"], "file")

    def test_honours_a_byte_order_mark(self):
        self.assertEqual(facts({"a.py": b"\xef\xbb\xbfx = 1\n"})[0]["type"], "file")

    def test_a_file_that_is_not_utf_8_and_declares_nothing_does_not_parse(self):
        [message] = facts({"a.py": "x = 'caf\xe9'\n".encode("latin-1")})

        self.assertEqual(message["type"], "unparsed")
        self.assertIn(f"(Python {platform.python_version()})", message["reason"])


class FailureTests(unittest.TestCase):
    def test_a_failure_of_any_kind_while_reading_a_file_is_that_files_and_the_rest_is_read(self):
        nested = "x = " + "-" * 200_000 + "1\n"
        messages = facts(
            {
                "syntax.py": "def broken(:\n",
                "deep.py": nested,
                "null.py": b"x = 1\x00\n",
                "good.py": "x = 1\n",
            }
        )

        self.assertEqual([m["type"] for m in messages], ["unparsed", "unparsed", "unparsed", "file"])
        self.assertTrue(messages[0]["reason"].startswith("SyntaxError: "))
        self.assertTrue(all(f"(Python {platform.python_version()})" in m["reason"] for m in messages[:3]))
        self.assertEqual(messages[3]["path"], "good.py")

    def test_a_file_whose_real_path_is_outside_the_root_is_noted_and_never_opened(self):
        messages = facts({"a.py": ""}, given=["../outside.py", "a.py"])

        self.assertEqual(
            messages[0],
            {"type": "note", "path": "../outside.py", "text": "it was not read: its real path is outside the project"},
        )
        self.assertEqual(messages[1]["path"], "a.py")


def messages_paths(messages: list[dict]) -> list[str]:
    """The paths of the `file` messages, in order."""
    return [message["path"] for message in messages if message["type"] == "file"]


if __name__ == "__main__":
    unittest.main()
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python
```

Expected: FAILED (errors=2): the test modules cannot import `yak_reader`.

- [ ] **Step 3: Write the code**

The code below, as the task's opening says.

```text edit path=.gitignore
<<<<<<< find
/npm/readers/*/LICENSE
/npm/readers/*/README.md
/npm/readers/*/reader/
=======
/npm/readers/*/LICENSE
/npm/readers/*/README.md
/npm/readers/*/reader/

# Python bytecode, from running the Python reader or its tests
__pycache__/
>>>>>>> replace
```

```python path=readers/python/main.py
"""The Python reader's program: one session with the analyzer on standard input and output.

yak-analyzer starts it as `<python> -I -S -B -X utf8 main.py` (yak-graph Python spec PYR-3). `-I` leaves
this file's folder off the import path, so it puts that folder, and no other, there itself.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from yak_reader.protocol import serve  # noqa: E402 - the import path is set just above

if __name__ == "__main__":
    sys.exit(serve(sys.stdin.buffer, sys.stdout.buffer, sys.stderr))
```

```python path=readers/python/yak_reader/__init__.py
"""yak-analyzer's reader of Python: it reads `.py` files, `pyproject.toml` and requirements files from
their source alone, and hands the analyzer what they declare and use (yak-graph Python spec PYR-1).

It uses the standard library only, never runs the project's code, writes nothing and uses no network.
"""

NAME = "python"
"""The reader's name in its hello."""

VERSION = "0.1.0"
"""The reader's version, which release-please keeps (yak-graph Python spec REL-1)."""
```

```python path=readers/python/yak_reader/project.py
"""Reading one project: every file given, in the order given, each said as read, as not parsing, or as
noted and skipped (yak-graph spec FACT-1, FACT-5; yak-graph Python spec PYR-2, PYR-4)."""

import ast

from .source import OUTSIDE, Outside, dotted, parse, why


def read_project(root: str, files: list[str]) -> list[dict]:
    """The facts of a project's files given, as the reader's messages, in the order the files were given."""
    trees: dict[str, ast.Module] = {}
    said: dict[str, list[dict]] = {}

    for path in files:
        if not path.lower().endswith(".py"):
            continue

        try:
            trees[path] = parse(root, path)
        except Outside:
            said[path] = [{"type": "note", "path": path, "text": OUTSIDE}]
        except Exception as error:  # noqa: BLE001 - a failure of any kind is the file's (PYR-4)
            said[path] = [{"type": "unparsed", "path": path, "reason": why(error)}]

    for path, tree in trees.items():
        try:
            said[path] = [file_facts(path, tree)]
        except Exception as error:  # noqa: BLE001 - a failure of any kind is the file's (PYR-4)
            said[path] = [{"type": "unparsed", "path": path, "reason": why(error)}]

    return [message for path in files for message in said.pop(path, [])]


def file_facts(path: str, tree: ast.Module) -> dict:
    """One Python file's facts: its module, and what it declares, uses and relates."""
    declarations = [{"kind": "module", "name": dotted(path), "line": 1}]

    return {"type": "file", "path": path, "declarations": declarations}
```

```python path=readers/python/yak_reader/protocol.py
"""The reader's session with the analyzer: its hello, each read, and the shutdown (yak-graph spec PROTO-1 to
PROTO-5).

Every message is one JSON object on one line, written as UTF-8 bytes ending in `\\n` whatever the
platform, and the analyzer's messages are read the same way (yak-graph Python spec PYR-3).
"""

import json
import traceback
from typing import BinaryIO, TextIO

from . import NAME, VERSION
from .project import read_project

PROTOCOL = 1
"""The protocol version the reader speaks (yak-graph spec PROTO-3)."""

EXTENSIONS = [".py"]
"""The extensions the reader reads (yak-graph Python spec PYR-6)."""

FILE_NAMES = ["pyproject.toml", "requirements*.txt"]
"""The file names the reader reads beside its extensions (yak-graph Python spec HOX-1, HOX-2a)."""


def hello() -> dict:
    """The reader's hello: the protocol versions it speaks, its name and version, and what it reads."""
    return {
        "type": "hello",
        "protocols": [PROTOCOL],
        "name": NAME,
        "version": VERSION,
        "extensions": EXTENSIONS,
        "fileNames": FILE_NAMES,
    }


def line(message: dict) -> bytes:
    """One message as the line that carries it: compact JSON, text as it is, UTF-8, ending in `\\n`."""
    return (json.dumps(message, ensure_ascii=False, separators=(",", ":")) + "\n").encode("utf-8")


def serve(source: BinaryIO, sink: BinaryIO, errors: TextIO) -> int:
    """Runs a session: answers the analyzer's hello, reads each project a `read` names, and ends on
    `shutdown` or when the input closes. A line that is not a message the protocol knows ends the
    session with a line on standard error and exit code 1."""
    for raw in source:
        if not raw.strip():
            continue

        try:
            text = raw.decode("utf-8").strip()
            message = json.loads(text)
        except ValueError as error:
            errors.write(f"a line from the analyzer is not a message: {error}\n")
            return 1

        kind = message.get("type") if isinstance(message, dict) else None

        if kind == "hello":
            send(sink, [hello()])
        elif kind == "read":
            send(sink, answer(message, errors))
        elif kind == "shutdown":
            return 0
        else:
            errors.write(f"a line from the analyzer is not a message the protocol knows: {text}\n")
            return 1

    return 0


def answer(message: dict, errors: TextIO) -> list[dict]:
    """Answers one `read`: the project's facts and `done`, or `failed` with one line saying why. A failure
    while reading one file is that file's, and never reaches here (yak-graph Python spec PYR-4)."""
    root = message.get("root")
    files = message.get("files")

    if not isinstance(root, str) or not isinstance(files, list) or not all(isinstance(f, str) for f in files):
        return [{"type": "failed", "reason": "the read request has no root or no files"}]

    try:
        return [*read_project(root, files), {"type": "done"}]
    except Exception as error:  # noqa: BLE001 - any failure outside a file's reading fails the read
        errors.write(traceback.format_exc())
        reason = (str(error).splitlines() or [""])[0] or type(error).__name__
        return [{"type": "failed", "reason": reason}]


def send(sink: BinaryIO, messages: list[dict]) -> None:
    """Writes messages to the analyzer, each on its line, and flushes them."""
    for message in messages:
        sink.write(line(message))

    sink.flush()
```

```python path=readers/python/yak_reader/source.py
"""Reading a project's files: only those whose real path is inside the project's root (yak-graph Python spec
PKG-2b), each Python file decoded as Python decodes it (PYR-5) and parsed with Python's own `ast` (PYR-1),
and a failure of any kind while reading one file said as that file's (PYR-2, PYR-4)."""

import ast
import io
import os
import platform
import tokenize


class Outside(Exception):
    """A file whose real path, through any link, is outside the project's root."""


OUTSIDE = "it was not read: its real path is outside the project"
"""The note on a file outside the project's root (yak-graph Python spec PKG-2b)."""


def real(root: str, path: str) -> str:
    """The real path of a file of the project, by its path from the root.

    Raises `Outside` when it is outside the root's real path, so it is never opened."""
    base = os.path.realpath(root)
    full = os.path.realpath(os.path.join(base, path))

    try:
        common = os.path.commonpath([os.path.normcase(base), os.path.normcase(full)])
    except ValueError as error:
        # On Windows, another drive.
        raise Outside(path) from error

    if common != os.path.normcase(base):
        raise Outside(path)

    return full


def load(root: str, path: str) -> bytes:
    """A file's bytes, by its path from the root, when its real path is inside the root."""
    with open(real(root, path), "rb") as handle:
        return handle.read()


def decode(data: bytes) -> str:
    """A Python file's text: in the encoding its first two lines declare, else UTF-8, with a byte-order mark
    honoured (yak-graph Python spec PYR-5)."""
    encoding, _ = tokenize.detect_encoding(io.BytesIO(data).readline)

    return data.decode(encoding)


def parse(root: str, path: str) -> ast.Module:
    """A Python file's syntax tree. Any failure raises, for `why` to say."""
    return ast.parse(decode(load(root, path)), filename=path)


def why(error: BaseException) -> str:
    """Why a file could not be read, in one line, with the Python version that tried (yak-graph Python spec
    PYR-2, PYR-4)."""
    text = (str(error).splitlines() or [""])[0].strip()
    said = f"{type(error).__name__}: {text}" if text else type(error).__name__

    return f"{said} (Python {platform.python_version()})"


def dotted(path: str) -> str:
    """A module's dotted name: its path from the project's root with `/` as `.`, `.py` dropped, and a final
    `__init__` dropped; a root `__init__.py` keeps the name `__init__` (yak-graph Python spec PYF-1a)."""
    parts = path.removesuffix(".py").split("/")

    if len(parts) > 1 and parts[-1] == "__init__":
        parts.pop()

    return ".".join(parts)
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python
```

Expected: OK, 12 tests.

- [ ] **Step 5: Commit**

```bash
git add .gitignore readers/python/main.py readers/python/tests/__init__.py readers/python/tests/projects.py readers/python/tests/test_session.py readers/python/tests/test_source.py readers/python/yak_reader/__init__.py readers/python/yak_reader/project.py readers/python/yak_reader/protocol.py readers/python/yak_reader/source.py
git commit -m "feat(python): add the python reader's session and file reading"
```

Expected: one commit, the hooks passing.

### Task 2: the packages a project publishes and needs

**Implements:** PKG-1, PKG-2, PKG-2a, PKG-2b, PKG-3

**Test:** `uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python`

**Files:**
- Create: `readers/python/tests/test_packages.py`
- Create: `readers/python/yak_reader/packages.py`
- Modify: `readers/python/yak_reader/project.py`

**Interfaces:**
- Consumes: `source.real`, `project.read_project`.
- Produces: `yak_reader.packages.{Packages, read_packages, is_package_file, normalised}`; a read's `published` and `depends` messages.

The root's `pyproject.toml` gives the package the project publishes, its top-level modules and its dependencies; requirements files give dependencies, following `-r` includes inside the project once each. Anything not read is noted, one note per file.

- [ ] **Step 1: Write the failing tests**

The packages' tests write `pyproject.toml` files with and without `[project]` or a build backend, setuptools' `where`, a `src/` layout, and requirements files with includes, editables, URLs, options and lines that cannot be read.

```python path=readers/python/tests/test_packages.py
"""A project's packages: what its root's `pyproject.toml` publishes and what it and its requirements files
depend on (yak-graph Python spec PKG-1, PKG-2, PKG-2a, PKG-2b, PKG-3)."""

import unittest

from tests.projects import facts
from yak_reader.packages import normalised


def dependency(name: str, version_range: str | None, file: str, line: int) -> dict:
    """A dependency's message."""
    return {
        "type": "dependency",
        "ecosystem": "python",
        "name": name,
        "range": version_range,
        "file": file,
        "line": line,
    }


def of(messages: list[dict], kind: str) -> list[dict]:
    """The messages of one type."""
    return [message for message in messages if message["type"] == kind]


PUBLISHING = """\
[build-system]
requires = ["setuptools"]
build-backend = "setuptools.build_meta"

[project]
name = "acme-shared"
version = "1.2.0"
dependencies = [
    "requests>=2.31",
    "Flask[async] >=3.0; python_version >= '3.11'",
]

[project.optional-dependencies]
test = ["pytest==8.0"]
"""


class PublishedTests(unittest.TestCase):
    def test_a_project_with_a_build_system_publishes_its_name_version_and_top_level_modules(self):
        messages = facts(
            {
                "pyproject.toml": PUBLISHING,
                "src/shared/__init__.py": "",
                "src/shared/models.py": "",
                "src/tool.py": "",
                "src/space/loose.py": "",
                "tests/test_x.py": "",
            }
        )

        self.assertEqual(
            of(messages, "published"),
            [
                {
                    "type": "published",
                    "ecosystem": "python",
                    "name": "acme-shared",
                    "version": "1.2.0",
                    "file": "pyproject.toml",
                    "line": 6,
                    "modules": ["src/shared", "src/tool.py"],
                }
            ],
        )
        self.assertEqual(
            of(messages, "dependency"),
            [
                dependency("requests", ">=2.31", "pyproject.toml", 9),
                dependency("Flask", ">=3.0", "pyproject.toml", 10),
                dependency("pytest", "==8.0", "pyproject.toml", 14),
            ],
        )

    def test_top_level_modules_come_from_setuptools_where_else_src_else_the_root(self):
        where = '[build-system]\n[project]\nname = "x"\ndynamic = ["version"]\n[tool.setuptools.packages.find]\nwhere = ["lib"]\n'
        cases = [
            (where, {"lib/a/__init__.py": "", "src/b/__init__.py": "", "c.py": ""}, ["lib/a"], "dynamic"),
            ('[build-system]\n[project]\nname = "x"\n', {"src/b/__init__.py": "", "c.py": ""}, ["src/b"], None),
            ('[build-system]\n[project]\nname = "x"\n', {"src/b/loose.py": "", "c.py": ""}, ["c.py"], None),
        ]

        for pyproject, sources, modules, version in cases:
            with self.subTest(modules=modules):
                [published] = of(facts({"pyproject.toml": pyproject, **sources}), "published")

                self.assertEqual((published["modules"], published["version"]), (modules, version))

    def test_a_project_with_no_build_system_publishes_nothing_but_depends(self):
        messages = facts({"pyproject.toml": '[project]\nname = "web"\ndependencies = ["flask"]\n'})

        self.assertEqual(of(messages, "published"), [])
        self.assertEqual(of(messages, "dependency"), [dependency("flask", None, "pyproject.toml", 3)])

    def test_a_pyproject_with_no_project_table_is_noted_with_its_build_backend(self):
        poetry = '[tool.poetry]\nname = "x"\n[build-system]\nbuild-backend = "poetry.core.masonry.api"\n'

        self.assertEqual(
            facts({"pyproject.toml": poetry}),
            [
                {
                    "type": "note",
                    "path": "pyproject.toml",
                    "text": "its package and dependencies were not read: it has no [project] table "
                    "(build backend: poetry.core.masonry.api)",
                }
            ],
        )

    def test_only_the_roots_pyproject_is_read_and_one_that_does_not_parse_is_said(self):
        messages = facts({"tools/pyproject.toml": PUBLISHING, "pyproject.toml": "[project\n"})

        self.assertEqual(messages[0]["text"], "only the project root's pyproject.toml is read")
        self.assertEqual(messages[1]["type"], "unparsed")


class RequirementsTests(unittest.TestCase):
    def test_reads_each_requirement_with_its_range_past_options_markers_hashes_and_extras(self):
        text = (
            "# pinned\n"
            "Flask==3.0.0  # web\n"
            "--index-url https://example.invalid/simple\n"
            "requests[socks] >= 2.0, < 3 ; python_version >= '3.11' \\\n"
            "    --hash=sha256:abc\n"
            "-c constraints.txt\n"
            "gunicorn\n"
        )

        self.assertEqual(
            of(facts({"app/requirements.txt": text}), "dependency"),
            [
                dependency("Flask", "==3.0.0", "app/requirements.txt", 2),
                dependency("requests", ">= 2.0, < 3", "app/requirements.txt", 4),
                dependency("gunicorn", None, "app/requirements.txt", 7),
            ],
        )

    def test_follows_an_include_inside_the_project_once_and_not_outside_it(self):
        messages = facts(
            {
                "requirements.txt": "-r base/common.txt\n--requirement=../outside.txt\n-r missing.txt\nflask\n",
                "base/common.txt": "-r ../requirements.txt\nrequests\n",
            },
            given=["requirements.txt"],
        )

        self.assertEqual(
            of(messages, "dependency"),
            [dependency("requests", None, "base/common.txt", 2), dependency("flask", None, "requirements.txt", 4)],
        )
        self.assertEqual(
            of(messages, "note"),
            [
                {
                    "type": "note",
                    "path": "requirements.txt",
                    "text": "an include outside the project was not followed: ../outside.txt; "
                    "an include that is not a file of the project was not followed: missing.txt",
                }
            ],
        )

    def test_an_editable_path_or_url_requirement_depends_on_the_name_it_gives_and_else_is_noted_once(self):
        text = (
            "-e ../shared\n"
            "-e git+https://example.invalid/acme/tools.git#egg=acme_tools\n"
            "shared @ file:../shared\n"
            "./local/pkg\n"
            "flask==\n"
            "!!!\n"
        )
        messages = facts({"requirements-dev.txt": text})

        self.assertEqual(
            of(messages, "dependency"),
            [
                dependency("acme_tools", None, "requirements-dev.txt", 2),
                dependency("shared", None, "requirements-dev.txt", 3),
            ],
        )
        self.assertEqual(
            of(messages, "note")[0]["text"],
            "a path or URL requirement names no package, so nothing is depended on through it; "
            "a line could not be read and was skipped",
        )


class NormalisingTests(unittest.TestCase):
    def test_normalises_a_name_as_pep_503_does(self):
        self.assertEqual(normalised("Acme_Shared..Models"), "acme-shared-models")
        self.assertNotEqual(normalised("acme-shared"), normalised("acmeshared"))


if __name__ == "__main__":
    unittest.main()
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python
```

Expected: FAILED (errors=1): `test_packages` cannot import `yak_reader.packages`.

- [ ] **Step 3: Write the code**

The code below, as the task's opening says.

```python path=readers/python/yak_reader/packages.py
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
```

```python edit path=readers/python/yak_reader/project.py
<<<<<<< find

import ast

from .source import OUTSIDE, Outside, dotted, parse, why


def read_project(root: str, files: list[str]) -> list[dict]:
    """The facts of a project's files given, as the reader's messages, in the order the files were given."""
    trees: dict[str, ast.Module] = {}
    said: dict[str, list[dict]] = {}

    for path in files:
        if not path.lower().endswith(".py"):
=======

import ast

from .packages import read_packages
from .source import OUTSIDE, Outside, dotted, parse, why


def read_project(root: str, files: list[str]) -> list[dict]:
    """The facts of a project's files given, as the reader's messages, in the order the files were given."""
    trees: dict[str, ast.Module] = {}
    packages = read_packages(root, files)
    said: dict[str, list[dict]] = dict(packages.said)

    for path in files:
        if not path.lower().endswith(".py"):
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python
```

Expected: OK, 21 tests.

- [ ] **Step 5: Commit**

```bash
git add readers/python/tests/test_packages.py readers/python/yak_reader/packages.py readers/python/yak_reader/project.py
git commit -m "feat(python): read the packages a python project publishes and needs"
```

Expected: one commit, the hooks passing.

### Task 3: the symbols Python files declare

**Implements:** PYF-1, PYF-1a

**Test:** `uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python`

**Files:**
- Create: `readers/python/tests/test_declarations.py`
- Modify: `readers/python/yak_reader/project.py`
- Create: `readers/python/yak_reader/scopes.py`
- Create: `readers/python/yak_reader/symbols.py`

**Interfaces:**
- Consumes: `source.parse`, `source.dotted`, `project.read_project`.
- Produces: `yak_reader.scopes.{Binding, Scope, Scopes, Binder}`, `yak_reader.symbols.{Symbol, Module, Index}`; a file's `declarations`.

Each module, class, function, method and name a module or class binds is declared once, at its first binding, with its namespace or its owner; the scopes record what each scope binds and whether once, for the later tasks.

- [ ] **Step 1: Write the failing tests**

The declarations' tests write modules, packages, classes with methods and attributes, decorated definitions, functions inside functions, and every kind of binding.

```python path=readers/python/tests/test_declarations.py
"""What a Python file declares (yak-graph Python spec PYF-1, PYF-1a), and which names are bound once (the
spec's Terms)."""

import ast
import textwrap
import unittest

from tests.projects import facts, file_of
from yak_reader.scopes import scopes_of


def declared(files: dict[str, str], path: str) -> list[tuple]:
    """A file's declarations, each as its kind, full name and line."""
    found = []

    for declaration in file_of(facts(files), path)["declarations"]:
        outer = declaration.get("within") or declaration.get("namespace")
        full = f"{outer}.{declaration['name']}" if outer else declaration["name"]
        found.append((declaration["kind"], full, declaration["line"]))

    return found


MODELS = """\
from dataclasses import dataclass
import os

BASE = "/api"
COUNT = 1
COUNT = 2
total = 0
total += 1
for item in []:
    pass
first, second = 1, 2


def helper():
    def inner():
        pass

    class Local:
        pass


class User:
    table = "users"

    class Meta:
        ordering = "name"

    def __init__(self, client):
        self.client = client
        self.name: str = ""

    def save(self):
        self.saved = True
        self.client = None

    @property
    def label(self):
        return self.name

    @label.setter
    def label(self, value):
        self.name = value


@dataclass
class Item:
    sku: str
    price: int = 0


if os.name == "nt":
    def run():
        pass
else:
    def run():
        pass
"""


class DeclarationTests(unittest.TestCase):
    def test_declares_modules_classes_functions_methods_names_and_instance_attributes(self):
        self.assertEqual(
            declared({"app/models.py": MODELS}, "app/models.py"),
            [
                ("module", "app.models", 1),
                ("member", "app.models.BASE", 4),
                ("member", "app.models.COUNT", 5),
                ("member", "app.models.total", 7),
                ("member", "app.models.item", 9),
                ("member", "app.models.first", 11),
                ("member", "app.models.second", 11),
                ("function", "app.models.helper", 14),
                ("type", "app.models.User", 22),
                ("member", "app.models.User.table", 23),
                ("type", "app.models.User.Meta", 25),
                ("member", "app.models.User.Meta.ordering", 26),
                ("member", "app.models.User.__init__", 28),
                ("member", "app.models.User.client", 29),
                ("member", "app.models.User.name", 30),
                ("member", "app.models.User.save", 32),
                ("member", "app.models.User.saved", 33),
                # A getter and its setter are one symbol, at the first `def`'s line.
                ("member", "app.models.User.label", 37),
                ("type", "app.models.Item", 46),
                ("member", "app.models.Item.sku", 47),
                ("member", "app.models.Item.price", 48),
                # A `def` in each branch is one function.
                ("function", "app.models.run", 52),
            ],
        )

    def test_a_module_level_symbol_has_the_module_as_its_namespace_and_a_member_its_owner_as_within(self):
        declarations = file_of(
            facts({"app/__init__.py": "def go():\n    pass\nX = 1\nclass A:\n    y = 2\n"}), "app/__init__.py"
        )["declarations"]

        self.assertEqual(
            declarations,
            [
                {"kind": "module", "name": "app", "line": 1},
                {"kind": "function", "name": "go", "namespace": "app", "line": 1},
                {"kind": "member", "name": "X", "within": "app", "line": 3},
                {"kind": "type", "name": "A", "namespace": "app", "line": 4},
                {"kind": "member", "name": "y", "within": "app.A", "line": 5},
            ],
        )

    def test_an_imported_name_is_not_declared_unless_it_is_also_assigned_and_then_at_its_first_binding(self):
        self.assertEqual(
            declared({"a.py": "import os\nfrom x import y\ny = 1\n"}, "a.py"),
            [("module", "a", 1), ("member", "a.y", 2)],
        )


class BoundOnceTests(unittest.TestCase):
    def once(self, source: str, name: str, function: bool = False) -> bool:
        """Whether a name is bound once in a module, or in its first function."""
        tree = ast.parse(textwrap.dedent(source))
        scopes = scopes_of(tree)
        scope = scopes.module

        if function:
            scope = scopes.of(next(node for node in tree.body if isinstance(node, ast.FunctionDef)))

        return scope.once(name) is not None

    def test_one_binding_of_each_kind_is_once(self):
        cases = [
            ("x = 1", "x"),
            ("x: int = 1", "x"),
            ("def x(): pass", "x"),
            ("class x: pass", "x"),
            ("import x", "x"),
            ("import x.y", "x"),
            ("from m import y as x", "x"),
            ("with open('f') as x: pass", "x"),
            ("if a:\n    x = 1", "x"),
        ]

        for source, name in cases:
            with self.subTest(source=source):
                self.assertTrue(self.once(source, name))

        self.assertTrue(self.once("def f(x):\n    return x", "x", function=True))

    def test_a_second_binding_or_a_spoiling_one_anywhere_is_not_once(self):
        cases = [
            "x = 1\nx = 2",
            "if a:\n    x = 1\nelse:\n    x = 2",
            "try:\n    import x\nexcept ImportError:\n    import y as x",
            "x = 1\nfor x in []: pass",
            "x = 1\n[x for x in []]\n(x := 2)",
            "x = 1\nx += 1",
            "x = 1\ndel x",
            "x = 1\ntry: pass\nexcept E as x: pass",
            "x, y = 1, 2",
            "x = 1\ndef f():\n    global x\n    x = 2",
            "x = 1\nmatch v:\n    case [x]: pass",
            "x = 1\nglobal x",
        ]

        for source in cases:
            with self.subTest(source=source):
                self.assertFalse(self.once(source, "x"))

    def test_a_comprehensions_own_target_does_not_spoil_the_modules_name(self):
        self.assertTrue(self.once("x = 1\n[x for x in []]", "x"))

    def test_a_function_reading_a_modules_name_through_global_without_binding_it_does_not_spoil_it(self):
        self.assertTrue(self.once("x = 1\ndef f():\n    global x\n    return x", "x"))


if __name__ == "__main__":
    unittest.main()
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python
```

Expected: FAILED (errors=1): `test_declarations` cannot import a file's declarations from the read.

- [ ] **Step 3: Write the code**

The code below, as the task's opening says.

```python edit path=readers/python/yak_reader/project.py
<<<<<<< find
import ast

from .packages import read_packages
from .source import OUTSIDE, Outside, dotted, parse, why


def read_project(root: str, files: list[str]) -> list[dict]:
=======
import ast

from .packages import read_packages
from .source import OUTSIDE, Outside, parse, why
from .symbols import Index, Module


def read_project(root: str, files: list[str]) -> list[dict]:
>>>>>>> replace
<<<<<<< find
        except Exception as error:  # noqa: BLE001 - a failure of any kind is the file's (PYR-4)
            said[path] = [{"type": "unparsed", "path": path, "reason": why(error)}]

    for path, tree in trees.items():
        try:
            said[path] = [file_facts(path, tree)]
        except Exception as error:  # noqa: BLE001 - a failure of any kind is the file's (PYR-4)
            said[path] = [{"type": "unparsed", "path": path, "reason": why(error)}]

    return [message for path in files for message in said.pop(path, [])]


def file_facts(path: str, tree: ast.Module) -> dict:
    """One Python file's facts: its module, and what it declares, uses and relates."""
    declarations = [{"kind": "module", "name": dotted(path), "line": 1}]

    return {"type": "file", "path": path, "declarations": declarations}
=======
        except Exception as error:  # noqa: BLE001 - a failure of any kind is the file's (PYR-4)
            said[path] = [{"type": "unparsed", "path": path, "reason": why(error)}]

    index = Index()

    for path, tree in list(trees.items()):
        try:
            index.add(path, tree)
        except Exception as error:  # noqa: BLE001 - a failure of any kind is the file's (PYR-4)
            said[path] = [{"type": "unparsed", "path": path, "reason": why(error)}]
            del trees[path]

    for path in trees:
        try:
            said[path] = [file_facts(index, index.modules[path])]
        except Exception as error:  # noqa: BLE001 - a failure of any kind is the file's (PYR-4)
            said[path] = [{"type": "unparsed", "path": path, "reason": why(error)}]

    return [message for path in files for message in said.pop(path, [])]


def file_facts(index: Index, module: Module) -> dict:
    """One Python file's facts: its module, and what it declares, uses and relates."""
    return {"type": "file", "path": module.path, "declarations": index.declarations(module)}
>>>>>>> replace
```

```python path=readers/python/yak_reader/scopes.py
"""The scopes of a Python file, and the names each binds: which are bound once, and how (yak-graph Python spec,
the Terms' "bound once").

A scope is a module, a class body, a function or a lambda, or a comprehension. A name is bound once in a scope
when exactly one binding in it gives the name, counting every branch: one `=` assignment to the plain name
(an annotated one with a value included), one `def` or `class`, one import, one `with ... as`, or a
function's parameter. A second binding of any of these kinds, or a `for` or comprehension target,
`except ... as`, `:=`, an augmented assignment, `del`, a target inside a tuple or list, a `match` capture, or
a `global` or `nonlocal` statement anywhere in the scope, spoils it. So does a function's `global` binding of
a module's name, and an assignment through a class (`Config.BASE = ...`) of a class's name, which the
project's index applies.
"""

import ast
from dataclasses import dataclass, field

FUNCTIONS = (ast.FunctionDef, ast.AsyncFunctionDef)
COMPREHENSIONS = (ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)


@dataclass
class Binding:
    """One binding of a name: its kind (`assign`, `def`, `class`, `import`, `with` or `param`), the node that
    gives it, its line, and the value and annotation it gives where it gives them."""

    kind: str
    node: ast.AST
    line: int
    value: ast.expr | None = None
    annotation: ast.expr | None = None


@dataclass
class Scope:
    """One scope and the names it binds."""

    node: ast.AST
    kind: str
    """`module`, `class`, `function` or `comprehension`."""
    parent: "Scope | None"
    bindings: dict[str, list[Binding]] = field(default_factory=dict)
    spoiled: dict[str, int] = field(default_factory=dict)
    """Each name bound in a way that is never once, with the first line it is bound on."""
    declares: set[str] = field(default_factory=set)
    """The names a spoiling binding gives a value, which a module or class declares (yak-graph Python spec
    PYF-1): a `for` target, `:=`, an augmented assignment, or a target inside a tuple or list."""
    globals: set[str] = field(default_factory=set)
    nonlocals: set[str] = field(default_factory=set)
    annotations: dict[str, ast.expr] = field(default_factory=dict)
    """Each name's annotation in the scope, from a parameter or an annotated name."""
    stars: list[ast.ImportFrom] = field(default_factory=list)
    """The scope's `from ... import *` statements."""
    instance: dict[str, list[Binding]] = field(default_factory=dict)
    """For a class, each attribute its methods assign through their first parameter, as `self.client`."""
    fields: dict[str, int] = field(default_factory=dict)
    """For a class, each name its body annotates with no value, as a dataclass field, with its line."""
    returns: list[ast.expr | None] = field(default_factory=list)
    """For a function, the value of each of its `return` statements, `None` for a bare one."""
    method_of: "Scope | None" = None
    """For a function defined directly in a class's body, that class's scope."""
    first: str | None = None
    """For a function, its first parameter's name, which a method's `self` or `cls` is."""

    def binds(self, name: str) -> bool:
        """Whether the scope binds a name at all, so a use of it in the scope is the scope's own."""
        return (
            name not in self.globals and name not in self.nonlocals and (name in self.bindings or name in self.spoiled)
        )

    def once(self, name: str) -> Binding | None:
        """The one binding of a name bound once in the scope, or nothing."""
        found = self.bindings.get(name, [])

        if len(found) != 1 or name in self.spoiled or name in self.globals or name in self.nonlocals:
            return None

        return found[0]

    def first_line(self, name: str) -> int:
        """The first line a name is bound on in the scope."""
        lines = [binding.line for binding in self.bindings.get(name, [])]

        if name in self.spoiled:
            lines.append(self.spoiled[name])

        return min(lines)

    def bind(self, name: str, binding: Binding) -> None:
        """Adds a binding of a name."""
        self.bindings.setdefault(name, []).append(binding)

    def spoil(self, name: str, line: int, declares: bool = False) -> None:
        """Marks a name bound in a way that is never once."""
        self.spoiled.setdefault(name, line)

        if declares:
            self.declares.add(name)


@dataclass
class Scopes:
    """A file's scopes: the module's, and each other by the node that makes it."""

    module: Scope
    by_node: dict[int, Scope] = field(default_factory=dict)
    through_globals: dict[str, int] = field(default_factory=dict)
    """Each module name a function binds through a `global` statement, with its line."""
    through_attributes: list[tuple[Scope, str, str, int]] = field(default_factory=list)
    """Each assignment to a name's attribute, as `Config.BASE = ...`: the scope, the name, the attribute and
    the line."""

    def of(self, node: ast.AST) -> Scope:
        """The scope a node makes."""
        return self.by_node[id(node)]


def scopes_of(tree: ast.Module) -> Scopes:
    """A file's scopes, with the names each binds."""
    module = Scope(tree, "module", None)
    found = Scopes(module, {id(tree): module})
    Binder(found, module).body(tree.body)

    for name, line in found.through_globals.items():
        module.spoil(name, line)

    return found


class Binder:
    """Walks one scope's statements, records what they bind, and starts a scope for each nested one."""

    def __init__(self, scopes: Scopes, scope: Scope):
        self.scopes = scopes
        self.scope = scope

    def body(self, statements: list[ast.stmt]) -> None:
        """Walks a list of statements."""
        for statement in statements:
            self.statement(statement)

    def statement(self, node: ast.stmt) -> None:
        """Records what one statement binds, and walks what it holds."""
        scope = self.scope

        if isinstance(node, FUNCTIONS):
            self.expressions([*node.decorator_list, *defaults(node.args), *annotations_of(node)])
            scope.bind(node.name, Binding("def", node, node.lineno))
            self.function(node)
        elif isinstance(node, ast.ClassDef):
            self.expressions([*node.decorator_list, *node.bases, *(keyword.value for keyword in node.keywords)])
            scope.bind(node.name, Binding("class", node, node.lineno))
            inner = self.start(node, "class")
            Binder(self.scopes, inner).body(node.body)
        elif isinstance(node, ast.Assign):
            self.expressions([node.value])

            for target in node.targets:
                self.target(target, node.lineno, node.value, None)
        elif isinstance(node, ast.AnnAssign):
            self.expressions([node.annotation, *([node.value] if node.value else [])])

            if isinstance(node.target, ast.Name):
                scope.annotations.setdefault(node.target.id, node.annotation)

                if node.value is not None:
                    scope.bind(node.target.id, Binding("assign", node, node.lineno, node.value, node.annotation))
                elif scope.kind == "class":
                    scope.fields.setdefault(node.target.id, node.lineno)
            else:
                self.target(node.target, node.lineno, node.value, node.annotation)
        elif isinstance(node, ast.AugAssign):
            self.expressions([node.value])

            if isinstance(node.target, ast.Name):
                scope.spoil(node.target.id, node.lineno, declares=True)
            else:
                self.expressions([node.target])
        elif isinstance(node, (ast.For, ast.AsyncFor)):
            self.expressions([node.iter])
            self.spoil_all(node.target, node.lineno, declares=True)
            self.body(node.body)
            self.body(node.orelse)
        elif isinstance(node, (ast.With, ast.AsyncWith)):
            for item in node.items:
                self.expressions([item.context_expr])

                if isinstance(item.optional_vars, ast.Name):
                    name = item.optional_vars.id
                    scope.bind(name, Binding("with", node, node.lineno, item.context_expr))
                elif item.optional_vars is not None:
                    self.spoil_all(item.optional_vars, node.lineno, declares=True)

            self.body(node.body)
        elif isinstance(node, (ast.Import, ast.ImportFrom)):
            self.imports(node)
        elif isinstance(node, (ast.Try, ast.TryStar)):
            self.body(node.body)

            for handler in node.handlers:
                self.expressions([handler.type] if handler.type else [])

                if handler.name:
                    scope.spoil(handler.name, handler.lineno)

                self.body(handler.body)

            self.body(node.orelse)
            self.body(node.finalbody)
        elif isinstance(node, ast.Delete):
            for target in node.targets:
                if isinstance(target, ast.Name):
                    scope.spoil(target.id, node.lineno)
                else:
                    self.expressions([target])
        elif isinstance(node, ast.Global):
            for name in node.names:
                scope.globals.add(name)
                scope.spoil(name, node.lineno)
        elif isinstance(node, ast.Nonlocal):
            for name in node.names:
                scope.nonlocals.add(name)
                scope.spoil(name, node.lineno)
        elif isinstance(node, ast.Return):
            scope.returns.append(node.value)
            self.expressions([node.value] if node.value else [])
        elif isinstance(node, ast.Match):
            self.expressions([node.subject])

            for case in node.cases:
                for inner in ast.walk(case.pattern):
                    if isinstance(inner, (ast.MatchAs, ast.MatchStar)) and inner.name:
                        scope.spoil(inner.name, case.pattern.lineno)
                    elif isinstance(inner, ast.MatchMapping) and inner.rest:
                        scope.spoil(inner.rest, case.pattern.lineno)

                self.expressions([case.guard] if case.guard else [])
                self.body(case.body)
        else:
            self.other(node)

    def other(self, node: ast.stmt) -> None:
        """Walks a statement that binds nothing itself: its expressions, and the statements it holds."""
        for _, value in ast.iter_fields(node):
            if isinstance(value, list) and value and isinstance(value[0], ast.stmt):
                self.body(value)
            elif isinstance(value, ast.expr):
                self.expressions([value])
            elif isinstance(value, list):
                self.expressions([item for item in value if isinstance(item, ast.expr)])

    def target(self, target: ast.expr, line: int, value: ast.expr | None, annotation: ast.expr | None) -> None:
        """Records an assignment's target: a plain name binds it, a tuple or list spoils each name in it, and
        an attribute is recorded for the class or instance it is assigned through."""
        scope = self.scope

        if isinstance(target, ast.Name):
            scope.bind(target.id, Binding("assign", target, line, value, annotation))
        elif isinstance(target, (ast.Tuple, ast.List, ast.Starred)):
            self.spoil_all(target, line, declares=True)
        elif isinstance(target, ast.Attribute):
            self.expressions([target.value])

            if isinstance(target.value, ast.Name):
                self.scopes.through_attributes.append((scope, target.value.id, target.attr, line))
                owner = scope.method_of

                if owner is not None and scope.first is not None and target.value.id == scope.first:
                    owner.instance.setdefault(target.attr, []).append(
                        Binding("assign", target, line, value, annotation)
                    )
        else:
            self.expressions([target])

    def spoil_all(self, target: ast.expr, line: int, declares: bool = False) -> None:
        """Spoils every plain name in a target, and walks the rest of it."""
        for inner in ast.walk(target):
            if isinstance(inner, ast.Name):
                self.scope.spoil(inner.id, line, declares)
            elif isinstance(inner, ast.Attribute):
                self.expressions([inner.value])

    def imports(self, node: ast.Import | ast.ImportFrom) -> None:
        """Records the names an import binds, and a `from ... import *`."""
        for alias in node.names:
            if alias.name == "*":
                self.scope.stars.append(node)
                continue

            name = alias.asname or (alias.name if isinstance(node, ast.ImportFrom) else alias.name.split(".")[0])
            self.scope.bind(name, Binding("import", node, node.lineno))

    def function(self, node: ast.FunctionDef | ast.AsyncFunctionDef | ast.Lambda) -> None:
        """Starts a function's scope with its parameters, and walks its body."""
        inner = self.start(node, "function")
        arguments = node.args
        every = [*arguments.posonlyargs, *arguments.args, *arguments.kwonlyargs]
        every += [argument for argument in (arguments.vararg, arguments.kwarg) if argument is not None]

        for argument in every:
            inner.bind(argument.arg, Binding("param", argument, argument.lineno, None, argument.annotation))

            if argument.annotation is not None:
                inner.annotations[argument.arg] = argument.annotation

        positional = [*arguments.posonlyargs, *arguments.args]

        if self.scope.kind == "class" and not isinstance(node, ast.Lambda):
            inner.method_of = self.scope
            static = any(decorator_name(decorator) == "staticmethod" for decorator in node.decorator_list)
            inner.first = positional[0].arg if positional and not static else None

        binder = Binder(self.scopes, inner)

        if isinstance(node, ast.Lambda):
            binder.expressions([node.body])
        else:
            binder.body(node.body)

        for name in inner.globals:
            if name in inner.bindings or name in inner.declares:
                self.scopes.through_globals.setdefault(name, node.lineno)

    def start(self, node: ast.AST, kind: str) -> Scope:
        """Starts a scope nested in this one."""
        inner = Scope(node, kind, self.scope)
        self.scopes.by_node[id(node)] = inner

        return inner

    def expressions(self, values: list[ast.expr | None]) -> None:
        """Walks expressions for the scopes they make (lambdas and comprehensions) and the names `:=` binds."""
        for value in values:
            if value is not None:
                self.expression(value)

    def expression(self, node: ast.expr) -> None:
        """Walks one expression."""
        if isinstance(node, ast.Lambda):
            self.expressions([*defaults(node.args)])
            self.function(node)
        elif isinstance(node, COMPREHENSIONS):
            inner = self.start(node, "comprehension")
            binder = Binder(self.scopes, inner)
            generators = node.generators
            self.expression(generators[0].iter)

            for index, generator in enumerate(generators):
                for name in ast.walk(generator.target):
                    if isinstance(name, ast.Name):
                        inner.spoil(name.id, generator.target.lineno)

                if index > 0:
                    binder.expression(generator.iter)

                binder.expressions(generator.ifs)

            if isinstance(node, ast.DictComp):
                binder.expressions([node.key, node.value])
            else:
                binder.expression(node.elt)
        elif isinstance(node, ast.NamedExpr):
            self.expression(node.value)
            outer = self.scope

            while outer.kind == "comprehension" and outer.parent is not None:
                outer = outer.parent

            outer.spoil(node.target.id, node.lineno, declares=True)

            if outer is not self.scope:
                self.scope.nonlocals.add(node.target.id)
        else:
            for child in ast.iter_child_nodes(node):
                if isinstance(child, ast.expr):
                    self.expression(child)
                elif isinstance(child, ast.comprehension):
                    self.expressions([child.target, child.iter, *child.ifs])
                elif isinstance(child, ast.keyword):
                    self.expression(child.value)
                elif isinstance(child, ast.arguments):
                    self.expressions(defaults(child))


def defaults(arguments: ast.arguments) -> list[ast.expr]:
    """A function's default values, which its enclosing scope evaluates."""
    return [*arguments.defaults, *(value for value in arguments.kw_defaults if value is not None)]


def annotations_of(node: ast.FunctionDef | ast.AsyncFunctionDef) -> list[ast.expr]:
    """A function's annotations, which its enclosing scope evaluates."""
    arguments = node.args
    every = [*arguments.posonlyargs, *arguments.args, *arguments.kwonlyargs, arguments.vararg, arguments.kwarg]
    found = [argument.annotation for argument in every if argument is not None and argument.annotation is not None]

    return found + ([node.returns] if node.returns is not None else [])


def decorator_name(node: ast.expr) -> str | None:
    """A decorator's last name, as `staticmethod` or `route`."""
    if isinstance(node, ast.Call):
        node = node.func

    if isinstance(node, ast.Name):
        return node.id

    if isinstance(node, ast.Attribute):
        return node.attr

    return None
```

```python path=readers/python/yak_reader/symbols.py
"""What a project's Python files declare (yak-graph Python spec PYF-1, PYF-1a): each module, by its dotted
name; each class, function and method, with nested classes inside their class; each name a module's or a
class's top level binds, by assignment or another binding that gives it a value; and each instance attribute
of a class, a field its body annotates or an attribute its methods assign through `self`.

A `def` or `class` name given more than once in one scope is one symbol, at its first line, with every
body its own. A function nested inside a function, and a class inside one, is part of it.
"""

import ast
from dataclasses import dataclass, field

from .scopes import Binding, Scope, Scopes, scopes_of
from .source import dotted

VALUED = ("assign", "with")
"""The binding kinds that give a name a value a module or a class declares."""


@dataclass
class Symbol:
    """A symbol a file declares."""

    full: str
    name: str
    kind: str
    """`module`, `function`, `type` or `member`."""
    line: int
    path: str
    namespace: str | None = None
    within: str | None = None
    nodes: list[ast.AST] = field(default_factory=list)
    """For a function, a class or a method, each `def` or `class` that gives it."""
    scopes: list[Scope] = field(default_factory=list)
    """For a class, its body's scope; for a function or a method, its own; one for each node."""
    members: dict[str, "Symbol"] = field(default_factory=dict)
    """For a module or a class, the symbols declared at its top level, by their names."""
    owner: "Symbol | None" = None
    """The module or class it is declared in."""
    binding: Binding | None = None
    """For a name, its one binding when it is bound once."""

    def declaration(self) -> dict:
        """The symbol's declaration, as the protocol writes it."""
        found = {"kind": self.kind, "name": self.name}

        if self.namespace is not None:
            found["namespace"] = self.namespace

        if self.within is not None:
            found["within"] = self.within

        found["line"] = self.line

        return found


@dataclass
class Module:
    """A Python file of the project: its tree, its scopes and its module's symbol."""

    path: str
    tree: ast.Module
    scopes: Scopes
    symbol: Symbol


@dataclass
class Index:
    """Every Python file of the project read, and every symbol they declare by its full name."""

    modules: dict[str, Module] = field(default_factory=dict)
    """Each module by its path from the root."""
    dotted: dict[str, Module] = field(default_factory=dict)
    """Each module by its dotted name, the first given of a name."""
    symbols: dict[str, Symbol] = field(default_factory=dict)

    def add(self, path: str, tree: ast.Module) -> Module:
        """Adds a file's module and its symbols."""
        name = dotted(path)
        symbol = Symbol(name, name, "module", 1, path)
        module = Module(path, tree, scopes_of(tree), symbol)
        self.modules[path] = module
        self.dotted.setdefault(name, module)
        self.symbols.setdefault(name, symbol)
        self.declare(module, module.scopes.module, symbol)

        return module

    def declare(self, module: Module, scope: Scope, owner: Symbol) -> None:
        """Declares the symbols a module's or a class's top level gives."""
        in_class = owner.kind == "type"

        for name in sorted(names_of(scope), key=lambda name: (scope.first_line(name), name)):
            bindings = scope.bindings.get(name, [])
            shaped = [binding for binding in bindings if binding.kind in ("def", "class")]
            valued = [binding for binding in bindings if binding.kind in VALUED] or name in scope.declares
            line = scope.first_line(name)

            if shaped:
                kind = "type" if shaped[0].kind == "class" else ("member" if in_class else "function")
                nodes = [binding.node for binding in shaped if binding.kind == shaped[0].kind]
                symbol = self.symbol(module, owner, name, kind, line)
                symbol.nodes = nodes
                symbol.scopes = [module.scopes.of(node) for node in nodes]

                if kind == "type":
                    for body in symbol.scopes:
                        self.declare(module, body, symbol)

                    self.attributes(module, symbol)
            elif valued:
                symbol = self.symbol(module, owner, name, "member", line)
                symbol.binding = scope.once(name)

        if in_class:
            for name, line in scope.fields.items():
                if name not in owner.members:
                    self.symbol(module, owner, name, "member", line)

    def attributes(self, module: Module, owner: Symbol) -> None:
        """Declares a class's instance attributes its methods assign through `self`, each at its first line."""
        assigned: dict[str, int] = {}

        for body in owner.scopes:
            for name, bindings in body.instance.items():
                line = min(binding.line for binding in bindings)
                assigned[name] = min(line, assigned.get(name, line))

        for name, line in sorted(assigned.items(), key=lambda item: item[1]):
            if name not in owner.members:
                self.symbol(module, owner, name, "member", line)

    def symbol(self, module: Module, owner: Symbol, name: str, kind: str, line: int) -> Symbol:
        """A new symbol declared in a module or a class."""
        at_top = owner.kind == "module"
        symbol = Symbol(
            f"{owner.full}.{name}",
            name,
            kind,
            line,
            module.path,
            namespace=owner.full if at_top and kind != "member" else None,
            within=None if at_top and kind != "member" else owner.full,
            owner=owner,
        )
        owner.members[name] = symbol
        self.symbols.setdefault(symbol.full, symbol)

        return symbol

    def declarations(self, module: Module) -> list[dict]:
        """A module's declarations, in source order."""
        found = [module.symbol]
        pending = list(module.symbol.members.values())

        while pending:
            symbol = pending.pop(0)
            found.append(symbol)
            pending.extend(symbol.members.values())

        return [symbol.declaration() for symbol in sorted(found, key=lambda symbol: symbol.line)]


def names_of(scope: Scope) -> list[str]:
    """The names a module's or a class's scope binds, other than by an import alone."""
    return [
        name
        for name in {*scope.bindings, *scope.declares}
        if name in scope.declares or any(binding.kind != "import" for binding in scope.bindings.get(name, []))
    ]
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python
```

Expected: OK, 28 tests.

- [ ] **Step 5: Commit**

```bash
git add readers/python/tests/test_declarations.py readers/python/yak_reader/project.py readers/python/yak_reader/scopes.py readers/python/yak_reader/symbols.py
git commit -m "feat(python): declare the symbols python files hold"
```

Expected: one commit, the hooks passing.

### Task 4: names and imports

**Implements:** PYF-2, PYF-3, PYF-8, PKG-4

**Test:** `uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python`

**Files:**
- Create: `readers/python/tests/test_names.py`
- Modify: `readers/python/yak_reader/project.py`
- Create: `readers/python/yak_reader/resolve.py`
- Modify: `readers/python/yak_reader/scopes.py`
- Modify: `readers/python/yak_reader/symbols.py`
- Create: `readers/python/yak_reader/uses.py`

**Interfaces:**
- Consumes: `symbols.Index`, `scopes.Scopes`, `packages.Packages.depended`.
- Produces: `yak_reader.resolve.Resolver` (with `name`, `imported`, `absolute`, `attribute_of`, `value`), `yak_reader.uses.Uses`; a file's `references` and its `extends` relations.

Every name and attribute is resolved by Python's scoping to a declaration of the project, a module outside it (the standard library or a dependency, with its module) or nothing; imports, relative and star ones included, give what they bind, and a class's project bases give `extends` relations.

- [ ] **Step 1: Write the failing tests**

The names' tests write imports of every form, a namespace package, names shadowed in each kind of scope, built-ins, a dependency's module and a missing name.

```python path=readers/python/tests/test_names.py
"""What a Python file's names, attributes and imports resolve to, and the relations of its classes (yak-graph
Python spec PYF-2, PYF-3, PYF-8)."""

import unittest

from tests.projects import facts, file_of


def references(files: dict[str, str], path: str) -> list[dict]:
    """A file's references."""
    return file_of(facts(files), path).get("references", [])


def exact(name: str, full: str, line: int, within: str | None = None) -> dict:
    """A reference to a symbol of the project."""
    found: dict = {} if within is None else {"within": within}
    found.update({"to": {"name": name, "full": full}, "line": line})

    return found


def outside(name: str, module: str, package: str | None, line: int, within: str | None = None) -> dict:
    """A reference to something outside the project, through an import."""
    found: dict = {} if within is None else {"within": within}
    to = {"name": name, "module": module}

    if package is not None:
        to["package"] = package

    found.update({"to": to, "line": line})

    return found


def unresolved(name: str, line: int, within: str | None = None) -> dict:
    """A reference the reader could not resolve."""
    found: dict = {} if within is None else {"within": within}
    found.update({"to": {"name": name}, "line": line})

    return found


class ImportTests(unittest.TestCase):
    def test_an_absolute_import_resolves_under_the_files_folder_the_folders_above_and_the_roots_src(self):
        files = {
            "app/views.py": "import helpers\nfrom models import User\nimport shared.tools as tools\n\ntools.run\nUser\n",
            "app/helpers.py": "",
            "models.py": "class User:\n    pass\n",
            "src/shared/__init__.py": "",
            "src/shared/tools.py": "def run():\n    pass\n",
        }

        self.assertEqual(
            references(files, "app/views.py"),
            [
                exact("helpers", "app.helpers", 1),
                exact("models.User", "models.User", 2),
                exact("shared.tools", "src.shared.tools", 3),
                exact("tools.run", "src.shared.tools.run", 5),
                exact("User", "models.User", 6),
            ],
        )

    def test_a_module_found_under_two_folders_or_also_in_the_standard_library_has_several_candidates(self):
        files = {
            "app/jobs.py": "import common\nimport email\n",
            "app/common.py": "",
            "common.py": "",
            "app/email/__init__.py": "",
        }

        self.assertEqual(
            references(files, "app/jobs.py"),
            [
                {"to": {"name": "common"}, "line": 1, "candidates": ["app.common", "common"]},
                {"to": {"name": "email"}, "line": 2, "candidates": ["app.email"]},
            ],
        )

    def test_a_relative_import_resolves_from_the_files_package_and_one_leading_nowhere_is_unresolved(self):
        files = {
            "app/api/views.py": "from . import forms\nfrom ..models import User\nfrom .missing import x\nfrom .... import y\n",
            "app/api/forms.py": "",
            "app/models.py": "class User:\n    pass\n",
        }

        self.assertEqual(
            references(files, "app/api/views.py"),
            [
                exact(".forms", "app.api.forms", 1),
                exact("..models.User", "app.models.User", 2),
                unresolved(".missing.x", 3),
                unresolved("....y", 4),
            ],
        )

    def test_an_import_found_in_no_folder_is_outside_named_with_the_standard_library_a_dependency_or_none(self):
        files = {
            "requirements.txt": "Flask-Login==0.6\nPyYAML\n",
            "app.py": "import os.path\nfrom flask_login import login_user\nimport yaml\n\nos.path.join\nlogin_user\n",
        }

        self.assertEqual(
            references(files, "app.py"),
            [
                outside("os.path", "os.path", "stdlib", 1),
                outside("flask_login.login_user", "flask_login", "Flask-Login", 2),
                # The import's name is never guessed into a package's name.
                outside("yaml", "yaml", None, 3),
                outside("os.path.join", "os", "stdlib", 5),
                outside("flask_login.login_user", "flask_login", "Flask-Login", 6),
            ],
        )

    def test_a_member_of_a_module_also_in_the_standard_library_or_given_by_an_outside_star_import_is_not_counted(self):
        files = {
            "app/jobs.py": "import json\nfrom app import helpers\n\njson.dumps\njson.mine\nhelpers.walk\nhelpers.gone\n",
            "app/json.py": "def mine():\n    pass\n",
            "app/helpers.py": "from os import *\n",
        }
        found = references(files, "app/jobs.py")

        self.assertEqual(
            found[2:],
            [
                # The standard library's `json` may be the one loaded, so its `dumps` is no unresolved name.
                {"to": {"name": "json.mine"}, "line": 5, "candidates": ["app.json.mine"]},
                outside("os.walk", "os", "stdlib", 6),
                outside("os.gone", "os", "stdlib", 7),
            ],
        )

    def test_a_namespace_package_is_no_module_but_holds_modules(self):
        files = {"app.py": "import space\nfrom space import loose\n", "space/loose.py": ""}

        self.assertEqual(references(files, "app.py"), [exact("space.loose", "space.loose", 2)])

    def test_a_name_imported_in_two_places_has_each_as_a_candidate(self):
        files = {
            "app/jobs.py": "try:\n    from app.fast import run\nexcept ImportError:\n    from app.slow import run\n\nrun\n",
            "app/fast.py": "def run():\n    pass\n",
            "app/slow.py": "def run():\n    pass\n",
        }

        self.assertEqual(
            references(files, "app/jobs.py")[-1],
            {"to": {"name": "run"}, "line": 6, "candidates": ["app.fast.run", "app.slow.run"]},
        )

    def test_follows_a_name_a_package_imports_and_a_star_import(self):
        files = {
            "app/__init__.py": "from .models import User\n",
            "app/models.py": "class User:\n    pass\n",
            "app/views.py": "from app import User\nfrom app.models import *\n\nUser\n",
        }

        self.assertEqual(
            references(files, "app/views.py"),
            [
                exact("app.User", "app.models.User", 1),
                exact("app.models", "app.models", 2),
                exact("User", "app.models.User", 4),
            ],
        )


class NameTests(unittest.TestCase):
    def test_a_use_is_in_its_function_method_or_class_and_a_decorators_in_what_it_decorates(self):
        files = {
            "app/jobs.py": (
                "from app.tools import mark, Base, size\n\n\n"
                "@mark\n"
                "def run(limit=size):\n"
                "    def inner():\n"
                "        return mark\n"
                "    return inner\n\n\n"
                "class Job(Base):\n"
                "    kind = size\n\n"
                "    def go(self):\n"
                "        return mark\n"
            ),
            "app/tools.py": "def mark(f):\n    return f\nclass Base:\n    pass\nsize = 1\n",
        }
        found = references(files, "app/jobs.py")

        self.assertEqual(
            found[3:],
            [
                exact("mark", "app.tools.mark", 4, "app.jobs.run"),
                exact("size", "app.tools.size", 5, "app.jobs.run"),
                # A function nested in a function is part of it.
                exact("mark", "app.tools.mark", 7, "app.jobs.run"),
                exact("Base", "app.tools.Base", 11, "app.jobs.Job"),
                exact("size", "app.tools.size", 12, "app.jobs.Job"),
                exact("mark", "app.tools.mark", 15, "app.jobs.Job.go"),
            ],
        )

    def test_a_builtin_is_outside_named_with_the_standard_library_and_an_unknown_name_is_unresolved(self):
        files = {"app.py": "def run(items):\n    print(len(items), __name__, missing)\n"}

        self.assertEqual(
            references(files, "app.py"),
            [
                {"within": "app.run", "to": {"name": "print", "package": "stdlib"}, "line": 2},
                {"within": "app.run", "to": {"name": "len", "package": "stdlib"}, "line": 2},
                unresolved("missing", 2, "app.run"),
            ],
        )

    def test_a_local_name_shadows_the_modules_and_a_class_body_is_not_seen_from_its_methods(self):
        files = {
            "app.py": (
                "limit = 1\n\n"
                "def run(limit):\n"
                "    return limit\n\n"
                "class Job:\n"
                "    limit = 2\n\n"
                "    def go(self):\n"
                "        return limit\n"
            )
        }

        self.assertEqual(references(files, "app.py"), [exact("limit", "app.limit", 10, "app.Job.go")])

    def test_an_attribute_of_a_module_or_class_is_one_use_and_a_missing_member_is_unresolved(self):
        files = {
            "app/views.py": "import app.models as models\n\nmodels.Config.BASE\nmodels.Config.GONE\nmodels.gone\n",
            "app/models.py": "class Config:\n    BASE = '/api'\n",
        }

        self.assertEqual(
            references(files, "app/views.py"),
            [
                exact("app.models", "app.models", 1),
                exact("models.Config.BASE", "app.models.Config.BASE", 3),
                unresolved("models.Config.GONE", 4),
                unresolved("models.gone", 5),
            ],
        )


class RelationTests(unittest.TestCase):
    def test_a_class_extends_each_base_class_of_the_project(self):
        files = {
            "app/models.py": "from app.base import Base\nimport abc\n\nclass User(Base, abc.ABC):\n    pass\n",
            "app/base.py": "class Base:\n    pass\n",
        }

        self.assertEqual(
            file_of(facts(files), "app/models.py")["relations"],
            [{"from": "app.models.User", "to": {"name": "Base", "full": "app.base.Base"}}],
        )


if __name__ == "__main__":
    unittest.main()
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python
```

Expected: FAILED (failures=11, errors=2): the read has no references yet.

- [ ] **Step 3: Write the code**

The code below, as the task's opening says.

```python edit path=readers/python/yak_reader/project.py
<<<<<<< find

from .packages import read_packages
from .source import OUTSIDE, Outside, parse, why
from .symbols import Index, Module


def read_project(root: str, files: list[str]) -> list[dict]:
=======

from .packages import read_packages
from .source import OUTSIDE, Outside, parse, why
from .resolve import Resolver
from .symbols import Index, Module
from .uses import Uses


def read_project(root: str, files: list[str]) -> list[dict]:
>>>>>>> replace
<<<<<<< find
            said[path] = [{"type": "unparsed", "path": path, "reason": why(error)}]
            del trees[path]

    for path in trees:
        try:
            said[path] = [file_facts(index, index.modules[path])]
        except Exception as error:  # noqa: BLE001 - a failure of any kind is the file's (PYR-4)
            said[path] = [{"type": "unparsed", "path": path, "reason": why(error)}]

    return [message for path in files for message in said.pop(path, [])]


def file_facts(index: Index, module: Module) -> dict:
    """One Python file's facts: its module, and what it declares, uses and relates."""
    return {"type": "file", "path": module.path, "declarations": index.declarations(module)}
=======
            said[path] = [{"type": "unparsed", "path": path, "reason": why(error)}]
            del trees[path]

    resolver = Resolver(index, packages.depended)

    for path in trees:
        try:
            said[path] = [file_facts(resolver, index.modules[path])]
        except Exception as error:  # noqa: BLE001 - a failure of any kind is the file's (PYR-4)
            said[path] = [{"type": "unparsed", "path": path, "reason": why(error)}]

    return [message for path in files for message in said.pop(path, [])]


def file_facts(resolver: Resolver, module: Module) -> dict:
    """One Python file's facts: its module, and what it declares, uses and relates."""
    uses = Uses(resolver, module).run()

    return {
        "type": "file",
        "path": module.path,
        "declarations": resolver.index.declarations(module),
        "references": uses.references,
        "relations": uses.relations,
    }
>>>>>>> replace
```

```python path=readers/python/yak_reader/resolve.py
"""What a name or an attribute in a Python file resolves to, and what value it holds (yak-graph Python spec
PYF-2, PYF-3).

A name resolves as Python looks it up: the function's own names, then each enclosing function's, then the
module's, then the built-ins. An absolute import resolves under the importing file's own folder, each folder
above it up to the project's root, and the root's `src/`: found under one, it is exact; under several, or
also in the standard library, it has several candidates. One found in none is outside the project, named with
the standard library, a package the project depends on, or no package. A relative import resolves from the
importing file's package, and one that leads to no file of the project is unresolved.
"""

import ast
import builtins
import posixpath
import sys
from dataclasses import dataclass

from .packages import normalised
from .scopes import Scope
from .symbols import Index, Module, Symbol

BUILTINS = frozenset(dir(builtins))
"""The names the running Python's `builtins` module holds."""

STDLIB = frozenset(sys.stdlib_module_names)
"""The running Python's standard library's top-level modules."""

KNOWN = frozenset(
    {
        "__name__",
        "__file__",
        "__doc__",
        "__package__",
        "__spec__",
        "__loader__",
        "__path__",
        "__builtins__",
        "__dict__",
        "__annotations__",
        "__module__",
        "__qualname__",
        "__class__",
    }
)
"""The names Python gives a module, a class body or a method without a binding; they name nothing to link."""


@dataclass(frozen=True)
class Sym:
    """A symbol of the project: a module, a function, a class, or a member."""

    symbol: Symbol


@dataclass(frozen=True)
class Folder:
    """A folder of the project holding modules with no `__init__.py`: a namespace package, no module itself."""

    path: str


@dataclass(frozen=True)
class Ext:
    """Something outside the project, by its full dotted name as imported, the module the import names, and
    its package; `instance` when it is a call's result rather than what the import names."""

    name: str
    module: str
    package: str | None
    instance: bool = False


@dataclass(frozen=True)
class Several:
    """What an import found in more than one place: each of the project's, and whether one more is outside the
    project, as the standard library's module of the same name (yak-graph Python spec PYF-3)."""

    found: tuple["Sym | Folder", ...]
    outside: bool


@dataclass(frozen=True)
class Builtin:
    """A name the built-ins hold."""

    name: str


@dataclass(frozen=True)
class Lit:
    """A value known not to be the project's: a literal, or a built-in's result."""


@dataclass(frozen=True)
class Unknown:
    """A value whose origin the reader cannot work out."""


@dataclass(frozen=True)
class Missing:
    """A name no binding, import or built-in gives, or an import that leads to no file of the project."""


@dataclass(frozen=True)
class Local:
    """A function's own name, a parameter or a local, which names no symbol."""


Value = Sym | Folder | Ext | Several | Builtin | Lit | Unknown | Missing | Local

UNKNOWN = Unknown()
LITERAL = Lit()
MISSING = Missing()
LOCAL = Local()


@dataclass(frozen=True)
class Context:
    """Where an expression is: its module and its scope."""

    module: Module
    scope: Scope


@dataclass
class Found:
    """What a name or an attribute resolves to (`refers`, the reference it makes, or nothing) and the value it
    holds."""

    refers: Value | None
    holds: Value


class Resolver:
    """Resolves names and attributes across a project's modules."""

    def __init__(self, index: Index, depended: dict[str, str]):
        self.index = index
        self.depended = depended
        self.folders: set[str] = set()
        self.busy: set[int] = set()

        for path in index.modules:
            parts = path.split("/")[:-1]

            for end in range(1, len(parts) + 1):
                self.folders.add("/".join(parts[:end]))

    def name(self, name: str, context: Context) -> Found:
        """What a name used in a scope resolves to."""
        if name in KNOWN:
            return Found(None, UNKNOWN)

        scope = context.scope

        if name in scope.globals and scope.kind != "module":
            scope = context.module.scopes.module

        if scope.binds(name):
            return self.bound(name, Context(context.module, scope))

        outer = scope.parent

        while outer is not None:
            # A class's names are seen only in its own body.
            if outer.kind != "class" and outer.binds(name):
                return self.bound(name, Context(context.module, outer))

            outer = outer.parent

        star = self.starred(name, context.module)

        if star is not None:
            return star

        if name in BUILTINS:
            return Found(Builtin(name), Builtin(name))

        return Found(MISSING, MISSING)

    def bound(self, name: str, context: Context) -> Found:
        """What a name a scope binds resolves to. A name only imports give names what they import: one import's
        target, or, for imports in more than one place, each of them as a candidate (yak-graph Python spec
        PYF-1)."""
        scope = context.scope
        bindings = scope.bindings.get(name, [])

        if bindings and name not in scope.spoiled and all(binding.kind == "import" for binding in bindings):
            found = [self.imported(name, binding.node, context.module) for binding in bindings]
            value = found[0] if len(found) == 1 else several(found)

            return Found(value, self.held(value))

        if scope.kind in ("function", "comprehension"):
            return Found(LOCAL, UNKNOWN)

        owner = self.owner(context)
        symbol = owner.members.get(name) if owner is not None else None

        if symbol is None:
            return Found(LOCAL, UNKNOWN)

        return Found(Sym(symbol), self.held(Sym(symbol)))

    def owner(self, context: Context) -> Symbol | None:
        """The module or class a module's or a class's scope declares its symbols in."""
        if context.scope.kind == "module":
            return context.module.symbol

        return self.index.scope_symbols.get(id(context.scope))

    def held(self, value: Value) -> Value:
        """The value a symbol or what an import names holds: a name bound once holds what its one binding
        gives, and any other name nothing known."""
        if isinstance(value, Sym) and value.symbol.kind == "member" and not value.symbol.nodes:
            binding = value.symbol.binding

            if binding is None or binding.value is None:
                return UNKNOWN

            module = self.index.modules[value.symbol.path]
            scope = module.scopes.module if value.symbol.owner.kind == "module" else value.symbol.owner.scopes[0]

            return self.evaluate(binding.value, Context(module, scope))

        return value

    def starred(self, name: str, module: Module) -> Found | None:
        """A name a module's `from ... import *` may give: the project module's that declares it, or what an
        import from outside the project may hold."""
        for node in module.scopes.module.stars:
            found = self.module_of(node, module)

            if isinstance(found, Sym) and found.symbol.kind == "module":
                member = self.member(found.symbol, name)

                if member is not None:
                    return Found(member, self.held(member))
            elif isinstance(found, Ext):
                outside = self.attribute_of(found, name)
                return Found(outside, outside)

        return None

    def imported(self, name: str, node: ast.Import | ast.ImportFrom, module: Module) -> Value:
        """What the name an import binds names."""
        for alias in node.names:
            if isinstance(node, ast.Import):
                if alias.asname == name:
                    return self.absolute(alias.name, module.path)

                if alias.asname is None and alias.name.split(".")[0] == name:
                    # `import a.b` binds `a`; a use reaches `a.b` through it.
                    return self.absolute(name, module.path)
            elif (alias.asname or alias.name) == name:
                return self.attribute_of(self.module_of(node, module), alias.name)

        return MISSING

    def module_of(self, node: ast.ImportFrom, module: Module) -> Value:
        """The module a `from ... import` names."""
        if node.level == 0:
            return self.absolute(node.module or "", module.path)

        folder = posixpath.dirname(module.path)

        for _ in range(node.level - 1):
            if not folder:
                return MISSING

            folder = posixpath.dirname(folder)

        if not node.module:
            return self.at(folder) if folder else self.at_root()

        found = self.at(posixpath.join(folder, *node.module.split(".")) if folder else "/".join(node.module.split(".")))

        return MISSING if found is None else found

    def at_root(self) -> Value:
        """The project's root as a package: its `__init__.py`, or a folder."""
        module = self.index.modules.get("__init__.py")

        return Sym(module.symbol) if module is not None else Folder("")

    def at(self, path: str) -> Sym | Folder | None:
        """The module or namespace package at a path from the root, written with no `.py`."""
        for file in (f"{path}.py", f"{path}/__init__.py"):
            module = self.index.modules.get(file)

            if module is not None:
                return Sym(module.symbol)

        if path in self.folders:
            return Folder(path)

        return None

    def absolute(self, dotted: str, path: str) -> Value:
        """What an absolute import of a dotted name names, from a file (yak-graph Python spec PYF-3)."""
        parts = dotted.split(".")
        found: list[Sym | Folder] = []

        for folder in search_folders(path):
            place = self.at("/".join([*([folder] if folder else []), *parts]))

            if place is not None and place not in found:
                found.append(place)

        stdlib = parts[0] in STDLIB

        if not found:
            return self.outside(dotted)

        if len(found) == 1 and not stdlib:
            return found[0]

        return Several(tuple(found), stdlib)

    def outside(self, dotted: str) -> Ext:
        """An import outside the project, named with the standard library, a package depended on, or none."""
        first = dotted.split(".")[0]

        package = "stdlib" if first in STDLIB else self.depended.get(normalised(first))

        return Ext(dotted, dotted, package)

    def attribute_of(self, base: Value, name: str) -> Value:
        """What an attribute of a module, a namespace package, a class or something outside the project names."""
        if isinstance(base, Sym):
            if base.symbol.kind in ("module", "type"):
                found = self.member(base.symbol, name)

                if found is None and base.symbol.kind == "module":
                    star = self.starred(name, self.index.modules[base.symbol.path])
                    found = star.refers if star is not None else None

                return MISSING if found is None else found

            return UNKNOWN

        if isinstance(base, Folder):
            found = self.at(f"{base.path}/{name}" if base.path else name)
            return MISSING if found is None else found

        if isinstance(base, Ext):
            dotted = f"{base.name}.{name}"
            return Ext(dotted, base.module, base.package, base.instance)

        if isinstance(base, Several):
            return self.attribute_of_several(base, name)

        if isinstance(base, (Missing, Lit)):
            return base

        return UNKNOWN

    def attribute_of_several(self, base: Several, name: str) -> Value:
        """An attribute of what an import found in several places: each place of the project that has it, as a
        candidate; else what is outside the project, which may have it; else unresolved."""
        found = [self.attribute_of(place, name) for place in base.found]
        inside = tuple(value for value in found if isinstance(value, (Sym, Folder)))
        outside = base.outside or any(isinstance(value, (Ext, Unknown)) for value in found)

        if inside:
            return Several(inside, outside)

        external = next((value for value in found if isinstance(value, Ext)), None)

        if external is not None:
            return external

        return UNKNOWN if outside else MISSING

    def member(self, owner: Symbol, name: str) -> Value | None:
        """A module's or a class's member of a name: one it declares, a name a module imports, or a module's
        submodule."""
        if owner.kind == "type":
            symbol = owner.members.get(name)
            return Sym(symbol) if symbol is not None else None

        module = self.index.modules[owner.path]
        symbol = owner.members.get(name)

        if symbol is not None:
            return Sym(symbol)

        bindings = module.scopes.module.bindings.get(name, [])

        if len(bindings) == 1 and bindings[0].kind == "import" and id(bindings[0].node) not in self.busy:
            self.busy.add(id(bindings[0].node))

            try:
                return self.imported(name, bindings[0].node, module)
            finally:
                self.busy.discard(id(bindings[0].node))

        if module.path.endswith("__init__.py"):
            return self.at(f"{posixpath.dirname(module.path)}/{name}" if "/" in module.path else name)

        return None

    def evaluate(self, node: ast.expr, context: Context) -> Value:
        """The value an expression holds, where the reader can tell."""
        if id(node) in self.busy:
            return UNKNOWN

        self.busy.add(id(node))

        try:
            return self.value(node, context)
        finally:
            self.busy.discard(id(node))

    def value(self, node: ast.expr, context: Context) -> Value:
        """The value an expression holds."""
        if isinstance(node, ast.Name):
            return self.name(node.id, context).holds

        if isinstance(node, ast.Attribute):
            base = self.evaluate(node.value, context)
            return self.held(self.attribute_of(base, node.attr))

        if isinstance(node, ast.Call):
            return self.called(self.evaluate(node.func, context))

        if isinstance(node, (ast.Constant, ast.JoinedStr, ast.List, ast.Tuple, ast.Dict, ast.Set)):
            return LITERAL

        if isinstance(node, (ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)):
            return LITERAL

        return UNKNOWN

    def called(self, callee: Value) -> Value:
        """The value a call's result holds."""
        if isinstance(callee, Ext):
            return Ext(callee.name, callee.module, callee.package, True)

        if isinstance(callee, Builtin):
            return LITERAL

        return UNKNOWN


def search_folders(path: str) -> list[str]:
    """The folders an absolute import from a file is looked for under: its own folder, each folder above it
    up to the root, and the root's `src/` (yak-graph Python spec PYF-3)."""
    folders = []
    folder = posixpath.dirname(path)

    while True:
        folders.append(folder)

        if not folder:
            break

        folder = posixpath.dirname(folder)

    if "src" not in folders:
        folders.append("src")

    return folders


def several(found: list[Value]) -> Value:
    """What a name imports in more than one place gives: each of the project's targets as a candidate, with
    one more outside the project when an import leads outside it; what is outside the project alone when
    every import does."""
    inside: list[Sym | Folder] = []

    for value in found:
        for place in value.found if isinstance(value, Several) else (value,):
            if isinstance(place, (Sym, Folder)) and place not in inside:
                inside.append(place)

    if not inside:
        return found[0]

    outside = any(isinstance(value, Ext) or (isinstance(value, Several) and value.outside) for value in found)

    return Several(tuple(inside), outside)
```

```python edit path=readers/python/yak_reader/scopes.py
<<<<<<< find
COMPREHENSIONS = (ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)


@dataclass
class Binding:
    """One binding of a name: its kind (`assign`, `def`, `class`, `import`, `with` or `param`), the node that
    gives it, its line, and the value and annotation it gives where it gives them."""
=======
COMPREHENSIONS = (ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)


@dataclass(eq=False)
class Binding:
    """One binding of a name: its kind (`assign`, `def`, `class`, `import`, `with` or `param`), the node that
    gives it, its line, and the value and annotation it gives where it gives them."""
>>>>>>> replace
<<<<<<< find
    line: int
    value: ast.expr | None = None
    annotation: ast.expr | None = None


@dataclass
class Scope:
    """One scope and the names it binds."""

=======
    line: int
    value: ast.expr | None = None
    annotation: ast.expr | None = None
    scope: "Scope | None" = None
    """For an instance attribute, the method's scope that assigns it."""


@dataclass(eq=False)
class Scope:
    """One scope and the names it binds."""

>>>>>>> replace
<<<<<<< find

                if owner is not None and scope.first is not None and target.value.id == scope.first:
                    owner.instance.setdefault(target.attr, []).append(
                        Binding("assign", target, line, value, annotation)
                    )
        else:
            self.expressions([target])
=======

                if owner is not None and scope.first is not None and target.value.id == scope.first:
                    owner.instance.setdefault(target.attr, []).append(
                        Binding("assign", target, line, value, annotation, scope)
                    )
        else:
            self.expressions([target])
>>>>>>> replace
```

```python edit path=readers/python/yak_reader/symbols.py
<<<<<<< find
"""The binding kinds that give a name a value a module or a class declares."""


@dataclass
class Symbol:
    """A symbol a file declares."""

    full: str
    name: str
=======
"""The binding kinds that give a name a value a module or a class declares."""


@dataclass(eq=False)
class Symbol:
    """A symbol a file declares; two are the same only when they are one."""

    full: str
    name: str
>>>>>>> replace
<<<<<<< find
    dotted: dict[str, Module] = field(default_factory=dict)
    """Each module by its dotted name, the first given of a name."""
    symbols: dict[str, Symbol] = field(default_factory=dict)

    def add(self, path: str, tree: ast.Module) -> Module:
        """Adds a file's module and its symbols."""
=======
    dotted: dict[str, Module] = field(default_factory=dict)
    """Each module by its dotted name, the first given of a name."""
    symbols: dict[str, Symbol] = field(default_factory=dict)
    node_symbols: dict[int, Symbol] = field(default_factory=dict)
    """Each symbol a `def` or `class` gives, by the node."""
    scope_symbols: dict[int, Symbol] = field(default_factory=dict)
    """Each class, by its body's scope."""

    def add(self, path: str, tree: ast.Module) -> Module:
        """Adds a file's module and its symbols."""
>>>>>>> replace
<<<<<<< find
                symbol.nodes = nodes
                symbol.scopes = [module.scopes.of(node) for node in nodes]

                if kind == "type":
                    for body in symbol.scopes:
                        self.declare(module, body, symbol)

                    self.attributes(module, symbol)
=======
                symbol.nodes = nodes
                symbol.scopes = [module.scopes.of(node) for node in nodes]

                for node in nodes:
                    self.node_symbols[id(node)] = symbol

                if kind == "type":
                    for body in symbol.scopes:
                        self.scope_symbols[id(body)] = symbol
                        self.declare(module, body, symbol)

                    self.attributes(module, symbol)
>>>>>>> replace
```

```python path=readers/python/yak_reader/uses.py
"""What a Python file uses: each name, attribute, call and decorator use, from the symbol it is in to what it
resolves to, and each class's relation to the classes it extends (yak-graph Python spec PYF-2, PYF-3, PYF-8).

A use is in the innermost symbol around it: a method, a function, or a class's body; a function nested in a
function is part of it, and a decorator, a default value or an annotation of a `def` or `class` is in what it
decorates. A use at a module's top level is outside every symbol. An attribute of a module, a class or
something outside the project is one use, of what the attribute names; an attribute of a value is a use of
the value and one of the attribute.
"""

import ast
from dataclasses import dataclass, field

from .resolve import (
    LOCAL,
    UNKNOWN,
    Builtin,
    Context,
    Ext,
    Folder,
    Missing,
    Resolver,
    Several,
    Sym,
    Value,
)
from .scopes import COMPREHENSIONS, FUNCTIONS
from .symbols import Module


@dataclass
class Resolved:
    """A name or an attribute chain: what it refers to, the value it holds, how it is written, and the
    references of its parts to report before its own."""

    refers: Value | None
    holds: Value
    written: str
    before: list[dict] = field(default_factory=list)


class Uses:
    """Walks one module and gathers its references and relations."""

    def __init__(self, resolver: Resolver, module: Module):
        self.resolver = resolver
        self.module = module
        self.references: list[dict] = []
        self.relations: list[dict] = []

    def run(self) -> "Uses":
        """Walks the module."""
        self.body(self.module.tree.body, Context(self.module, self.module.scopes.module), None)

        return self

    def body(self, statements: list[ast.stmt], context: Context, within: str | None) -> None:
        """Walks statements."""
        for statement in statements:
            self.statement(statement, context, within)

    def statement(self, node: ast.stmt, context: Context, within: str | None) -> None:
        """Walks one statement."""
        if isinstance(node, (*FUNCTIONS, ast.ClassDef)):
            self.definition(node, context, within)
        elif isinstance(node, (ast.Import, ast.ImportFrom)):
            self.imports(node, context, within)
        else:
            for child in ast.iter_child_nodes(node):
                if isinstance(child, ast.stmt):
                    self.statement(child, context, within)
                elif isinstance(child, ast.expr):
                    self.expression(child, context, within)
                else:
                    self.parts(child, context, within)

    def parts(self, node: ast.AST, context: Context, within: str | None) -> None:
        """Walks what a statement's other parts hold: an `except` clause, a `with` item, a `match` case."""
        for child in ast.iter_child_nodes(node):
            if isinstance(child, ast.stmt):
                self.statement(child, context, within)
            elif isinstance(child, ast.expr):
                self.expression(child, context, within)
            else:
                self.parts(child, context, within)

    def definition(self, node: ast.stmt, context: Context, within: str | None) -> None:
        """Walks a `def` or a `class`: what it is decorated, given and annotated with in its symbol, then its
        body in its own scope."""
        symbol = self.resolver.index.node_symbols.get(id(node))
        inner = symbol.full if symbol is not None else within

        for decorator in node.decorator_list:
            self.expression(decorator, context, inner)

        if isinstance(node, ast.ClassDef):
            for value in [*node.bases, *(keyword.value for keyword in node.keywords)]:
                self.expression(value, context, inner)

            if symbol is not None:
                self.extends(node, symbol.full, context)
        else:
            arguments = node.args
            every = [*arguments.posonlyargs, *arguments.args, *arguments.kwonlyargs, arguments.vararg, arguments.kwarg]

            for value in [*arguments.defaults, *arguments.kw_defaults]:
                if value is not None:
                    self.expression(value, context, inner)

            for argument in every:
                if argument is not None and argument.annotation is not None:
                    self.expression(argument.annotation, context, inner)

            if node.returns is not None:
                self.expression(node.returns, context, inner)

        self.body(node.body, Context(self.module, self.module.scopes.of(node)), inner)

    def extends(self, node: ast.ClassDef, full: str, context: Context) -> None:
        """A class's relation to each base class of the project (yak-graph Python spec PYF-8)."""
        for base in node.bases:
            value = self.resolver.evaluate(base, context)

            if isinstance(value, Sym) and value.symbol.kind == "type":
                relation = {"from": full, "to": {"name": ast.unparse(base), "full": value.symbol.full}}

                if relation not in self.relations:
                    self.relations.append(relation)

    def imports(self, node: ast.Import | ast.ImportFrom, context: Context, within: str | None) -> None:
        """An import's use of each module or symbol it names."""
        if isinstance(node, ast.ImportFrom) and node.module == "__future__":
            return

        resolver = self.resolver

        for alias in node.names:
            if isinstance(node, ast.Import):
                written = alias.name
                value = resolver.absolute(alias.name, self.module.path)
            else:
                origin = "." * node.level + (node.module or "")
                base = resolver.module_of(node, self.module)

                if alias.name == "*":
                    written, value = origin, base
                else:
                    written = f"{origin}.{alias.name}" if node.module else origin + alias.name
                    value = resolver.attribute_of(base, alias.name)

            self.refer(value, written, node.lineno, within)

    def expression(self, node: ast.expr, context: Context, within: str | None) -> None:
        """Walks an expression."""
        if isinstance(node, (ast.Name, ast.Attribute)):
            if isinstance(node.ctx, ast.Load):
                self.report(self.chain(node, context, within), node.lineno, within)
            elif isinstance(node, ast.Attribute):
                self.expression(node.value, context, within)
        elif isinstance(node, ast.Lambda):
            for value in [*node.args.defaults, *node.args.kw_defaults]:
                if value is not None:
                    self.expression(value, context, within)

            self.expression(node.body, Context(self.module, self.module.scopes.of(node)), within)
        elif isinstance(node, COMPREHENSIONS):
            inner = Context(self.module, self.module.scopes.of(node))
            generators = node.generators
            self.expression(generators[0].iter, context, within)

            for index, generator in enumerate(generators):
                self.expression(generator.target, inner, within)

                if index > 0:
                    self.expression(generator.iter, inner, within)

                for condition in generator.ifs:
                    self.expression(condition, inner, within)

            for part in [node.key, node.value] if isinstance(node, ast.DictComp) else [node.elt]:
                self.expression(part, inner, within)
        else:
            for child in ast.iter_child_nodes(node):
                if isinstance(child, ast.expr):
                    self.expression(child, context, within)
                elif isinstance(child, ast.keyword):
                    self.expression(child.value, context, within)
                else:
                    self.parts(child, context, within)

    def chain(self, node: ast.expr, context: Context, within: str | None) -> Resolved:
        """What a name or an attribute chain resolves to, its parts' references gathered to report first."""
        resolver = self.resolver

        if isinstance(node, ast.Name):
            found = resolver.name(node.id, context)
            return Resolved(found.refers, found.holds, node.id)

        if isinstance(node.value, (ast.Name, ast.Attribute)):
            base = self.chain(node.value, context, within)
        else:
            self.expression(node.value, context, within)
            value = resolver.evaluate(node.value, context)
            base = Resolved(None, value, "")

        before = list(base.before)

        if not names_itself(base):
            before += self.target(base.refers, base.written, node.lineno, within)

        written = f"{base.written}.{node.attr}" if base.written else node.attr
        refers = self.attribute(base.holds, node.attr)

        return Resolved(refers, resolver.held(refers) if refers is not None else UNKNOWN, written, before)

    def attribute(self, base: Value, name: str) -> Value | None:
        """What an attribute of a value refers to: a module's, a namespace package's, a class's or something
        outside the project's member; nothing for an attribute of a value the reader cannot follow, or of a
        name already unresolved."""
        if is_namespace(base):
            return self.resolver.attribute_of(base, name)

        return None

    def report(self, resolved: Resolved, line: int, within: str | None) -> None:
        """Reports a chain's references: its parts' first, then its own."""
        self.references.extend(resolved.before)
        self.references.extend(self.target(resolved.refers, resolved.written, line, within))

    def refer(self, value: Value | None, written: str, line: int, within: str | None) -> None:
        """Reports one use."""
        self.references.extend(self.target(value, written, line, within))

    def target(self, value: Value | None, written: str, line: int, within: str | None) -> list[dict]:
        """The reference a use of a value makes, if it makes one: a symbol of the project, exact; several, as
        candidates; something outside the project, with its module and package; a built-in, with the standard
        library; or a name the reader could not resolve, with nothing (yak-graph spec FACT-3)."""
        candidates: list[str] = []

        if isinstance(value, Sym):
            to = {"name": written, "full": value.symbol.full}
        elif isinstance(value, Ext):
            to = {"name": value.name, "module": value.module}

            if value.package is not None:
                to["package"] = value.package
        elif isinstance(value, Several):
            candidates = sorted({place.symbol.full for place in value.found if isinstance(place, Sym)}, key=str.encode)

            if not candidates:
                return []

            to = {"name": written}
        elif isinstance(value, Builtin):
            to = {"name": value.name, "package": "stdlib"}
        elif isinstance(value, Missing):
            to = {"name": written}
        else:
            return []

        reference: dict = {} if within is None else {"within": within}
        reference["to"] = to
        reference["line"] = line

        if candidates:
            reference["candidates"] = candidates

        return [reference]


def names_itself(resolved: Resolved) -> bool:
    """Whether a chain's part is what it names, a module, a namespace package, a class or something outside the
    project, so its attribute's use stands for it; a name holding a value is a use of its own."""
    if resolved.refers is None or resolved.refers in (LOCAL, UNKNOWN):
        return True

    return is_namespace(resolved.holds) and resolved.refers == resolved.holds


def is_namespace(value: Value) -> bool:
    """Whether a value is one whose attributes name symbols: a module, a namespace package, a class, several of
    them, or something outside the project an import names."""
    if isinstance(value, Sym):
        return value.symbol.kind in ("module", "type")

    if isinstance(value, Ext):
        return not value.instance

    return isinstance(value, (Folder, Several))
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python
```

Expected: OK, 41 tests.

- [ ] **Step 5: Commit**

```bash
git add readers/python/tests/test_names.py readers/python/yak_reader/project.py readers/python/yak_reader/resolve.py readers/python/yak_reader/scopes.py readers/python/yak_reader/symbols.py readers/python/yak_reader/uses.py
git commit -m "feat(python): resolve names and imports in python files"
```

Expected: one commit, the hooks passing.

### Task 5: classes and method calls

**Implements:** PYF-6, PYF-7, PYF-8

**Test:** `uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python`

**Files:**
- Create: `readers/python/tests/test_classes.py`
- Modify: `readers/python/yak_reader/resolve.py`
- Modify: `readers/python/yak_reader/uses.py`

**Interfaces:**
- Consumes: `resolve.Resolver`, `uses.Uses`.
- Produces: `Resolver.{local, typed, hinted, initialised, returns, order, lookup, candidates}`; a reference's `candidates` and `overrides` relations.

A receiver's class comes from `self` and `cls`, a hint, a constructor call bound once, `__init__`'s binding or a return; a method is found through the class's method order, `super()` included. A call on a value of unknown class names every class of the project with that method as a candidate, narrowed by the other methods called on it.

- [ ] **Step 1: Write the failing tests**

The classes' tests write methods called through `self`, hints, constructors, returns, `super()`, bases outside the project, overrides and calls on values of unknown class.

```python path=readers/python/tests/test_classes.py
"""A method call resolved by working out its receiver's class, the candidates of one whose class is unknown,
and a method's override (yak-graph Python spec PYF-6, PYF-7, PYF-8)."""

import unittest

from tests.projects import facts, file_of

MODELS = """\
from typing import Optional


class Base:
    def save(self):
        pass

    def close(self):
        pass


class User(Base):
    def save(self):
        super().save()

    def load(self):
        self.save()


class Item(Base):
    def save(self):
        pass

    def price(self):
        pass


class Client:
    def send(self):
        pass


def make() -> "User":
    return User()


def build():
    return Item()
"""


def uses(source: str) -> list[tuple]:
    """The references of `app/jobs.py`, with the models above beside it, each as its name, what it resolves to
    (a full name, the candidates, or how it is outside the project) and its line, imports left out."""
    files = {"app/models.py": MODELS, "app/jobs.py": "from app.models import *\nimport requests\n" + source}
    found = []

    for reference in file_of(facts(files), "app/jobs.py").get("references", []):
        if reference["line"] <= 2:
            continue

        to = reference["to"]
        resolved = to.get("full") or reference.get("candidates") or to.get("package") or to.get("module")
        found.append((to["name"], resolved, reference["line"]))

    return found


class ClassOfTests(unittest.TestCase):
    def test_self_resolves_through_the_class_and_its_base_classes(self):
        files = {"app/models.py": MODELS}
        references = file_of(facts(files), "app/models.py")["references"]

        self.assertIn(
            {"within": "app.models.User.save", "to": {"name": "save", "full": "app.models.Base.save"}, "line": 14},
            references,
        )
        self.assertIn(
            {"within": "app.models.User.load", "to": {"name": "self.save", "full": "app.models.User.save"}, "line": 17},
            references,
        )

    def test_each_way_of_working_out_a_receivers_class(self):
        source = (
            "user = User()\n"  # 3
            "user.load()\n"  # 4
            "def run(item: Item, other: Optional['User'], third: Item | None):\n"  # 5
            "    item.price()\n"  # 6
            "    other.load()\n"  # 7
            "    third.price()\n"  # 8
            "    made = make()\n"  # 9
            "    made.load()\n"  # 10
            "    built = build()\n"  # 11
            "    built.price()\n"  # 12
            "class Service:\n"  # 13
            "    def __init__(self):\n"  # 14
            "        self.client = Client()\n"  # 15
            "    def go(self):\n"  # 16
            "        self.client.send()\n"  # 17
        )

        self.assertEqual(
            [use for use in uses(source) if use[0].endswith(("load", "price", "send"))],
            [
                ("user.load", "app.models.User.load", 4),
                ("item.price", "app.models.Item.price", 6),
                ("other.load", "app.models.User.load", 7),
                ("third.price", "app.models.Item.price", 8),
                ("made.load", "app.models.User.load", 10),
                ("built.price", "app.models.Item.price", 12),
                ("self.client.send", "app.models.Client.send", 17),
            ],
        )

    def test_a_member_on_no_class_of_a_known_class_is_unresolved_unless_a_base_is_outside(self):
        source = (
            "class Session(requests.Session):\n"  # 3
            "    pass\n"  # 4
            "def run():\n"  # 5
            "    User().fly()\n"  # 6
            "    Session().get()\n"  # 7
            "    User().__class__\n"  # 8
        )

        self.assertEqual(
            [use for use in uses(source) if use[1] != "app.models.User" and use[0] != "Session"],
            [
                ("requests.Session", "requests", 3),
                ("fly", None, 6),
                ("requests.Session.get", "requests", 7),
                # What every class has from Python itself is outside the project.
                ("object.__class__", "stdlib", 8),
            ],
        )


class CandidateTests(unittest.TestCase):
    def test_a_method_on_a_value_of_unknown_class_has_every_class_with_it_as_a_candidate(self):
        source = "def run(thing):\n    thing.save()\n"

        self.assertEqual(
            uses(source),
            [("thing.save", ["app.models.Base.save", "app.models.Item.save", "app.models.User.save"], 4)],
        )

    def test_another_method_called_on_the_same_name_narrows_the_candidates(self):
        source = "def run(thing):\n    thing.save()\n    thing.price()\n"

        self.assertEqual(
            uses(source),
            [("thing.save", ["app.models.Item.save"], 4), ("thing.price", ["app.models.Item.price"], 5)],
        )

    def test_an_inherited_method_is_the_bases_named_once(self):
        source = "def run(thing):\n    thing.close()\n"

        self.assertEqual(uses(source), [("thing.close", ["app.models.Base.close"], 4)])

    def test_a_method_on_a_literal_a_builtins_result_or_an_external_import_is_outside_and_no_candidate(self):
        source = "def run(items):\n    ', '.join(items)\n    len(items).save()\n    requests.get('/x').save()\n"

        self.assertEqual(
            uses(source),
            [
                ("join", "stdlib", 4),
                ("len", "stdlib", 5),
                ("save", "stdlib", 5),
                ("requests.get", "requests", 6),
                ("requests.get.save", "requests", 6),
            ],
        )

    def test_a_method_no_class_of_the_project_has_names_nothing(self):
        self.assertEqual(uses("def run(thing):\n    thing.items()\n"), [])


class OverrideTests(unittest.TestCase):
    def test_a_method_overrides_the_nearest_base_classes_method_of_its_name(self):
        relations = file_of(facts({"app/models.py": MODELS}), "app/models.py")["relations"]

        self.assertEqual(
            relations,
            [
                {"from": "app.models.User", "to": {"name": "Base", "full": "app.models.Base"}},
                {"from": "app.models.User.save", "to": {"name": "Base.save", "full": "app.models.Base.save"}},
                {"from": "app.models.Item", "to": {"name": "Base", "full": "app.models.Base"}},
                {"from": "app.models.Item.save", "to": {"name": "Base.save", "full": "app.models.Base.save"}},
            ],
        )


if __name__ == "__main__":
    unittest.main()
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python
```

Expected: FAILED (failures=8): method calls are unresolved and have no candidates.

- [ ] **Step 3: Write the code**

The code below, as the task's opening says.

```python edit path=readers/python/yak_reader/resolve.py
<<<<<<< find

BUILTINS = frozenset(dir(builtins))
"""The names the running Python's `builtins` module holds."""

STDLIB = frozenset(sys.stdlib_module_names)
"""The running Python's standard library's top-level modules."""
=======

BUILTINS = frozenset(dir(builtins))
"""The names the running Python's `builtins` module holds."""

OBJECT = frozenset(dir(object)) | frozenset(dir(type))
"""The members every class and its instances have from Python itself, as `__class__` or `mro`."""

STDLIB = frozenset(sys.stdlib_module_names)
"""The running Python's standard library's top-level modules."""
>>>>>>> replace
<<<<<<< find
    """A function's own name, a parameter or a local, which names no symbol."""


Value = Sym | Folder | Ext | Several | Builtin | Lit | Unknown | Missing | Local

UNKNOWN = Unknown()
LITERAL = Lit()
MISSING = Missing()
LOCAL = Local()


@dataclass(frozen=True)
=======
    """A function's own name, a parameter or a local, which names no symbol."""


@dataclass(frozen=True)
class Inst:
    """An instance of a class of the project (yak-graph Python spec PYF-6)."""

    cls: Symbol


@dataclass(frozen=True)
class Super:
    """`super()` in a method of a class of the project."""

    cls: Symbol


@dataclass(frozen=True)
class Opened:
    """A base class the reader cannot follow, which may hold any member."""


Value = Sym | Folder | Ext | Several | Builtin | Lit | Unknown | Missing | Local | Inst | Super

UNKNOWN = Unknown()
LITERAL = Lit()
MISSING = Missing()
LOCAL = Local()
OPEN = Opened()


@dataclass(frozen=True)
>>>>>>> replace
<<<<<<< find
        self.depended = depended
        self.folders: set[str] = set()
        self.busy: set[int] = set()

        for path in index.modules:
            parts = path.split("/")[:-1]
=======
        self.depended = depended
        self.folders: set[str] = set()
        self.busy: set[int] = set()
        self.orders: dict[int, list] = {}
        self.calls: dict[int, dict[str, set[str]]] = {}
        self.types: list[Symbol] | None = None

        for path in index.modules:
            parts = path.split("/")[:-1]
>>>>>>> replace
<<<<<<< find
            return Found(value, self.held(value))

        if scope.kind in ("function", "comprehension"):
            return Found(LOCAL, UNKNOWN)

        owner = self.owner(context)
        symbol = owner.members.get(name) if owner is not None else None
=======
            return Found(value, self.held(value))

        if scope.kind in ("function", "comprehension"):
            return Found(LOCAL, self.local(name, context))

        owner = self.owner(context)
        symbol = owner.members.get(name) if owner is not None else None
>>>>>>> replace
<<<<<<< find

    def held(self, value: Value) -> Value:
        """The value a symbol or what an import names holds: a name bound once holds what its one binding
        gives, and any other name nothing known."""
        if isinstance(value, Sym) and value.symbol.kind == "member" and not value.symbol.nodes:
            binding = value.symbol.binding

            if binding is None or binding.value is None:
                return UNKNOWN

            module = self.index.modules[value.symbol.path]
            scope = module.scopes.module if value.symbol.owner.kind == "module" else value.symbol.owner.scopes[0]

            return self.evaluate(binding.value, Context(module, scope))

        return value

    def starred(self, name: str, module: Module) -> Found | None:
        """A name a module's `from ... import *` may give: the project module's that declares it, or what an
=======

    def held(self, value: Value) -> Value:
        """The value a symbol or what an import names holds: a name bound once holds what its one binding
        gives, or what its hint names; an instance attribute what its class's `__init__` binds it to once; and
        any other name nothing known."""
        if not isinstance(value, Sym) or value.symbol.kind != "member" or value.symbol.nodes:
            return value

        symbol = value.symbol
        context = self.defining(symbol)

        if symbol.owner.kind == "type":
            found = self.initialised(symbol)

            if found is not None:
                return found

        binding = symbol.binding

        if binding is not None and binding.value is not None:
            return self.typed(binding.value, binding.annotation, context)

        hint = context.scope.annotations.get(symbol.name)

        return self.hinted(hint, context) if hint is not None else UNKNOWN

    def defining(self, symbol: Symbol) -> Context:
        """Where a symbol is declared: its module's scope, or its class's body."""
        module = self.index.modules[symbol.path]
        owner = symbol.owner

        if owner is None or owner.kind == "module":
            return Context(module, module.scopes.module)

        return Context(module, owner.scopes[0])

    def local(self, name: str, context: Context) -> Value:
        """The value a function's own name holds (yak-graph Python spec PYF-6): a method's `self` its class's
        instance, or `cls` its class; a name bound once what its binding gives; else what its hint names."""
        scope = context.scope

        if name == scope.first and scope.method_of is not None:
            cls = self.index.scope_symbols.get(id(scope.method_of))

            if cls is not None:
                return Sym(cls) if is_classmethod(scope.node) else Inst(cls)

        binding = scope.once(name)
        hint = scope.annotations.get(name)

        if binding is not None and binding.value is not None:
            return self.typed(binding.value, hint, context)

        return self.hinted(hint, context) if hint is not None else UNKNOWN

    def typed(self, value: ast.expr, hint: ast.expr | None, context: Context) -> Value:
        """What a name bound to a value holds: the instance of the class it calls, else what its hint names,
        else the value's own, such as what a function's return hint names."""
        found = self.evaluate(value, context)

        if hint is None:
            return found

        if isinstance(value, ast.Call):
            callee = self.evaluate(value.func, context)

            if isinstance(callee, Sym) and callee.symbol.kind == "type":
                return found

        hinted = self.hinted(hint, context)

        return found if hinted == UNKNOWN else hinted

    def hinted(self, hint: ast.expr, context: Context) -> Value:
        """What a type hint names: an instance of a class, written plain, quoted, or as `Optional[...]` or
        `... | None`; a class outside the project's; or nothing known."""
        if isinstance(hint, ast.Constant) and isinstance(hint.value, str):
            try:
                hint = ast.parse(hint.value.strip(), mode="eval").body
            except SyntaxError:
                return UNKNOWN

        if isinstance(hint, ast.BinOp) and isinstance(hint.op, ast.BitOr):
            sides = [side for side in (hint.left, hint.right) if not is_none(side)]
            return self.hinted(sides[0], context) if len(sides) == 1 else UNKNOWN

        if isinstance(hint, ast.Subscript):
            outer = self.evaluate(hint.value, context)
            optional = isinstance(outer, Ext) and outer.name == "typing.Optional"
            return self.hinted(hint.slice, context) if optional else UNKNOWN

        found = self.evaluate(hint, context)

        if isinstance(found, Sym) and found.symbol.kind == "type":
            return Inst(found.symbol)

        if isinstance(found, Ext) and not found.instance:
            return Ext(found.name, found.module, found.package, True)

        if isinstance(found, Builtin):
            return LITERAL

        return UNKNOWN

    def initialised(self, symbol: Symbol) -> Value | None:
        """What an instance attribute holds when its class's `__init__` binds it once: what its hint names, or
        what its value is."""
        module = self.index.modules[symbol.path]

        for body in symbol.owner.scopes:
            made = [
                binding
                for binding in body.instance.get(symbol.name, [])
                if binding.scope is not None and getattr(binding.scope.node, "name", None) == "__init__"
            ]

            if len(made) == 1:
                context = Context(module, made[0].scope)
                return (
                    self.typed(made[0].value, made[0].annotation, context)
                    if made[0].value is not None
                    else (self.hinted(made[0].annotation, context) if made[0].annotation is not None else UNKNOWN)
                )

        return None

    def returns(self, symbol: Symbol) -> Value:
        """What a call of a function or method gives: what its return hint names, or the instance of the one
        class its every `return` calls (yak-graph Python spec PYF-6)."""
        node = symbol.nodes[0]

        if node.returns is not None:
            return self.hinted(node.returns, self.defining(symbol))

        module = self.index.modules[symbol.path]
        classes = set()
        count = 0

        for scope in symbol.scopes:
            for value in scope.returns:
                count += 1

                if not isinstance(value, ast.Call):
                    return UNKNOWN

                callee = self.evaluate(value.func, Context(module, scope))

                if not isinstance(callee, Sym) or callee.symbol.kind != "type":
                    return UNKNOWN

                classes.add(callee.symbol)

        return Inst(classes.pop()) if count and len(classes) == 1 else UNKNOWN

    def order(self, cls: Symbol) -> list:
        """A class's method order, as Python's C3 works it out: the project's classes, what is outside the
        project, and `OPEN` for a base the reader cannot follow."""
        if id(cls) in self.orders:
            return self.orders[id(cls)]

        self.orders[id(cls)] = [cls]
        context = self.defining(cls)
        bases: list = []

        for base in cls.nodes[0].bases:
            found = self.evaluate(base, context)

            if isinstance(found, Sym) and found.symbol.kind == "type":
                bases.append(found.symbol)
            elif isinstance(found, Builtin):
                if found.name != "object":
                    bases.append(Ext(found.name, "builtins", "stdlib"))
            elif isinstance(found, Ext) and not found.instance:
                bases.append(found)
            else:
                bases.append(OPEN)

        orders = [self.order(base) if isinstance(base, Symbol) else [base] for base in bases]
        self.orders[id(cls)] = [cls, *merged([*orders, bases])]

        return self.orders[id(cls)]

    def lookup(self, cls: Symbol, name: str, skip: int = 0) -> Value:
        """A class's member of a name, through its method order: the project's first class that has it; else
        what is outside the project, when a base is; else unresolved (yak-graph Python spec PYF-6)."""
        order = self.order(cls)[skip:]

        for entry in order:
            if isinstance(entry, Symbol) and name in entry.members:
                return Sym(entry.members[name])

        for entry in order:
            if isinstance(entry, Ext):
                return Ext(f"{entry.name}.{name}", entry.module, entry.package)

            if entry is OPEN:
                return UNKNOWN

        if name in OBJECT:
            return Ext(f"object.{name}", "builtins", "stdlib")

        return MISSING

    def candidates(self, name: str, others: set[str]) -> list[str]:
        """The full name of each member of a name a call on a value of unknown class may reach: the method of
        every class of the project that has one, its own or a base's, named once; a class whose method order
        is all the project's and lacks one of the other methods called on the same name is left out
        (yak-graph Python spec PYF-7)."""
        if self.types is None:
            self.types = [symbol for symbol in self.index.symbols.values() if symbol.kind == "type"]

        found = set()

        for cls in self.types:
            order = self.order(cls)
            owner = next((entry for entry in order if isinstance(entry, Symbol) and name in entry.members), None)

            if owner is None:
                continue

            project = [entry for entry in order if isinstance(entry, Symbol)]
            closed = len(project) == len(order)

            if closed and not all(any(other in entry.members for entry in project) for other in others):
                continue

            found.add(owner.members[name].full)

        return sorted(found, key=str.encode)

    def called_on(self, scope: Scope) -> dict[str, set[str]]:
        """Each name a function calls methods on, with the methods' names."""
        if id(scope) not in self.calls:
            found: dict[str, set[str]] = {}
            pending = list(ast.iter_child_nodes(scope.node))

            while pending:
                node = pending.pop()

                if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef, ast.Lambda)):
                    continue

                if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute):
                    receiver = node.func.value

                    if isinstance(receiver, ast.Name):
                        found.setdefault(receiver.id, set()).add(node.func.attr)

                pending.extend(ast.iter_child_nodes(node))

            self.calls[id(scope)] = found

        return self.calls[id(scope)]

    def starred(self, name: str, module: Module) -> Found | None:
        """A name a module's `from ... import *` may give: the project module's that declares it, or what an
>>>>>>> replace
<<<<<<< find
    def attribute_of(self, base: Value, name: str) -> Value:
        """What an attribute of a module, a namespace package, a class or something outside the project names."""
        if isinstance(base, Sym):
            if base.symbol.kind in ("module", "type"):
                found = self.member(base.symbol, name)

                if found is None and base.symbol.kind == "module":
=======
    def attribute_of(self, base: Value, name: str) -> Value:
        """What an attribute of a module, a namespace package, a class or something outside the project names."""
        if isinstance(base, Sym):
            if base.symbol.kind == "type":
                return self.lookup(base.symbol, name)

            if base.symbol.kind == "module":
                found = self.member(base.symbol, name)

                if found is None and base.symbol.kind == "module":
>>>>>>> replace
<<<<<<< find
                return MISSING if found is None else found

            return UNKNOWN

        if isinstance(base, Folder):
            found = self.at(f"{base.path}/{name}" if base.path else name)
=======
                return MISSING if found is None else found

            return UNKNOWN

        if isinstance(base, Inst):
            return self.lookup(base.cls, name)

        if isinstance(base, Super):
            return self.lookup(base.cls, name, 1)

        if isinstance(base, Lit):
            return Builtin(name)

        if isinstance(base, Folder):
            found = self.at(f"{base.path}/{name}" if base.path else name)
>>>>>>> replace
<<<<<<< find
        if isinstance(base, Several):
            return self.attribute_of_several(base, name)

        if isinstance(base, (Missing, Lit)):
            return base

        return UNKNOWN
=======
        if isinstance(base, Several):
            return self.attribute_of_several(base, name)

        if isinstance(base, Missing):
            return base

        return UNKNOWN
>>>>>>> replace
<<<<<<< find
            return self.held(self.attribute_of(base, node.attr))

        if isinstance(node, ast.Call):
            return self.called(self.evaluate(node.func, context))

        if isinstance(node, (ast.Constant, ast.JoinedStr, ast.List, ast.Tuple, ast.Dict, ast.Set)):
            return LITERAL
=======
            return self.held(self.attribute_of(base, node.attr))

        if isinstance(node, ast.Call):
            callee = self.evaluate(node.func, context)

            if callee == Builtin("super") and not node.args:
                scope = context.scope

                while scope.kind == "comprehension" and scope.parent is not None:
                    scope = scope.parent

                cls = self.index.scope_symbols.get(id(scope.method_of)) if scope.method_of is not None else None

                return Super(cls) if cls is not None else UNKNOWN

            return self.called(callee)

        if isinstance(node, (ast.Constant, ast.JoinedStr, ast.List, ast.Tuple, ast.Dict, ast.Set)):
            return LITERAL
>>>>>>> replace
<<<<<<< find

        if isinstance(callee, Builtin):
            return LITERAL

        return UNKNOWN

=======

        if isinstance(callee, Builtin):
            return LITERAL

        if isinstance(callee, Sym) and callee.symbol.kind == "type":
            return Inst(callee.symbol)

        if isinstance(callee, Sym) and callee.symbol.nodes and callee.symbol.kind in ("function", "member"):
            return self.returns(callee.symbol)

        return UNKNOWN

>>>>>>> replace
<<<<<<< find
    outside = any(isinstance(value, Ext) or (isinstance(value, Several) and value.outside) for value in found)

    return Several(tuple(inside), outside)
=======
    outside = any(isinstance(value, Ext) or (isinstance(value, Several) and value.outside) for value in found)

    return Several(tuple(inside), outside)


def merged(orders: list[list]) -> list:
    """C3's merge of method orders; when they cannot be merged, each entry once in the order first met."""
    pending = [list(order) for order in orders if order]
    found: list = []

    while pending:
        for order in pending:
            head = order[0]

            if not any(head in other[1:] for other in pending):
                break
        else:
            for order in pending:
                for entry in order:
                    if entry not in found:
                        found.append(entry)

            return found

        found.append(head)
        pending = [[entry for entry in order if entry != head] for order in pending]
        pending = [order for order in pending if order]

    return found


def is_none(node: ast.expr) -> bool:
    """Whether an expression is `None`."""
    return isinstance(node, ast.Constant) and node.value is None


def is_classmethod(node: ast.AST) -> bool:
    """Whether a function is a class method, whose first parameter is its class."""
    return any(
        isinstance(decorator, ast.Name) and decorator.id == "classmethod"
        for decorator in getattr(node, "decorator_list", [])
    )
>>>>>>> replace
```

```python edit path=readers/python/yak_reader/uses.py
<<<<<<< find
    Context,
    Ext,
    Folder,
    Missing,
    Resolver,
    Several,
    Sym,
    Value,
)
from .scopes import COMPREHENSIONS, FUNCTIONS
from .symbols import Module


@dataclass
=======
    Context,
    Ext,
    Folder,
    Inst,
    Lit,
    Missing,
    Resolver,
    Several,
    Super,
    Sym,
    Value,
)
from .scopes import COMPREHENSIONS, FUNCTIONS
from .symbols import Module, Symbol


@dataclass
>>>>>>> replace
<<<<<<< find

            if symbol is not None:
                self.extends(node, symbol.full, context)
        else:
            arguments = node.args
            every = [*arguments.posonlyargs, *arguments.args, *arguments.kwonlyargs, arguments.vararg, arguments.kwarg]
=======

            if symbol is not None:
                self.extends(node, symbol.full, context)

                if node is symbol.nodes[0]:
                    self.overrides(symbol)
        else:
            arguments = node.args
            every = [*arguments.posonlyargs, *arguments.args, *arguments.kwonlyargs, arguments.vararg, arguments.kwarg]
>>>>>>> replace
<<<<<<< find
                if relation not in self.relations:
                    self.relations.append(relation)

    def imports(self, node: ast.Import | ast.ImportFrom, context: Context, within: str | None) -> None:
        """An import's use of each module or symbol it names."""
        if isinstance(node, ast.ImportFrom) and node.module == "__future__":
=======
                if relation not in self.relations:
                    self.relations.append(relation)

    def overrides(self, cls: Symbol) -> None:
        """Each method's relation to the method of the same name it overrides, in the nearest class of the
        project after its own in its method order (yak-graph Python spec PYF-8)."""
        later = [entry for entry in self.resolver.order(cls)[1:] if isinstance(entry, Symbol)]

        for name, member in cls.members.items():
            if member.kind != "member" or not member.nodes:
                continue

            base = next((entry for entry in later if name in entry.members), None)

            if base is not None:
                self.relations.append(
                    {"from": member.full, "to": {"name": f"{base.name}.{name}", "full": base.members[name].full}}
                )

    def imports(self, node: ast.Import | ast.ImportFrom, context: Context, within: str | None) -> None:
        """An import's use of each module or symbol it names."""
        if isinstance(node, ast.ImportFrom) and node.module == "__future__":
>>>>>>> replace
<<<<<<< find

    def expression(self, node: ast.expr, context: Context, within: str | None) -> None:
        """Walks an expression."""
        if isinstance(node, (ast.Name, ast.Attribute)):
            if isinstance(node.ctx, ast.Load):
                self.report(self.chain(node, context, within), node.lineno, within)
            elif isinstance(node, ast.Attribute):
=======

    def expression(self, node: ast.expr, context: Context, within: str | None) -> None:
        """Walks an expression."""
        if isinstance(node, ast.Call):
            if isinstance(node.func, (ast.Name, ast.Attribute)):
                self.report(self.chain(node.func, context, within, called=True), node.func.lineno, within)
            else:
                self.expression(node.func, context, within)

            for argument in [*node.args, *(keyword.value for keyword in node.keywords)]:
                self.expression(argument, context, within)
        elif isinstance(node, (ast.Name, ast.Attribute)):
            if isinstance(node.ctx, ast.Load):
                self.report(self.chain(node, context, within), node.lineno, within)
            elif isinstance(node, ast.Attribute):
>>>>>>> replace
<<<<<<< find
                else:
                    self.parts(child, context, within)

    def chain(self, node: ast.expr, context: Context, within: str | None) -> Resolved:
        """What a name or an attribute chain resolves to, its parts' references gathered to report first."""
        resolver = self.resolver

        if isinstance(node, ast.Name):
=======
                else:
                    self.parts(child, context, within)

    def chain(self, node: ast.expr, context: Context, within: str | None, called: bool = False) -> Resolved:
        """What a name or an attribute chain resolves to, its parts' references gathered to report first;
        `called` when it is a call's callee."""
        resolver = self.resolver

        if isinstance(node, ast.Name):
>>>>>>> replace
<<<<<<< find
            before += self.target(base.refers, base.written, node.lineno, within)

        written = f"{base.written}.{node.attr}" if base.written else node.attr
        refers = self.attribute(base.holds, node.attr)

        return Resolved(refers, resolver.held(refers) if refers is not None else UNKNOWN, written, before)

    def attribute(self, base: Value, name: str) -> Value | None:
        """What an attribute of a value refers to: a module's, a namespace package's, a class's or something
        outside the project's member; nothing for an attribute of a value the reader cannot follow, or of a
        name already unresolved."""
        if is_namespace(base):
            return self.resolver.attribute_of(base, name)

        return None

    def report(self, resolved: Resolved, line: int, within: str | None) -> None:
        """Reports a chain's references: its parts' first, then its own."""
=======
            before += self.target(base.refers, base.written, node.lineno, within)

        written = f"{base.written}.{node.attr}" if base.written else node.attr
        refers = self.attribute(base.holds, node.attr, called, node.value, context)

        return Resolved(refers, resolver.held(refers) if refers is not None else UNKNOWN, written, before)

    def attribute(self, base: Value, name: str, called: bool, receiver: ast.expr, context: Context) -> Value | None:
        """What an attribute of a value refers to: a module's, a namespace package's, a class's, an instance's
        or something outside the project's member (yak-graph Python spec PYF-6, PYF-7); for a method called on
        a value of unknown class, each candidate; nothing for a value the reader cannot follow otherwise, or a
        name already unresolved."""
        resolver = self.resolver

        if is_namespace(base) or isinstance(base, (Inst, Super, Lit, Ext)):
            found = resolver.attribute_of(base, name)
            return None if found == UNKNOWN else found

        if called and base == UNKNOWN:
            names = resolver.candidates(name, self.others(receiver, context, name))
            return Several(tuple(Sym(resolver.index.symbols[full]) for full in names), False) if names else None

        return None

    def others(self, receiver: ast.expr, context: Context, name: str) -> set[str]:
        """The other methods a function calls on a name bound once in it, which narrow a call's candidates."""
        if not isinstance(receiver, ast.Name):
            return set()

        scope = context.scope

        while scope is not None and not scope.binds(receiver.id):
            scope = scope.parent

        if scope is None or scope.kind != "function" or scope.once(receiver.id) is None:
            return set()

        return self.resolver.called_on(scope).get(receiver.id, set()) - {name}

    def report(self, resolved: Resolved, line: int, within: str | None) -> None:
        """Reports a chain's references: its parts' first, then its own."""
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python
```

Expected: OK, 50 tests.

- [ ] **Step 5: Commit**

```bash
git add readers/python/tests/test_classes.py readers/python/yak_reader/resolve.py readers/python/yak_reader/uses.py
git commit -m "feat(python): resolve method calls through what a receiver's class is"
```

Expected: one commit, the hooks passing.

### Task 6: calls, their strings and receivers

**Implements:** PYF-2, PYF-2a, PYF-4, PYF-5, PYF-7, PYF-9, CALL-1

**Test:** `uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python`

**Files:**
- Create: `readers/python/tests/test_calls.py`
- Modify: `readers/python/tests/test_names.py`
- Modify: `readers/python/yak_reader/project.py`
- Modify: `readers/python/yak_reader/resolve.py`
- Modify: `readers/python/yak_reader/uses.py`
- Create: `readers/python/yak_reader/values.py`

**Interfaces:**
- Consumes: `resolve.Resolver`, `uses.Uses`.
- Produces: `yak_reader.values.Strings`; a file's `strings`, a reference's `call` (`position` or `name`), a decorator's string uses, and a receiver's `call`, `strings` and `bound`.

A call's arguments are string uses with their values worked out (literals, f-strings, concatenation, `.format`, `%` and names bound once), a decorator's strings are marked, a receiver names the call that made it and where it is bound, and a `getattr` with no constant name is unresolved.

- [ ] **Step 1: Write the failing tests**

The calls' tests write Flask-shaped decorators and blueprints, `requests` calls with each kind of string, receivers bound at module level and in a class, and `getattr`. Two names tests change: an argument's use now names its call, and a star import of a module the standard library also has.

```python path=readers/python/tests/test_calls.py
"""A Python call's name, its arguments' string values and its receiver chain, a decorator as a call, and the
calls Flask, FastAPI, `requests` and `httpx` code makes (yak-graph Python spec PYF-2, PYF-2a, PYF-4, PYF-5,
PYF-9, CALL-1)."""

import unittest

from tests.projects import facts, file_of


def strings(files: dict[str, str], path: str) -> list[dict]:
    """A file's string uses."""
    return file_of(facts(files), path).get("strings", [])


def argument_uses(files: dict[str, str], path: str, call: str) -> list[tuple]:
    """The string uses of the calls of a name, each as its value, position, receiver chain's call names and
    bound symbol, whether it is a decorator's, and its line."""
    found = []

    for use in strings(files, path):
        site = use["site"].get("argument")

        if site is None or site["call"]["name"] != call:
            continue

        chain = []
        receiver = site.get("receiver")
        bound = receiver.get("bound") if receiver else None

        while receiver is not None:
            chain.append(receiver["call"]["name"])
            receiver = receiver.get("outer")

        found.append((use["value"], site["position"], chain, bound, site.get("decorator", False), use["line"]))

    return found


class ValueTests(unittest.TestCase):
    def test_works_out_constants_and_templates_through_names_bound_once(self):
        files = {
            "app/settings.py": "API = '/api'\nclass Config:\n    BASE = API + '/v1'\n",
            "app/calls.py": (
                "from app.settings import API, Config\n"
                "VERSION = 'v2'\n"
                "def run(user, n):\n"
                "    local = f'{API}/users'\n"
                "    send(API)\n"
                "    send(Config.BASE)\n"
                "    send(local)\n"
                "    send(f'{API}/{VERSION}/users/{user}')\n"
                "    send('/a/' + user + '/b')\n"
                "    send('/a/%s/%(k)s/%%' % user)\n"
                "    send('/a/{}/{name}/{{x}}'.format(user, name=n))\n"
                "    send(user, 3, None, key=3)\n"
            ),
        }

        self.assertEqual(
            [(value, position) for value, position, *_ in argument_uses(files, "app/calls.py", "send")],
            [
                ("/api", 0),
                ("/api/v1", 0),
                ("/api/users", 0),
                (["/api/v2/users/", None], 0),
                (["/a/", None, "/b"], 0),
                (["/a/", None, "/", None, "/%"], 0),
                (["/a/", None, "/", None, "/{x}"], 0),
                # A positional argument that is no string is left out; one given by name never is.
                (None, 0),
                (None, "key"),
            ],
        )

    def test_a_name_bound_more_than_once_or_assigned_through_its_class_has_no_value(self):
        files = {
            "app/calls.py": (
                "PATH = '/a'\n"
                "PATH = '/b'\n"
                "class Config:\n"
                "    BASE = '/c'\n"
                "Config.BASE = '/d'\n"
                "send(PATH)\n"
                "send(Config.BASE)\n"
            )
        }

        self.assertEqual(
            [value for value, *_ in argument_uses(files, "app/calls.py", "send")],
            [None, None],
        )

    def test_a_list_of_strings_is_a_use_for_each_element_with_the_arguments_name(self):
        files = {"app.py": "send(methods=['GET', 'POST'])\nsend(methods=['GET', make()])\n"}

        self.assertEqual(
            [(value, position) for value, position, *_ in argument_uses(files, "app.py", "send")],
            [("GET", "methods"), ("POST", "methods"), (None, "methods")],
        )

    def test_a_string_a_name_bound_once_is_given_is_a_declared_value(self):
        files = {"app.py": "BASE = '/api'\nclass Config:\n    ROOT = f'{BASE}/v1'\nAGAIN = 'x'\nAGAIN = 'y'\n"}

        self.assertEqual(
            strings(files, "app.py"),
            [
                {"value": "/api", "site": {"declared": "BASE"}, "line": 1},
                {"within": "app.Config", "value": "/api/v1", "site": {"declared": "ROOT"}, "line": 3},
            ],
        )


class CallTests(unittest.TestCase):
    def test_a_calls_name_is_its_callee_as_written_with_an_imported_name_as_it_imports(self):
        files = {
            "requirements.txt": "requests\n",
            "app/calls.py": (
                "import requests as rq\n"
                "from requests import Session\n"
                "from app.tools import send\n"
                "rq.get('/a')\n"
                "Session('/b')\n"
                "send('/c')\n"
                "rq.Session().get('/d')\n"
            ),
            "app/tools.py": "def send(path):\n    pass\n",
        }
        found = [use["site"]["argument"]["call"] for use in strings(files, "app/calls.py")]

        self.assertEqual(
            found,
            [
                {"name": "requests.get"},
                {"name": "requests.Session"},
                {"name": "app.tools.send", "full": "app.tools.send"},
                {"name": "get"},
            ],
        )

    def test_every_argument_of_a_call_written_over_several_lines_carries_the_calls_line(self):
        files = {"app.py": "send(\n    '/a',\n    key='b',\n)\n"}

        self.assertEqual(
            [(value, line) for value, *_, line in argument_uses(files, "app.py", "send")],
            [("/a", 1), ("b", 1)],
        )

    def test_a_client_bound_once_by_assignment_or_with_is_the_receiver_of_its_calls(self):
        files = {
            "app/client.py": (
                "import requests\n"
                "import httpx\n"
                "def run(base):\n"
                "    session = requests.Session()\n"
                "    session.get(f'{base}/api/items')\n"
                "    with httpx.Client(base_url=base) as client:\n"
                "        client.post('/api/items', json={})\n"
                "    requests.request('DELETE', '/api/items/1')\n"
            )
        }

        self.assertEqual(
            argument_uses(files, "app/client.py", "get")
            + argument_uses(files, "app/client.py", "post")
            + argument_uses(files, "app/client.py", "requests.request"),
            [
                ([None, "/api/items"], 0, ["requests.Session"], None, False, 5),
                ("/api/items", 0, ["httpx.Client"], None, False, 7),
                (None, "json", ["httpx.Client"], None, False, 7),
                ("DELETE", 0, [], None, False, 8),
                ("/api/items/1", 1, [], None, False, 8),
            ],
        )


class GetattrTests(unittest.TestCase):
    def test_a_getattr_whose_name_is_not_a_constant_is_unresolved(self):
        files = {"app.py": "NAME = 'save'\ndef run(thing, name):\n    getattr(thing, name)\n    getattr(thing, NAME)\n"}
        found = [reference["to"] for reference in file_of(facts(files), "app.py")["references"]]

        self.assertEqual(
            found,
            [{"name": "getattr"}, {"name": "getattr", "package": "stdlib"}, {"name": "NAME", "full": "app.NAME"}],
        )


class RouteTests(unittest.TestCase):
    FLASK = {
        "app/items.py": (
            "from flask import Blueprint\n"
            "PREFIX = '/items'\n"
            "bp = Blueprint('items', __name__, url_prefix=PREFIX)\n"
            "child = Blueprint('child', __name__)\n"
            "@bp.route('/<int:id>', methods=['GET', 'POST'])\n"
            "def show(id):\n"
            "    return bp.name\n"
        ),
        "app/main.py": (
            "from flask import Flask\n"
            "from app.items import bp, child\n"
            "app = Flask(__name__)\n"
            "app.register_blueprint(bp, url_prefix='/v1')\n"
            "bp.register_blueprint(child)\n"
        ),
    }

    def test_a_decorator_is_a_call_on_its_receiver_bound_to_the_module_name_with_its_prefix(self):
        uses = strings(self.FLASK, "app/items.py")
        decorated = [use for use in uses if use["site"].get("argument", {}).get("call") == {"name": "route"}]
        receiver = {
            "call": {"name": "flask.Blueprint"},
            "strings": [{"position": 0, "value": "items"}, {"position": "url_prefix", "value": "/items"}],
            "bound": "app.items.bp",
        }

        self.assertEqual(
            decorated,
            [
                {
                    "within": "app.items.show",
                    "value": value,
                    "site": {
                        "argument": {
                            "call": {"name": "route"},
                            "receiver": receiver,
                            "position": position,
                            "decorator": True,
                        }
                    },
                    "line": 5,
                }
                for value, position in [("/<int:id>", 0), ("GET", "methods"), ("POST", "methods")]
            ],
        )

    def test_a_registration_names_the_receiver_registered_and_its_own_receiver_across_modules(self):
        references = file_of(facts(self.FLASK), "app/main.py")["references"]
        registered = [reference for reference in references if "call" in reference]

        self.assertEqual(
            registered,
            [
                {
                    "to": {"name": "bp", "full": "app.items.bp"},
                    "line": 4,
                    "call": {
                        "call": {"name": "register_blueprint"},
                        "position": 0,
                        "receiver": {"call": {"name": "flask.Flask"}, "strings": [], "bound": "app.main.app"},
                    },
                },
                {
                    "to": {"name": "child", "full": "app.items.child"},
                    "line": 5,
                    "call": {
                        "call": {"name": "register_blueprint"},
                        "position": 0,
                        "receiver": {
                            "call": {"name": "flask.Blueprint"},
                            "strings": [
                                {"position": 0, "value": "items"},
                                {"position": "url_prefix", "value": "/items"},
                            ],
                            "bound": "app.items.bp",
                        },
                    },
                },
            ],
        )

    def test_a_fastapi_router_and_its_inclusion(self):
        files = {
            "app/users.py": (
                "from fastapi import APIRouter\n"
                "router = APIRouter(prefix='/users')\n"
                "@router.get('/{user_id}')\n"
                "async def read(user_id: int):\n"
                "    pass\n"
            ),
            "app/main.py": (
                "from fastapi import FastAPI\n"
                "from app import users\n"
                "app = FastAPI()\n"
                "app.include_router(users.router, prefix='/api')\n"
            ),
        }

        self.assertEqual(
            argument_uses(files, "app/users.py", "get"),
            [("/{user_id}", 0, ["fastapi.APIRouter"], "app.users.router", True, 3)],
        )
        self.assertEqual(
            argument_uses(files, "app/main.py", "include_router"),
            [
                (None, 0, ["fastapi.FastAPI"], "app.main.app", False, 4),
                ("/api", "prefix", ["fastapi.FastAPI"], "app.main.app", False, 4),
            ],
        )


if __name__ == "__main__":
    unittest.main()
```

```python edit path=readers/python/tests/test_names.py
<<<<<<< find
            ],
        )

    def test_a_namespace_package_is_no_module_but_holds_modules(self):
        files = {"app.py": "import space\nfrom space import loose\n", "space/loose.py": ""}

=======
            ],
        )

    def test_a_star_import_of_a_module_also_in_the_standard_library_gives_its_names(self):
        files = {
            "app/jobs.py": "from string import *\n\nFailed\nOther\n",
            "string.py": "class Failed(Exception):\n    pass\n",
        }

        self.assertEqual(
            references(files, "app/jobs.py")[1:],
            [{"to": {"name": "Failed"}, "line": 3, "candidates": ["string.Failed"]}],
        )

    def test_a_namespace_package_is_no_module_but_holds_modules(self):
        files = {"app.py": "import space\nfrom space import loose\n", "space/loose.py": ""}

>>>>>>> replace
<<<<<<< find
            [
                {"within": "app.run", "to": {"name": "print", "package": "stdlib"}, "line": 2},
                {"within": "app.run", "to": {"name": "len", "package": "stdlib"}, "line": 2},
                unresolved("missing", 2, "app.run"),
            ],
        )

=======
            [
                {"within": "app.run", "to": {"name": "print", "package": "stdlib"}, "line": 2},
                {"within": "app.run", "to": {"name": "len", "package": "stdlib"}, "line": 2},
                # A use passed to a call names the call and its position.
                {**unresolved("missing", 2, "app.run"), "call": {"call": {"name": "print"}, "position": 2}},
            ],
        )

>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python
```

Expected: FAILED (failures=13): the read has no strings and no call on its references.

- [ ] **Step 3: Write the code**

The code below, as the task's opening says.

```python edit path=readers/python/yak_reader/project.py
<<<<<<< find
        "path": module.path,
        "declarations": resolver.index.declarations(module),
        "references": uses.references,
        "relations": uses.relations,
    }
=======
        "path": module.path,
        "declarations": resolver.index.declarations(module),
        "references": uses.references,
        "strings": uses.strings,
        "relations": uses.relations,
    }
>>>>>>> replace
```

```python edit path=readers/python/yak_reader/resolve.py
<<<<<<< find
            return Found(Builtin(name), Builtin(name))

        return Found(MISSING, MISSING)

    def bound(self, name: str, context: Context) -> Found:
        """What a name a scope binds resolves to. A name only imports give names what they import: one import's
=======
            return Found(Builtin(name), Builtin(name))

        return Found(MISSING, MISSING)

    def local_scope(self, name: str, context: Context) -> Scope | None:
        """The function or comprehension scope a name used in a scope is local to, or nothing when it is a
        module's, a class's or a built-in."""
        scope = context.scope

        if name in scope.globals:
            return None

        first = True

        while scope is not None:
            if (first or scope.kind != "class") and scope.binds(name):
                return scope if scope.kind in ("function", "comprehension") else None

            first = False
            scope = scope.parent

        return None

    def bound(self, name: str, context: Context) -> Found:
        """What a name a scope binds resolves to. A name only imports give names what they import: one import's
>>>>>>> replace
<<<<<<< find
        return self.calls[id(scope)]

    def starred(self, name: str, module: Module) -> Found | None:
        """A name a module's `from ... import *` may give: the project module's that declares it, or what an
        import from outside the project may hold."""
        for node in module.scopes.module.stars:
            found = self.module_of(node, module)

            if isinstance(found, Sym) and found.symbol.kind == "module":
                member = self.member(found.symbol, name)

                if member is not None:
                    return Found(member, self.held(member))
            elif isinstance(found, Ext):
                outside = self.attribute_of(found, name)
                return Found(outside, outside)

        return None

=======
        return self.calls[id(scope)]

    def starred(self, name: str, module: Module) -> Found | None:
        """A name a module's `from ... import *` may give: what a module of the project the import names holds
        of that name, or what a module outside the project may hold."""
        for node in module.scopes.module.stars:
            if id(node) in self.busy:
                continue

            self.busy.add(id(node))

            try:
                found = self.attribute_of(self.module_of(node, module), name)
            finally:
                self.busy.discard(id(node))

            if not isinstance(found, Missing):
                return Found(found, self.held(found))

        return None

>>>>>>> replace
```

```python edit path=readers/python/yak_reader/uses.py
<<<<<<< find

from .resolve import (
    LOCAL,
    UNKNOWN,
    Builtin,
    Context,
=======

from .resolve import (
    LOCAL,
    MISSING,
    UNKNOWN,
    Builtin,
    Context,
>>>>>>> replace
<<<<<<< find
)
from .scopes import COMPREHENSIONS, FUNCTIONS
from .symbols import Module, Symbol


@dataclass
=======
)
from .scopes import COMPREHENSIONS, FUNCTIONS
from .symbols import Module, Symbol
from .values import NOT_STRING, Strings


@dataclass
>>>>>>> replace
<<<<<<< find
        self.module = module
        self.references: list[dict] = []
        self.relations: list[dict] = []

    def run(self) -> "Uses":
        """Walks the module."""
=======
        self.module = module
        self.references: list[dict] = []
        self.relations: list[dict] = []
        self.strings: list[dict] = []
        self.values = Strings(resolver)

    def run(self) -> "Uses":
        """Walks the module."""
>>>>>>> replace
<<<<<<< find
        """Walks one statement."""
        if isinstance(node, (*FUNCTIONS, ast.ClassDef)):
            self.definition(node, context, within)
        elif isinstance(node, (ast.Import, ast.ImportFrom)):
            self.imports(node, context, within)
        else:
=======
        """Walks one statement."""
        if isinstance(node, (*FUNCTIONS, ast.ClassDef)):
            self.definition(node, context, within)
        elif isinstance(node, (ast.Assign, ast.AnnAssign)):
            self.declared(node, context, within)

            for child in ast.iter_child_nodes(node):
                self.expression(child, context, within)
        elif isinstance(node, (ast.Import, ast.ImportFrom)):
            self.imports(node, context, within)
        else:
>>>>>>> replace
<<<<<<< find
        inner = symbol.full if symbol is not None else within

        for decorator in node.decorator_list:
            self.expression(decorator, context, inner)

        if isinstance(node, ast.ClassDef):
            for value in [*node.bases, *(keyword.value for keyword in node.keywords)]:
=======
        inner = symbol.full if symbol is not None else within

        for decorator in node.decorator_list:
            if isinstance(decorator, ast.Call):
                self.call(decorator, context, inner, decorator=True)
            else:
                self.expression(decorator, context, inner)

        if isinstance(node, ast.ClassDef):
            for value in [*node.bases, *(keyword.value for keyword in node.keywords)]:
>>>>>>> replace
<<<<<<< find
    def expression(self, node: ast.expr, context: Context, within: str | None) -> None:
        """Walks an expression."""
        if isinstance(node, ast.Call):
            if isinstance(node.func, (ast.Name, ast.Attribute)):
                self.report(self.chain(node.func, context, within, called=True), node.func.lineno, within)
            else:
                self.expression(node.func, context, within)

            for argument in [*node.args, *(keyword.value for keyword in node.keywords)]:
                self.expression(argument, context, within)
        elif isinstance(node, (ast.Name, ast.Attribute)):
            if isinstance(node.ctx, ast.Load):
                self.report(self.chain(node, context, within), node.lineno, within)
=======
    def expression(self, node: ast.expr, context: Context, within: str | None) -> None:
        """Walks an expression."""
        if isinstance(node, ast.Call):
            self.call(node, context, within)
        elif isinstance(node, (ast.Name, ast.Attribute)):
            if isinstance(node.ctx, ast.Load):
                self.report(self.chain(node, context, within), node.lineno, within)
>>>>>>> replace
<<<<<<< find
                    self.expression(child.value, context, within)
                else:
                    self.parts(child, context, within)

    def chain(self, node: ast.expr, context: Context, within: str | None, called: bool = False) -> Resolved:
        """What a name or an attribute chain resolves to, its parts' references gathered to report first;
=======
                    self.expression(child.value, context, within)
                else:
                    self.parts(child, context, within)

    def declared(self, node: ast.Assign | ast.AnnAssign, context: Context, within: str | None) -> None:
        """A string a name bound once is given, as a declared value."""
        targets = node.targets if isinstance(node, ast.Assign) else [node.target]

        if node.value is None or len(targets) != 1 or not isinstance(targets[0], ast.Name):
            return

        name = targets[0].id

        if context.scope.once(name) is None:
            return

        value = self.values.value(node.value, context)

        if isinstance(value, (str, list)):
            self.strings.append(self.use(within, value, {"declared": name}, node.lineno))

    def call(self, node: ast.Call, context: Context, within: str | None, decorator: bool = False) -> None:
        """A call: its callee's uses, then each argument's string use and uses, each with the call, its
        position or name, and its receiver chain, on the call's own line (yak-graph Python spec PYF-2, PYF-2a,
        PYF-5, PYF-9). A `getattr` whose name is not a constant chooses a member at run time, which could be
        any of the project's, so it is unresolved (yak-graph Python spec PYF-7)."""
        if isinstance(node.func, (ast.Name, ast.Attribute)):
            resolved = self.chain(node.func, context, within, called=True)

            run_time = len(node.args) >= 2 and not isinstance(self.values.value(node.args[1], context), str)

            if resolved.refers == Builtin("getattr") and run_time:
                resolved.refers = MISSING

            self.report(resolved, node.func.lineno, within)
        else:
            self.expression(node.func, context, within)

        target = self.call_target(node.func, context)
        argument = None

        if target is not None:
            argument = {"call": target}
            receiver = self.receiver(node.func, context, 0)

            if receiver is not None:
                argument["receiver"] = receiver

        given = [(index, value) for index, value in enumerate(node.args)]
        given += [(keyword.arg, keyword.value) for keyword in node.keywords if keyword.arg is not None]

        for position, value in given:
            if argument is not None and not isinstance(value, ast.Starred):
                site = {**argument, "position": position}

                if decorator:
                    site["decorator"] = True

                for found in self.passed(value, position, context):
                    self.strings.append(self.use(within, found, {"argument": site}, node.lineno))

                if isinstance(value, (ast.Name, ast.Attribute)) and isinstance(value.ctx, ast.Load):
                    resolved = self.chain(value, context, within)
                    self.references.extend(resolved.before)

                    for reference in self.target(resolved.refers, resolved.written, node.lineno, within):
                        reference["call"] = {key: site[key] for key in ("call", "position", "receiver") if key in site}
                        self.references.append(reference)

                    continue

            self.expression(value, context, within)

        for keyword in node.keywords:
            if keyword.arg is None:
                self.expression(keyword.value, context, within)

    def passed(self, value: ast.expr, position: int | str, context: Context) -> list:
        """The string values an argument gives: one for each element of a list or tuple of strings, else its
        own; none for a positional argument that is no string, and an unknown one for a named one, since every
        argument given by name is reported (yak-graph Python spec PYF-4)."""
        if isinstance(value, (ast.List, ast.Tuple)):
            found = [self.values.value(element, context) for element in value.elts]

            if found and all(isinstance(element, (str, list)) for element in found):
                return found

            return [None]

        found = self.values.value(value, context)

        if found is NOT_STRING:
            return [None] if isinstance(position, str) else []

        return [found]

    def call_target(self, func: ast.expr, context: Context) -> dict | None:
        """The callee as a call names it (yak-graph Python spec PYF-2a): the names and attributes joined by
        dots, with a name an import gives written as the dotted name it imports; the attribute alone when it
        is called on a call's result or on a name bound once to a call; with its full name when it is the
        project's."""
        resolver = self.resolver

        if isinstance(func, ast.Name):
            found = resolver.name(func.id, context).refers
            name = func.id

            if isinstance(found, Ext):
                name = found.name
            elif isinstance(found, Sym) and found.symbol.path != self.module.path:
                name = found.symbol.full
        elif isinstance(func, ast.Attribute):
            if self.origin(func.value, context) is not None:
                name = func.attr
            else:
                head = written_head(func, context, resolver, self.module.path)
                name = f"{head}.{func.attr}" if head else func.attr
        else:
            return None

        target = {"name": name}
        value = resolver.evaluate(func, context)

        if isinstance(value, Sym) and value.symbol.kind in ("function", "member", "type"):
            target["full"] = value.symbol.full

        return target

    def origin(self, node: ast.expr, context: Context) -> tuple[ast.Call, Context, str | None] | None:
        """The call a callee's receiver is the result of: a call itself, or a name bound once to one, by `=`
        or `with ... as`, in the function or at a module's top level, in this module or another (yak-graph
        Python spec PYF-5); with the full name of the symbol the name is, at a module's or class's top level."""
        resolver = self.resolver

        if isinstance(node, ast.Call):
            return node, context, None

        if not isinstance(node, ast.Name):
            return None

        local = resolver.local_scope(node.id, context)

        if local is not None:
            binding = local.once(node.id)

            if binding is not None and binding.kind in ("assign", "with") and isinstance(binding.value, ast.Call):
                return binding.value, Context(context.module, local), None

            return None

        found = resolver.name(node.id, context).refers

        if isinstance(found, Sym) and found.symbol.kind == "member" and found.symbol.binding is not None:
            binding = found.symbol.binding

            if binding.kind in ("assign", "with") and isinstance(binding.value, ast.Call):
                return binding.value, resolver.defining(found.symbol), found.symbol.full

        return None

    def receiver(self, func: ast.expr, context: Context, depth: int) -> dict | None:
        """The receiver chain of a call made on another call's result: that call, its string arguments, its
        own receiver, and the symbol its result is bound to."""
        if not isinstance(func, ast.Attribute) or depth > 8:
            return None

        origin = self.origin(func.value, context)

        if origin is None:
            return None

        call, where, bound = origin
        target = self.call_target(call.func, where)

        if target is None:
            return None

        receiver: dict = {"call": target, "strings": self.given(call, where)}
        outer = self.receiver(call.func, where, depth + 1)

        if outer is not None:
            receiver["outer"] = outer

        if bound is not None:
            receiver["bound"] = bound

        return receiver

    def given(self, call: ast.Call, context: Context) -> list[dict]:
        """A receiver's call's string arguments: each positional one it can read, and every named one, with
        no value when it cannot read it."""
        found = []

        for index, value in enumerate(call.args):
            if isinstance(value, ast.Starred):
                break

            worked = self.values.value(value, context)

            if isinstance(worked, (str, list)):
                found.append({"position": index, "value": worked})

        for keyword in call.keywords:
            if keyword.arg is not None:
                worked = self.values.value(keyword.value, context)
                found.append({"position": keyword.arg, "value": worked if isinstance(worked, (str, list)) else None})

        return found

    def use(self, within: str | None, value: object, site: dict, line: int) -> dict:
        """A string use."""
        found: dict = {} if within is None else {"within": within}
        found.update({"value": value, "site": site, "line": line})

        return found

    def chain(self, node: ast.expr, context: Context, within: str | None, called: bool = False) -> Resolved:
        """What a name or an attribute chain resolves to, its parts' references gathered to report first;
>>>>>>> replace
<<<<<<< find
        return [reference]


def names_itself(resolved: Resolved) -> bool:
    """Whether a chain's part is what it names, a module, a namespace package, a class or something outside the
    project, so its attribute's use stands for it; a name holding a value is a use of its own."""
=======
        return [reference]


def written_head(func: ast.Attribute, context: Context, resolver: Resolver, path: str) -> str | None:
    """A callee's names and attributes before its own, joined by dots, the first name written as the dotted
    name its import imports; nothing when they are not names and attributes alone."""
    parts = []
    node = func.value

    while isinstance(node, ast.Attribute):
        parts.append(node.attr)
        node = node.value

    if not isinstance(node, ast.Name):
        return None

    found = resolver.name(node.id, context).refers
    head = node.id

    if isinstance(found, Ext):
        head = found.name
    elif isinstance(found, Sym) and found.symbol.path != path and found.symbol.kind in ("module", "type"):
        head = found.symbol.full

    return ".".join([head, *reversed(parts)])


def names_itself(resolved: Resolved) -> bool:
    """Whether a chain's part is what it names, a module, a namespace package, a class or something outside the
    project, so its attribute's use stands for it; a name holding a value is a use of its own."""
>>>>>>> replace
```

```python path=readers/python/yak_reader/values.py
"""A string's value (yak-graph spec FACT-4; yak-graph Python spec PYF-4): a constant, worked out through names
bound once, in a function, at a module's or a class's top level, imported from another module of the
project, or read as a class attribute; a template of constant parts and holes for an f-string, a `+`
concatenation, a `%` format or a `.format(...)` call on a constant; or a value known only at run time.

A value is written as the protocol writes it: text for a constant, a list of text and `None` holes for a
template, and `None` for a value known only at run time. `NOT_STRING` marks an expression that is no string
at all, as a number or a function.
"""

import ast
import re

from .resolve import Context, Resolver, Sym

NOT_STRING = object()
"""An expression that is no string: a number, `None`, a boolean, bytes, a dict, a set or a function."""

PERCENT = re.compile(r"%(?:\([^)]*\))?[#0\- +]*(?:\*|\d+)?(?:\.(?:\*|\d+))?[hlL]?([diouxXeEfFgGcrsa%])")
"""A `%` format's conversion, as `%s`, `%(name)s` or `%5.2f`."""


class Strings:
    """Works out strings' values in a project."""

    def __init__(self, resolver: Resolver):
        self.resolver = resolver
        self.busy: set[int] = set()
        self.through: dict[int, bool] = {}

    def value(self, node: ast.expr, context: Context) -> object:
        """An expression's value, or `NOT_STRING`."""
        if id(node) in self.busy:
            return None

        self.busy.add(id(node))

        try:
            return self.worked_out(node, context)
        finally:
            self.busy.discard(id(node))

    def worked_out(self, node: ast.expr, context: Context) -> object:
        """An expression's value, worked out."""
        if isinstance(node, ast.Constant):
            return node.value if isinstance(node.value, str) else NOT_STRING

        if isinstance(node, ast.JoinedStr):
            return template(self.formatted(part, context) for part in node.values)

        if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Add):
            left, right = self.value(node.left, context), self.value(node.right, context)

            if left is NOT_STRING or right is NOT_STRING or (left is None and right is None):
                return None

            return template([*pieces(left), *pieces(right)])

        if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Mod):
            left = self.value(node.left, context)
            return percent(left) if isinstance(left, str) else None

        if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) and node.func.attr == "format":
            text = self.value(node.func.value, context)
            return formatted(text) if isinstance(text, str) else None

        if isinstance(node, (ast.Name, ast.Attribute)):
            return self.named(node, context)

        if isinstance(node, (ast.Lambda, ast.Dict, ast.Set, ast.DictComp, ast.SetComp)):
            return NOT_STRING

        return None

    def formatted(self, part: ast.expr, context: Context) -> list:
        """An f-string's part as template pieces: its text, or the constant a hole holds, or a hole."""
        if isinstance(part, ast.Constant):
            return [part.value]

        if isinstance(part, ast.FormattedValue) and part.conversion == -1 and part.format_spec is None:
            value = self.value(part.value, context)

            if isinstance(value, str):
                return [value]

        return [None]

    def named(self, node: ast.Name | ast.Attribute, context: Context) -> object:
        """The value of a name bound once to a string: a local, a module's or a class's name, or one imported
        from another module of the project."""
        resolver = self.resolver

        if isinstance(node, ast.Name):
            local = resolver.local_scope(node.id, context)

            if local is not None:
                binding = local.once(node.id)

                if binding is not None and binding.kind == "assign" and binding.value is not None:
                    return self.value(binding.value, Context(context.module, local))

                return None

            found = resolver.name(node.id, context).refers
        else:
            base = resolver.evaluate(node.value, context)
            found = resolver.attribute_of(base, node.attr)

        if isinstance(found, Sym) and found.symbol.kind == "member" and found.symbol.binding is not None:
            binding = found.symbol.binding

            if binding.kind == "assign" and binding.value is not None and not self.assigned_through(found):
                return self.value(binding.value, resolver.defining(found.symbol))

        return None

    def assigned_through(self, found: Sym) -> bool:
        """Whether a class's name is assigned through the class anywhere in the project, as `Config.BASE = ...`,
        so it is not bound once."""
        symbol = found.symbol

        if symbol.owner is None or symbol.owner.kind != "type":
            return False

        if id(symbol) not in self.through:
            self.through[id(symbol)] = self.assigned_anywhere(symbol)

        return self.through[id(symbol)]

    def assigned_anywhere(self, symbol) -> bool:
        """Whether any module of the project assigns a class's name through the class."""
        resolver = self.resolver

        for module in resolver.index.modules.values():
            for scope, name, attribute, _ in module.scopes.through_attributes:
                if attribute == symbol.name:
                    owner = resolver.name(name, Context(module, scope)).holds

                    if isinstance(owner, Sym) and owner.symbol is symbol.owner:
                        return True

        return False


def pieces(value: object) -> list:
    """A value as template pieces."""
    if isinstance(value, str):
        return [value]

    if isinstance(value, list):
        return value

    return [None]


def template(parts) -> object:
    """Template pieces as a value: adjacent text joined, empty text dropped, and a constant when there is no
    hole."""
    joined: list = []

    for part in [piece for group in parts for piece in (group if isinstance(group, list) else [group])]:
        if part is None:
            if not joined or joined[-1] is not None:
                joined.append(None)
        elif part:
            if joined and isinstance(joined[-1], str):
                joined[-1] += part
            else:
                joined.append(part)

    if all(isinstance(part, str) for part in joined):
        return "".join(joined)

    return joined


def percent(text: str) -> object:
    """A `%` format of a constant as a template: a hole for each conversion, `%%` a `%`."""
    parts: list = []
    last = 0

    for match in PERCENT.finditer(text):
        parts.append(text[last : match.start()])
        parts.append("%" if match.group(1) == "%" else None)
        last = match.end()

    parts.append(text[last:])

    return template(parts)


def formatted(text: str) -> object:
    """A `.format(...)` call on a constant as a template: a hole for each field, `{{` and `}}` a brace."""
    parts: list = []
    index = 0

    while index < len(text):
        if text.startswith("{{", index) or text.startswith("}}", index):
            parts.append(text[index])
            index += 2
        elif text[index] == "{":
            end = text.find("}", index)

            if end < 0:
                parts.append(text[index:])
                break

            parts.append(None)
            index = end + 1
        else:
            parts.append(text[index])
            index += 1

    return template(parts)
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
uv run --no-project --python 3.11 python -B -m unittest discover -s readers/python/tests -t readers/python
```

Expected: OK, 62 tests.

- [ ] **Step 5: Commit**

```bash
git add readers/python/tests/test_calls.py readers/python/tests/test_names.py readers/python/yak_reader/project.py readers/python/yak_reader/resolve.py readers/python/yak_reader/uses.py readers/python/yak_reader/values.py
git commit -m "feat(python): report python calls, their strings and receivers"
```

Expected: one commit, the hooks passing.
