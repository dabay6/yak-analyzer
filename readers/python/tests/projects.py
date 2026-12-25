"""Made-up projects for the tests: each written to a new temporary folder, read, and checked unchanged."""

# cspell:ignore dedented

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
