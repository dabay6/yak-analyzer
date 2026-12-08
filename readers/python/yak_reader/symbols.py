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


@dataclass(eq=False)
class Symbol:
    """A symbol a file declares; two are the same only when they are one."""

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
    node_symbols: dict[int, Symbol] = field(default_factory=dict)
    """Each symbol a `def` or `class` gives, by the node."""
    scope_symbols: dict[int, Symbol] = field(default_factory=dict)
    """Each class, by its body's scope."""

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
            # For a class given more than once in its scope, the symbol an earlier body gives the name, which a
            # later body's binding of it joins, so it stays one symbol at its first line.
            existing = owner.members.get(name)

            if shaped:
                if existing is not None:
                    # The earlier body's way of giving the name stands, as the first binding's does in one body.
                    symbol = existing
                    symbol.binding = None
                    kind = symbol.kind
                    shape = "class" if kind == "type" else "def"
                else:
                    shape = shaped[0].kind
                    kind = "type" if shape == "class" else ("member" if in_class else "function")
                    symbol = self.symbol(module, owner, name, kind, line)

                nodes = [binding.node for binding in shaped if binding.kind == shape]
                scopes = [module.scopes.of(node) for node in nodes]

                symbol.nodes = [*symbol.nodes, *nodes]
                symbol.scopes = [*symbol.scopes, *scopes]

                for node in nodes:
                    self.node_symbols[id(node)] = symbol

                if kind == "type":
                    for body in scopes:
                        self.scope_symbols[id(body)] = symbol
                        self.declare(module, body, symbol)

                    self.attributes(module, symbol)
            elif valued and existing is not None:
                existing.binding = None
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
