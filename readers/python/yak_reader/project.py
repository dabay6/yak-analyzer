"""Reading one project: every file given, in the order given, each said as read, as not parsing, or as
noted and skipped (yak-graph spec FACT-1, FACT-5; yak-graph Python spec PYR-2, PYR-4)."""

import ast

from .packages import read_packages
from .source import OUTSIDE, Outside, parse, why
from .resolve import Resolver
from .symbols import Index, Module
from .uses import Uses


def read_project(root: str, files: list[str]) -> list[dict]:
    """The facts of a project's files given, as the reader's messages, in the order the files were given."""
    trees: dict[str, ast.Module] = {}
    packages = read_packages(root, files)
    said: dict[str, list[dict]] = dict(packages.said)

    for path in files:
        if not path.lower().endswith(".py"):
            continue

        try:
            trees[path] = parse(root, path)
        except Outside:
            said[path] = [{"type": "note", "path": path, "text": OUTSIDE}]
        except Exception as error:  # noqa: BLE001 - a failure of any kind is the file's (PYR-4)
            said[path] = [{"type": "unparsed", "path": path, "reason": why(error)}]

    index = Index()

    for path, tree in list(trees.items()):
        try:
            index.add(path, tree)
        except Exception as error:  # noqa: BLE001 - a failure of any kind is the file's (PYR-4)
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
        "strings": uses.strings,
        "relations": uses.relations,
    }
