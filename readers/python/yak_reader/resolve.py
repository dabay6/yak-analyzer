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

OBJECT = frozenset(dir(object)) | frozenset(dir(type))
"""The members every class and its instances have from Python itself, as `__class__` or `mro`."""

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
        self.orders: dict[int, list] = {}
        self.calls: dict[int, dict[str, set[str]]] = {}
        self.types: list[Symbol] | None = None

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

        star = self.starred(name, context.module, bare=True)

        if star is not None:
            return star

        if name in BUILTINS:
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
        target, or, for imports in more than one place, each of them as a candidate (yak-graph Python spec
        PYF-1)."""
        scope = context.scope
        bindings = scope.bindings.get(name, [])

        if bindings and name not in scope.spoiled and all(binding.kind == "import" for binding in bindings):
            found = [self.imported(name, binding.node, context.module) for binding in bindings]
            value = found[0] if len(found) == 1 else several(found)

            return Found(value, self.held(value))

        if scope.kind in ("function", "comprehension"):
            return Found(LOCAL, self.local(name, context))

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

        for base in map(unsubscripted, cls.nodes[0].bases):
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

    def starred(self, name: str, module: Module, bare: bool = False) -> Found | None:
        """A name a module's `from ... import *` may give: what a module of the project the import names holds
        of that name, or what a module outside the project may hold. `bare` is for a name used on its own, which
        may also be a built-in's."""
        for node in module.scopes.module.stars:
            if id(node) in self.busy:
                continue

            self.busy.add(id(node))

            try:
                found = self.attribute_of(self.module_of(node, module), name)
            finally:
                self.busy.discard(id(node))

            # A module outside the project may hold any name, which is no reason to think it holds a built-in's,
            # so a later `*` of the project may still give a name used on its own (yak-graph Python spec PYF-3). A
            # module's attribute never falls back to a built-in, so there the outside module's `*` gives it.
            if bare and name in BUILTINS and isinstance(found, Ext):
                continue

            if not isinstance(found, Missing):
                return Found(found, self.held(found))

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
            if base.symbol.kind == "type":
                return self.lookup(base.symbol, name)

            if base.symbol.kind == "module":
                found = self.member(base.symbol, name)

                if found is None and base.symbol.kind == "module":
                    star = self.starred(name, self.index.modules[base.symbol.path])
                    found = star.refers if star is not None else None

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
            return MISSING if found is None else found

        if isinstance(base, Ext):
            dotted = f"{base.name}.{name}"
            return Ext(dotted, base.module, base.package, base.instance)

        if isinstance(base, Several):
            return self.attribute_of_several(base, name)

        if isinstance(base, Missing):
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

        if isinstance(node, (ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)):
            return LITERAL

        return UNKNOWN

    def called(self, callee: Value) -> Value:
        """The value a call's result holds."""
        if isinstance(callee, Ext):
            return Ext(callee.name, callee.module, callee.package, True)

        if isinstance(callee, Builtin):
            return LITERAL

        if isinstance(callee, Sym) and callee.symbol.kind == "type":
            return Inst(callee.symbol)

        if isinstance(callee, Sym) and callee.symbol.nodes and callee.symbol.kind in ("function", "member"):
            return self.returns(callee.symbol)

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


def unsubscripted(base: ast.expr) -> ast.expr:
    """A base class as its class, without the type arguments it is given (`Repository[User]` is
    `Repository`)."""
    return base.value if isinstance(base, ast.Subscript) else base
