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
