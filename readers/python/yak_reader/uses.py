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
    MISSING,
    UNKNOWN,
    Builtin,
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
    unsubscripted,
)
from .scopes import COMPREHENSIONS, FUNCTIONS, TYPE_ALIAS
from .symbols import Module, Symbol
from .values import NOT_STRING, Strings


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
        self.strings: list[dict] = []
        self.values = Strings(resolver)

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
        elif isinstance(node, (ast.Assign, ast.AnnAssign)):
            self.declared(node, context, within)

            for child in ast.iter_child_nodes(node):
                self.expression(child, context, within)
        elif isinstance(node, (ast.Import, ast.ImportFrom)):
            self.imports(node, context, within)
        elif isinstance(node, TYPE_ALIAS):
            self.expression(node.value, self.generic(node, context, within), within)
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
        body in its own scope. Its bases and annotations see its type parameters."""
        symbol = self.resolver.index.node_symbols.get(id(node))
        inner = symbol.full if symbol is not None else within

        for decorator in node.decorator_list:
            if isinstance(decorator, ast.Call):
                self.call(decorator, context, inner, decorator=True)
            else:
                self.expression(decorator, context, inner)

        generic = self.generic(node, context, inner)

        if isinstance(node, ast.ClassDef):
            for value in [*node.bases, *(keyword.value for keyword in node.keywords)]:
                self.expression(value, generic, inner)

            if symbol is not None:
                self.extends(node, symbol.full, generic)

                if node is symbol.nodes[0]:
                    self.overrides(symbol)
        else:
            arguments = node.args
            every = [*arguments.posonlyargs, *arguments.args, *arguments.kwonlyargs, arguments.vararg, arguments.kwarg]

            for value in [*arguments.defaults, *arguments.kw_defaults]:
                if value is not None:
                    self.expression(value, context, inner)

            for argument in every:
                if argument is not None and argument.annotation is not None:
                    self.expression(argument.annotation, generic, inner)

            if node.returns is not None:
                self.expression(node.returns, generic, inner)

        self.body(node.body, Context(self.module, self.module.scopes.of(node)), inner)

    def generic(self, node: ast.AST, context: Context, within: str | None) -> Context:
        """Where a generic `def`, `class` or `type` alias sees its type parameters, their bounds and defaults
        walked there; the context given when it has none."""
        scope = self.module.scopes.generic(node, context.scope)

        if scope is context.scope:
            return context

        inner = Context(self.module, scope)

        for param in node.type_params:
            for value in ast.iter_child_nodes(param):
                self.expression(value, inner, within)

        return inner

    def extends(self, node: ast.ClassDef, full: str, context: Context) -> None:
        """A class's relation to each base class of the project (yak-graph Python spec PYF-8)."""
        for base in map(unsubscripted, node.bases):
            value = self.resolver.evaluate(base, context)

            if isinstance(value, Sym) and value.symbol.kind == "type":
                relation = {"from": full, "to": {"name": ast.unparse(base), "full": value.symbol.full}}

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
        if isinstance(node, ast.Call):
            self.call(node, context, within)
        elif isinstance(node, (ast.Name, ast.Attribute)):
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
            elif isinstance(found, Sym) and found.symbol.path != context.module.path:
                name = found.symbol.full
        elif isinstance(func, ast.Attribute):
            if self.origin(func.value, context) is not None:
                name = func.attr
            else:
                head = written_head(func, context, resolver, context.module.path)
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
        `called` when it is a call's callee."""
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
