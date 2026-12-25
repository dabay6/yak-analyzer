"""The scopes of a Python file, and the names each binds: which are bound once, and how (yak-graph Python spec,
the Terms' "bound once").

A scope is a module, a class body, a function or a lambda, a comprehension, or the type parameters of a generic
`def`, `class` or `type` alias (Python 3.12+), which are a function's scope around it. A name is bound once in a scope
when exactly one binding in it gives the name, counting every branch: one `=` assignment to the plain name
(an annotated one with a value included), one `def` or `class`, one import, one `with ... as`, or a
function's parameter. A second binding of any of these kinds, or a `for` or comprehension target,
`except ... as`, `:=`, an augmented assignment, `del`, a target inside a tuple or list, a `match` capture, or
a `global` or `nonlocal` statement anywhere in the scope, spoils it. So does a function's `global` binding of
a module's name, and an assignment through a class (`Config.BASE = ...`) of a class's name, which the
project's index applies.
"""

# cspell:ignore finalbody orelse

import ast
from dataclasses import dataclass, field

FUNCTIONS = (ast.FunctionDef, ast.AsyncFunctionDef)
COMPREHENSIONS = (ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)
TYPE_ALIAS = getattr(ast, "TypeAlias", ())
"""A `type X = ...` statement, on Python 3.12+; nothing before."""


@dataclass(eq=False)
class Binding:
    """One binding of a name: its kind (`assign`, `def`, `class`, `import`, `with` or `param`), the node that
    gives it, its line, and the value and annotation it gives where it gives them."""

    kind: str
    node: ast.AST
    line: int
    value: ast.expr | None = None
    annotation: ast.expr | None = None
    scope: "Scope | None" = None
    """For an instance attribute, the method's scope that assigns it."""


@dataclass(eq=False)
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

    def generic(self, node: ast.AST, scope: Scope) -> Scope:
        """The scope a generic `def`, `class` or `type` alias's type parameters are bound in, or the scope given
        when it has none."""
        params = getattr(node, "type_params", None)

        return self.of(params[0]) if params else scope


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
            self.expressions([*node.decorator_list, *defaults(node.args)])
            scope.bind(node.name, Binding("def", node, node.lineno))
            generic = self.generic(node)
            generic.expressions(annotations_of(node))
            generic.function(node, scope)
        elif isinstance(node, ast.ClassDef):
            self.expressions(node.decorator_list)
            scope.bind(node.name, Binding("class", node, node.lineno))
            generic = self.generic(node)
            generic.expressions([*node.bases, *(keyword.value for keyword in node.keywords)])
            inner = generic.start(node, "class")
            Binder(self.scopes, inner).body(node.body)
        elif isinstance(node, TYPE_ALIAS):
            scope.bind(node.name.id, Binding("assign", node, node.lineno))
            self.generic(node).expressions([node.value])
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
                self.target(node.target, node.lineno, None, None)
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
                        Binding("assign", target, line, value, annotation, scope)
                    )
        else:
            self.expressions([target])

    def spoil_all(self, target: ast.expr, line: int, declares: bool = False) -> None:
        """Spoils every plain name a target binds, through its tuples, lists and starred parts, and walks the
        rest of it: an attribute or a subscript binds no name, so the names inside it are only read, and an
        attribute is recorded for the class or instance it is assigned through, as a plain one is."""
        if isinstance(target, ast.Name):
            self.scope.spoil(target.id, line, declares)
        elif isinstance(target, (ast.Tuple, ast.List)):
            for element in target.elts:
                self.spoil_all(element, line, declares)
        elif isinstance(target, ast.Starred):
            self.spoil_all(target.value, line, declares)
        elif isinstance(target, ast.Attribute):
            self.target(target, line, None, None)
        else:
            self.expressions([target])

    def imports(self, node: ast.Import | ast.ImportFrom) -> None:
        """Records the names an import binds, and a `from ... import *`."""
        for alias in node.names:
            if alias.name == "*":
                self.scope.stars.append(node)
                continue

            name = alias.asname or (alias.name if isinstance(node, ast.ImportFrom) else alias.name.split(".")[0])
            self.scope.bind(name, Binding("import", node, node.lineno))

    def generic(self, node: ast.AST) -> "Binder":
        """The binder for what a generic `def`, `class` or `type` alias sees its type parameters in: a scope of
        its own that binds them, with their bounds and defaults walked in it; or this one when it has none."""
        params = getattr(node, "type_params", None)

        if not params:
            return self

        inner = self.start(params[0], "function")

        for param in params:
            inner.bind(param.name, Binding("param", param, param.lineno))

        binder = Binder(self.scopes, inner)
        binder.expressions([value for param in params for value in ast.iter_child_nodes(param)])

        return binder

    def function(self, node: ast.FunctionDef | ast.AsyncFunctionDef | ast.Lambda, owner: Scope | None = None) -> None:
        """Starts a function's scope with its parameters, and walks its body; `owner` is the scope the `def` is
        in, when its type parameters' scope is between them."""
        owner = owner or self.scope
        inner = self.start(node, "function")
        arguments = node.args
        every = [*arguments.posonlyargs, *arguments.args, *arguments.kwonlyargs]
        every += [argument for argument in (arguments.vararg, arguments.kwarg) if argument is not None]

        for argument in every:
            inner.bind(argument.arg, Binding("param", argument, argument.lineno, None, argument.annotation))

            if argument.annotation is not None:
                inner.annotations[argument.arg] = argument.annotation

        positional = [*arguments.posonlyargs, *arguments.args]

        if owner.kind == "class" and not isinstance(node, ast.Lambda):
            inner.method_of = owner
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
