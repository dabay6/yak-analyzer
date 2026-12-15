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
