"""A string's value (yak-graph spec FACT-4; yak-graph Python spec PYF-4): a constant, worked out through names
bound once, in a function, at a module's or a class's top level, imported from another module of the
project, or read as a class attribute; a template of constant parts and holes for an f-string, a `+`
concatenation, a `%` format or a `.format(...)` call on a constant; or a value known only at run time.

A value is written as the protocol writes it: text for a constant, a list of text and `None` holes for a
template, and `None` for a value known only at run time. `NOT_STRING` marks an expression that is no string
at all, as a number or a function.
"""

# cspell:ignore dioux Gcrsa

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
