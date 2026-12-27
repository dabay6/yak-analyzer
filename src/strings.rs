//! The string constants a script uses, and where: as a call's argument, as a decorator's, as the value
//! assigned to a member, or as the value of a declared constant, local, property or object member; each
//! with its value worked out from the file's own constants where it can be, as a template where it holds
//! parts known only at run time, and as unknown otherwise (yak-graph spec FACT-1, FACT-2, FACT-4, FACT-7).
//!
//! A value is worked out within its file: a name bound once in the file to a value that can be worked
//! out stands for that value, and a parameter or anything else is known only at run time. A name imported
//! from another file, or a member read off one by name, is marked with the read, so that the reader can
//! work it out from the file the import leads to (yak-graph spec FACT-10).
//!
//! A string used where its value is a conditional, written in place or through names bound once to it,
//! is one use for each branch, each worked out as any value is and each value once; a branch that is
//! never a string gives none. A conditional inside a template or a `+` is a part known only at run time
//! (yak-graph spec FACT-12).
//!
//! A string that is an argument of a helper call, a call whose result is another call's argument, also
//! names the call the helper call is passed to; and the helper call's result, a value known only at run
//! time, names the helper call, with the positions of its arguments that may be strings. One level is
//! named: the call a helper call is passed to names none of its own (yak-graph spec FACT-13).

#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::collections::HashMap;

use oxc_ast::AstKind;
use oxc_ast::ast::{
    Argument as Passed, AssignmentExpression, AssignmentOperator, AssignmentTarget, BinaryExpression, BinaryOperator,
    CallExpression, Class, Decorator, Expression, IdentifierReference, MethodDefinition, NewExpression,
    ObjectExpression, ObjectMethodKind, ObjectPropertyKind, Program, PropertyDefinition, PropertyKey,
    StaticMemberExpression, TemplateLiteral, VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_semantic::{AstNode, AstNodes, NodeId, Reference, Semantic, SymbolId};
use oxc_span::{GetSpan, Span};

use crate::facts::{Argument, Given, Helper, Piece, Receiver, Site, Target, Value};
use crate::hand_off::rules::Position;
use crate::imports::{EVERY, Holders, Lines};

/// How many names or calls deep a value or a receiver is followed before it is taken as known only at
/// run time, so that names bound to each other in a circle end.
const DEPTH: usize = 32;

/// The most a value made of parts, as a template or a `+`, may hold, in bytes of text and pieces, before it
/// is taken as known only at run time, so that names repeating each other cannot make a value grow
/// exponentially with the file.
const LARGEST: usize = 65_536;

/// One string a script uses, and where.
#[derive(Debug, PartialEq)]
pub struct Text {
    /// Its value as the file alone works it out, each read of an import known only at run time.
    pub value: Value,
    /// How it is used.
    pub site: Site,
    /// The line it is on, counted from one.
    pub line: usize,
    /// The file's own exports whose declaration holds it, each as the innermost member of an exported
    /// object that holds it where one does; none when it lies outside every one (yak-graph spec FACT-9).
    pub within: Vec<String>,
    /// Where a part of it reads an import, its value with each such part marked with the read (yak-graph
    /// spec FACT-10).
    pub imported: Option<Worked>,
    /// When it is an argument of a helper call, the call the helper call is passed to (yak-graph spec
    /// FACT-13).
    pub passed: Option<Argument>,
    /// When it is a helper call's result, that helper call (yak-graph spec FACT-13).
    pub helper: Option<Helper>,
    /// Whether it is one branch of a conditional a declaration gives a name: kept for a read of the name,
    /// and not a use of its own where it is known only at run time (yak-graph spec FACT-12).
    pub branch: bool,
}

/// A value as its file works it out: as the facts hold one, with each part known only at run time that
/// reads an import marked with the read (yak-graph spec FACT-10).
#[derive(Clone, Debug, PartialEq)]
pub enum Worked {
    /// A constant.
    Constant(String),
    /// Constant text and parts known only at run time.
    Template(Vec<Part>),
    /// A value known only at run time, with the read of an import it is, where it is one.
    Unknown(Option<Imported>),
}

/// A part of a template as its file works it out.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// Constant text.
    Literal(String),
    /// A part known only at run time, with the read of an import it is, where it is one.
    Hole(Option<Imported>),
}

/// A read of an import's binding, and of the members read off it by name (yak-graph spec FACT-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imported {
    /// The import's place in the file's list of imports.
    pub import: usize,
    /// The export read: the binding's, or for a namespace's binding, the first member read off it.
    pub name: String,
    /// The members read off the export by name, one after another.
    pub members: Vec<String>,
}

impl Worked {
    /// Whether a part of it reads an import.
    fn reads(&self) -> bool {
        match self {
            Self::Constant(_) => false,
            Self::Template(parts) => parts.iter().any(|part| matches!(part, Part::Hole(Some(_)))),
            Self::Unknown(read) => read.is_some(),
        }
    }

    /// Its value, each read of an import given the value `known` finds for it, where it finds one, and
    /// known only at run time where it does not.
    pub fn settled(&self, known: &mut impl FnMut(&Imported) -> Option<Value>) -> Value {
        match self {
            Self::Constant(text) => Value::Constant(text.clone()),
            Self::Unknown(read) => read.as_ref().and_then(&mut *known).unwrap_or(Value::Unknown),
            Self::Template(parts) => {
                let mut settled = Vec::new();

                for part in parts {
                    match part {
                        Part::Literal(text) => settled.push(Part::Literal(text.clone())),
                        Part::Hole(None) => settled.push(Part::Hole(None)),
                        Part::Hole(Some(read)) => match known(read) {
                            Some(Value::Constant(text)) => settled.push(Part::Literal(text)),
                            Some(Value::Template(pieces)) => {
                                settled.extend(pieces.into_iter().map(|piece| match piece {
                                    Piece::Literal(text) => Part::Literal(text),
                                    Piece::Hole => Part::Hole(None),
                                }));
                            }
                            Some(Value::Unknown) | None => settled.push(Part::Hole(None)),
                        },
                    }
                }

                match bounded(joined(settled)) {
                    Self::Constant(text) => Value::Constant(text),
                    Self::Template(parts) => Value::Template(
                        parts
                            .into_iter()
                            .map(|part| match part {
                                Part::Literal(text) => Piece::Literal(text),
                                Part::Hole(_) => Piece::Hole,
                            })
                            .collect(),
                    ),
                    Self::Unknown(_) => Value::Unknown,
                }
            }
        }
    }

    /// Its value as the file alone works it out: each read of an import known only at run time.
    fn value(&self) -> Value {
        self.settled(&mut |_| None)
    }

    /// The same value, with each read's import moved down the list by the number given, as a Vue
    /// component's block's imports are counted in the component.
    #[must_use]
    pub fn moved(self, before: usize) -> Self {
        let moved = |read: Option<Imported>| {
            read.map(|read| Imported {
                import: read.import + before,
                ..read
            })
        };

        match self {
            Self::Constant(_) => self,
            Self::Template(parts) => Self::Template(
                parts
                    .into_iter()
                    .map(|part| match part {
                        Part::Hole(read) => Part::Hole(moved(read)),
                        literal @ Part::Literal(_) => literal,
                    })
                    .collect(),
            ),
            Self::Unknown(read) => Self::Unknown(moved(read)),
        }
    }
}

/// The strings a parsed script uses, in the order of the code. `imported` gives the binding each import
/// makes, by its symbol, with the import's place in the list and the name it brings in.
pub fn find<'a>(
    program: &Program<'a>,
    semantic: &Semantic<'a>,
    lines: &Lines<'_>,
    holders: &Holders,
    imported: &HashMap<SymbolId, (usize, String)>,
) -> Vec<Text> {
    let mut finder = Finder {
        semantic,
        lines,
        holders,
        imported,
        declared: Vec::new(),
        found: Vec::new(),
        values: RefCell::default(),
        declaring: Vec::new(),
        passed: HashMap::new(),
    };

    finder.visit_program(program);

    finder.found
}

/// Walks a program and collects its strings.
struct Finder<'s, 'a> {
    semantic: &'s Semantic<'a>,
    lines: &'s Lines<'s>,
    holders: &'s Holders,
    /// The binding each import makes, by its symbol, with the import's place and the name it brings in.
    imported: &'s HashMap<SymbolId, (usize, String)>,
    /// The object literals a declaration's value holds, whose members are declared rather than assigned.
    declared: Vec<Span>,
    found: Vec<Text>,
    /// Each value worked out, by its expression and the depth it was worked out at, so that an expression
    /// a file reaches many times, as a name each of many others uses, is worked out once.
    values: RefCell<HashMap<(NodeId, usize), Option<Worked>>>,
    /// Where each declaration being walked starts, the innermost last: a decorator is on the innermost
    /// (yak-graph spec FACT-11).
    declaring: Vec<u32>,
    /// The call each helper call met so far is passed to, by the helper call's span (yak-graph spec
    /// FACT-13).
    passed: HashMap<(u32, u32), Argument>,
}

impl<'a> Finder<'_, 'a> {
    /// Records a string at the offset given.
    fn found(&mut self, value: Worked, site: Site, offset: u32) {
        self.found.push(Text {
            value: value.value(),
            site,
            line: self.lines.at(offset),
            within: self.holders.of(offset),
            imported: value.reads().then_some(value),
            passed: None,
            helper: None,
            branch: false,
        });
    }

    /// Records each argument of a call that may be a string, up to the first spread, which leaves the
    /// positions after it unknown; each with the call the call given is passed to, where it is a helper
    /// call, and, where the argument is a helper call, with that helper call (yak-graph spec FACT-13).
    fn called(&mut self, callee: &Expression<'a>, arguments: &[Passed<'a>], span: Span) {
        let Some(name) = written(callee) else {
            return;
        };
        let receiver = self.receiver(callee, 0);
        let passed = self.passed.get(&(span.start, span.end)).cloned();

        for (position, argument) in (0..).zip(arguments) {
            let Some(expression) = argument.as_expression() else {
                break;
            };
            let site = Argument {
                call: target(name.clone()),
                position: Position::Index(position),
                receiver: receiver.clone(),
            };
            let helper = self.helper(expression, &site);

            for value in self.branches(expression, 0) {
                self.found(value, Site::Argument(site.clone()), expression.span().start);

                if let Some(text) = self.found.last_mut() {
                    text.passed.clone_from(&passed);
                    text.helper.clone_from(&helper);
                }
            }
        }
    }

    /// The helper call an argument is, when it is a call by a name, with the positions of its arguments
    /// that may be strings; the call it is passed to is kept for the strings it is given (yak-graph spec
    /// FACT-13).
    fn helper(&mut self, expression: &Expression<'a>, passed: &Argument) -> Option<Helper> {
        let Expression::CallExpression(call) = expression.get_inner_expression() else {
            return None;
        };
        let name = written(&call.callee)?;
        let mut strings = Vec::new();

        for (position, argument) in (0..).zip(call.arguments.iter()) {
            let Some(given) = argument.as_expression() else {
                break;
            };

            if !self.branches(given, 0).is_empty() {
                strings.push(Position::Index(position));
            }
        }

        self.passed.insert((call.span.start, call.span.end), passed.clone());

        Some(Helper {
            call: target(name),
            receiver: self.receiver(&call.callee, 0),
            strings,
        })
    }

    /// The call whose result a call is made on, in turn, when its callee is a member of one: directly, or
    /// through a name bound once, in the same function, to its result.
    fn receiver(&self, callee: &Expression<'a>, depth: usize) -> Option<Box<Receiver>> {
        let Expression::StaticMemberExpression(member) = callee.get_inner_expression() else {
            return None;
        };
        let call = self.made_by(&member.object, depth)?;

        Some(Box::new(Receiver {
            call: target(written(&call.callee)?),
            strings: self.given(&call.arguments),
            outer: self.receiver(&call.callee, depth + 1),
            bound: None,
        }))
    }

    /// The call an expression is the result of: the call itself, or the call a name is bound to once, in
    /// the same function as the expression.
    fn made_by(&self, object: &'a Expression<'a>, depth: usize) -> Option<&'a CallExpression<'a>> {
        if depth > DEPTH {
            return None;
        }

        match object.get_inner_expression() {
            Expression::CallExpression(call) => Some(call),
            Expression::Identifier(identifier) => {
                let declarator = self.bound_once(identifier)?;
                let same = self.function_of(identifier.node_id.get()) == self.function_of(declarator.node_id.get());

                match declarator.init.as_ref().map(Expression::get_inner_expression) {
                    Some(Expression::CallExpression(call)) if same => Some(call),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The node of the function or arrow function that holds a node, or none at the top of the script.
    fn function_of(&self, node: NodeId) -> Option<NodeId> {
        self.semantic
            .nodes()
            .ancestors(node)
            .find(|ancestor| {
                matches!(
                    ancestor.kind(),
                    AstKind::Function(_) | AstKind::ArrowFunctionExpression(_)
                )
            })
            .map(AstNode::id)
    }

    /// The arguments of a receiver's call that may be strings, each with its position.
    fn given(&self, arguments: &[Passed<'a>]) -> Vec<Given> {
        let mut given = Vec::new();

        for (position, argument) in (0..).zip(arguments) {
            let Some(expression) = argument.as_expression() else {
                break;
            };

            if let Some(value) = self.value(expression, 0) {
                given.push(Given {
                    position: Position::Index(position),
                    value: value.value(),
                });
            }
        }

        given
    }

    /// The declarator that binds a name, when the name is bound by one, as the whole of its pattern rather
    /// than a part destructured from its value, and never assigned again.
    fn bound_once(&self, identifier: &IdentifierReference<'a>) -> Option<&'a VariableDeclarator<'a>> {
        let scoping = self.semantic.scoping();
        let symbol: SymbolId = scoping.get_reference(identifier.reference_id()).symbol_id()?;

        if scoping.get_resolved_references(symbol).any(Reference::is_write) {
            return None;
        }

        match self.semantic.nodes().kind(scoping.symbol_declaration(symbol)) {
            AstKind::VariableDeclarator(declarator) if declarator.id.get_binding_identifier().is_some() => {
                Some(declarator)
            }
            _ => None,
        }
    }

    /// The value of an expression that may be a string: a constant, a template, or unknown; none for one
    /// that is never a string, as a number, a function or an object.
    fn value(&self, expression: &Expression<'a>, depth: usize) -> Option<Worked> {
        let key = (expression.node_id(), depth);

        if let Some(value) = self.values.borrow().get(&key) {
            return value.clone();
        }

        let value = self.worked_out(expression, depth);

        self.values.borrow_mut().insert(key, value.clone());

        value
    }

    /// The values an expression may be, each once: one for each branch of a conditional, written in place
    /// or reached through names bound once, each worked out as any value is; the expression's own value
    /// otherwise; none for one that is never a string (yak-graph spec FACT-12).
    fn branches(&self, expression: &Expression<'a>, depth: usize) -> Vec<Worked> {
        self.branched(expression, depth).0
    }

    /// The values an expression may be, as [`Self::branches`] gives them, and whether it is a conditional.
    fn branched(&self, expression: &Expression<'a>, depth: usize) -> (Vec<Worked>, bool) {
        let mut values = Vec::new();
        let conditional = self.branch(expression, depth, &mut values);

        (values, conditional)
    }

    /// Adds to the values found those an expression may be, each once; whether it is a conditional.
    fn branch(&self, expression: &Expression<'a>, depth: usize, values: &mut Vec<Worked>) -> bool {
        if depth <= DEPTH {
            match expression.get_inner_expression() {
                Expression::ConditionalExpression(conditional) => {
                    self.branch(&conditional.consequent, depth + 1, values);
                    self.branch(&conditional.alternate, depth + 1, values);

                    return true;
                }
                Expression::Identifier(identifier) => {
                    if let Some(init) = self
                        .bound_once(identifier)
                        .and_then(|declarator| declarator.init.as_ref())
                        && matches!(
                            init.get_inner_expression(),
                            Expression::ConditionalExpression(_) | Expression::Identifier(_)
                        )
                    {
                        return self.branch(init, depth + 1, values);
                    }
                }
                _ => {}
            }
        }

        if let Some(value) = self.value(expression, depth)
            && !values.contains(&value)
        {
            values.push(value);
        }

        false
    }

    /// The value of an expression, worked out afresh.
    fn worked_out(&self, expression: &Expression<'a>, depth: usize) -> Option<Worked> {
        if depth > DEPTH {
            return Some(Worked::Unknown(None));
        }

        match expression.get_inner_expression() {
            Expression::StringLiteral(literal) => Some(Worked::Constant(literal.value.display().to_string())),
            Expression::TemplateLiteral(template) => Some(self.template(template, depth)),
            Expression::BinaryExpression(sum) if sum.operator == BinaryOperator::Addition => self.sum(sum, depth),
            Expression::Identifier(identifier) => self.named(identifier, depth),
            Expression::StaticMemberExpression(member) => Some(
                self.member(member, depth)
                    .unwrap_or_else(|| Worked::Unknown(self.read_of(expression))),
            ),
            Expression::NumericLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::RegExpLiteral(_)
            | Expression::ObjectExpression(_)
            | Expression::ArrayExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::FunctionExpression(_)
            | Expression::ClassExpression(_)
            | Expression::JSXElement(_)
            | Expression::JSXFragment(_) => None,
            _ => Some(Worked::Unknown(None)),
        }
    }

    /// The value of a name: the value it is bound to once, where it is bound to one in the file; none for
    /// `undefined`; unknown otherwise, marked with the read where it is an import's binding.
    fn named(&self, identifier: &IdentifierReference<'a>, depth: usize) -> Option<Worked> {
        let scoping = self.semantic.scoping();

        if scoping.get_reference(identifier.reference_id()).symbol_id().is_none() && identifier.name == "undefined" {
            return None;
        }

        match self
            .bound_once(identifier)
            .and_then(|declarator| declarator.init.as_ref())
        {
            Some(init) => self.value(init, depth + 1),
            None => Some(Worked::Unknown(self.read(identifier, Vec::new()))),
        }
    }

    /// The read of an import an expression is: the import's binding, or members read off it by name one
    /// after another, as `Uri.billing.run`; for a namespace's binding, the first member read off it is the
    /// export (yak-graph spec FACT-10).
    fn read_of(&self, expression: &Expression<'a>) -> Option<Imported> {
        let mut members = Vec::new();
        let mut at = expression.get_inner_expression();

        loop {
            match at {
                Expression::StaticMemberExpression(member) => {
                    members.push(member.property.name.to_string());
                    at = member.object.get_inner_expression();
                }
                Expression::Identifier(identifier) => {
                    members.reverse();

                    return self.read(identifier, members);
                }
                _ => return None,
            }
        }
    }

    /// The read of an import a name and the members read off it are, where the name is an import's
    /// binding.
    fn read(&self, identifier: &IdentifierReference<'a>, mut members: Vec<String>) -> Option<Imported> {
        let symbol = self
            .semantic
            .scoping()
            .get_reference(identifier.reference_id())
            .symbol_id()?;
        let (import, name) = self.imported.get(&symbol)?;
        let name = if name == EVERY {
            if members.is_empty() {
                return None;
            }

            members.remove(0)
        } else {
            name.clone()
        };

        Some(Imported {
            import: *import,
            name,
            members,
        })
    }

    /// The value of a member read by its name off an object literal a name is bound to once.
    fn member(&self, member: &StaticMemberExpression<'a>, depth: usize) -> Option<Worked> {
        let object = self.object_of(&member.object, depth + 1)?;

        self.value(property(object, &member.property.name)?, depth + 1)
    }

    /// The object literal an expression stands for: one a name is bound to once, or a member of one.
    fn object_of(&self, expression: &Expression<'a>, depth: usize) -> Option<&'a ObjectExpression<'a>> {
        if depth > DEPTH {
            return None;
        }

        let value = match expression.get_inner_expression() {
            Expression::Identifier(identifier) => self.bound_once(identifier)?.init.as_ref()?,
            Expression::StaticMemberExpression(member) => {
                property(self.object_of(&member.object, depth + 1)?, &member.property.name)?
            }
            _ => return None,
        };

        match value.get_inner_expression() {
            Expression::ObjectExpression(object) => Some(object),
            _ => None,
        }
    }

    /// A template literal's value: its text, with each part worked out where it can be and a hole where
    /// it cannot.
    fn template(&self, template: &TemplateLiteral<'a>, depth: usize) -> Worked {
        let mut pieces = Vec::new();

        for (index, quasi) in template.quasis.iter().enumerate() {
            let text = quasi
                .value
                .cooked
                .map_or_else(|| quasi.value.raw.to_string(), |cooked| cooked.display().to_string());

            pieces.push(Part::Literal(text));

            if let Some(expression) = template.expressions.get(index) {
                pieces.extend(self.pieces(expression, depth));
            }
        }

        bounded(joined(pieces))
    }

    /// The value of `+` when either side may be a string: its sides joined, each a hole where it is known
    /// only at run time; none when neither side is ever a string.
    fn sum(&self, sum: &BinaryExpression<'a>, depth: usize) -> Option<Worked> {
        let left = self.value(&sum.left, depth + 1);
        let right = self.value(&sum.right, depth + 1);
        let text = |value: &Option<Worked>| matches!(value, Some(Worked::Constant(_) | Worked::Template(_)));

        if !text(&left) && !text(&right) {
            return left.or(right).map(|_| Worked::Unknown(None));
        }

        let mut pieces = parts(left);

        pieces.extend(parts(right));

        Some(bounded(joined(pieces)))
    }

    /// The pieces an expression in a template stands for.
    fn pieces(&self, expression: &Expression<'a>, depth: usize) -> Vec<Part> {
        parts(self.value(expression, depth + 1))
    }

    /// Records the members of an object literal a declaration's value holds, each named by its path from
    /// the object, as `items.byId`; an object it holds is followed in turn.
    fn members(&mut self, object: &ObjectExpression<'a>, path: &str) {
        self.declared.push(object.span);

        for property in &object.properties {
            let ObjectPropertyKind::ObjectProperty(property) = property else {
                continue;
            };
            let Some(key) = property.key.static_name() else {
                continue;
            };
            let named = if path.is_empty() {
                key.display().to_string()
            } else {
                format!("{path}.{}", key.display())
            };

            match property.value.get_inner_expression() {
                Expression::ObjectExpression(inner) => self.members(inner, &named),
                value => self.gives(value, &named, property.value.span().start),
            }
        }
    }

    /// Records the value a declaration gives a name: an object literal's members, or a string.
    fn declares(&mut self, name: &str, value: &Expression<'a>) {
        match value.get_inner_expression() {
            Expression::ObjectExpression(object) => self.members(object, ""),
            inner => self.gives(inner, name, inner.span().start),
        }
    }

    /// Records the strings a declaration gives a name: each constant or template it may be; and where it
    /// is a conditional, each branch, one known only at run time marked as a branch, so that a read of the
    /// name from another file gives it too (yak-graph spec FACT-12).
    fn gives(&mut self, value: &Expression<'a>, name: &str, offset: u32) {
        let (values, conditional) = self.branched(value, 0);

        for each in values {
            if conditional || !matches!(each, Worked::Unknown(_)) {
                self.found(each, Site::Declared(name.to_owned()), offset);

                if let Some(text) = self.found.last_mut() {
                    text.branch = conditional;
                }
            }
        }
    }
}

impl<'a> Visit<'a> for Finder<'_, 'a> {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        self.called(&call.callee, &call.arguments, call.span);

        walk::walk_call_expression(self, call);
    }

    fn visit_new_expression(&mut self, call: &NewExpression<'a>) {
        self.called(&call.callee, &call.arguments, call.span);

        walk::walk_new_expression(self, call);
    }

    fn visit_decorator(&mut self, decorator: &Decorator<'a>) {
        let (callee, arguments) = match decorator.expression.get_inner_expression() {
            Expression::CallExpression(call) => (&call.callee, Some(&call.arguments)),
            callee => (callee, None),
        };
        let Some(name) = written(callee) else {
            walk::walk_decorator(self, decorator);
            return;
        };
        let on = self
            .declaring
            .last()
            .map(|offset| u32::try_from(self.lines.at(*offset)).unwrap_or(u32::MAX));
        let attribute = |position| Site::Attribute {
            name: target(name.clone()),
            position: Position::Index(position),
            on,
        };

        match arguments {
            // A decorator given no argument is a use of the empty string as its first (yak-graph spec
            // FACT-7).
            None => self.found(Worked::Constant(String::new()), attribute(0), decorator.span.start),
            Some(arguments) if arguments.is_empty() => {
                self.found(Worked::Constant(String::new()), attribute(0), decorator.span.start);
            }
            Some(arguments) => {
                for (position, argument) in (0..).zip(arguments.iter()) {
                    let Some(expression) = argument.as_expression() else {
                        break;
                    };

                    for value in self.branches(expression, 0) {
                        self.found(value, attribute(position), expression.span().start);
                    }
                }

                for argument in arguments {
                    self.visit_argument(argument);
                }
            }
        }
    }

    fn visit_variable_declarator(&mut self, declarator: &VariableDeclarator<'a>) {
        if let (Some(identifier), Some(init)) = (declarator.id.get_binding_identifier(), &declarator.init) {
            let once = !self
                .semantic
                .scoping()
                .get_resolved_references(identifier.symbol_id())
                .any(Reference::is_write);

            if once {
                self.declares(&identifier.name, init);
            }
        }

        walk::walk_variable_declarator(self, declarator);
    }

    fn visit_class(&mut self, class: &Class<'a>) {
        // A decorator is on the innermost class, method or property being walked (yak-graph spec FACT-11).
        self.declaring
            .push(class.id.as_ref().map_or(class.span.start, |id| id.span.start));
        walk::walk_class(self, class);
        self.declaring.pop();
    }

    fn visit_method_definition(&mut self, method: &MethodDefinition<'a>) {
        self.declaring.push(method.key.span().start);
        walk::walk_method_definition(self, method);
        self.declaring.pop();
    }

    fn visit_property_definition(&mut self, property: &PropertyDefinition<'a>) {
        if let (Some(name), Some(value)) = (property.key.static_name(), &property.value) {
            self.declares(&name.display().to_string(), value);
        }

        self.declaring.push(property.key.span().start);
        walk::walk_property_definition(self, property);
        self.declaring.pop();
    }

    fn visit_object_expression(&mut self, object: &ObjectExpression<'a>) {
        // The members of an object a declaration holds are declared, and found with it.
        if !self.declared.contains(&object.span) {
            for property in &object.properties {
                if let ObjectPropertyKind::ObjectProperty(property) = property
                    && let Some(key) = property.key.static_name()
                {
                    for value in textual(self.branches(&property.value, 0)) {
                        self.found(
                            value,
                            Site::Assigned(key.display().to_string()),
                            property.value.span().start,
                        );
                    }
                }
            }
        }

        walk::walk_object_expression(self, object);
    }

    fn visit_assignment_expression(&mut self, assignment: &AssignmentExpression<'a>) {
        if assignment.operator == AssignmentOperator::Assign
            && let AssignmentTarget::StaticMemberExpression(member) = &assignment.left
        {
            for value in textual(self.branches(&assignment.right, 0)) {
                self.found(
                    value,
                    Site::Assigned(member.property.name.to_string()),
                    assignment.right.span().start,
                );
            }
        }

        walk::walk_assignment_expression(self, assignment);
    }
}

/// The call a use at the node given is an argument of, named as a string argument's call is, with the
/// argument's position up to the first spread: when the argument is the use itself, a member read off
/// it, or a `new` of it, as `Send(new GetItem(id))`; none otherwise (yak-graph spec FACT-1).
pub fn argument_of(nodes: &AstNodes<'_>, node: NodeId) -> Option<Argument> {
    let mut at = nodes.kind(node).span();

    for ancestor in nodes.ancestors(node) {
        let (callee, arguments) = match ancestor.kind() {
            AstKind::ParenthesizedExpression(_)
            | AstKind::ChainExpression(_)
            | AstKind::TSAsExpression(_)
            | AstKind::TSSatisfiesExpression(_)
            | AstKind::TSTypeAssertion(_)
            | AstKind::TSNonNullExpression(_) => {
                at = ancestor.kind().span();
                continue;
            }
            AstKind::StaticMemberExpression(member) if member.object.span() == at => {
                at = member.span;
                continue;
            }
            AstKind::ComputedMemberExpression(member) if member.object.span() == at => {
                at = member.span;
                continue;
            }
            AstKind::NewExpression(new) if new.callee.span() == at => {
                at = new.span;
                continue;
            }
            AstKind::CallExpression(call) => (&call.callee, &call.arguments),
            AstKind::NewExpression(new) => (&new.callee, &new.arguments),
            _ => return None,
        };

        for (position, argument) in (0..).zip(arguments) {
            let expression = argument.as_expression()?;

            if expression.span() == at {
                return Some(Argument {
                    call: target(written(callee)?),
                    position: Position::Index(position),
                    receiver: None,
                });
            }
        }

        return None;
    }

    None
}

/// The name a callee is written as: a name, or members read by name off one, as `api.items.get`; only
/// the names after anything else, as `get` in `client().get`; none for any other callee.
fn written(callee: &Expression<'_>) -> Option<String> {
    match callee.get_inner_expression() {
        Expression::Identifier(identifier) => Some(identifier.name.to_string()),
        Expression::StaticMemberExpression(member) => Some(match written(&member.object) {
            Some(before) => format!("{before}.{}", member.property.name),
            None => member.property.name.to_string(),
        }),
        _ => None,
    }
}

/// The value an object literal gives the member of the name given: the last it writes, as JavaScript
/// keeps it; none where that is a method.
fn property<'a>(object: &'a ObjectExpression<'a>, name: &str) -> Option<&'a Expression<'a>> {
    let named = |key: &PropertyKey<'_>| key.static_name().is_some_and(|key| key.display().to_string() == name);

    object
        .properties
        .iter()
        .rev()
        .find_map(|property| match property {
            ObjectPropertyKind::ObjectProperty(property) if named(&property.key) => Some(Some(&property.value)),
            ObjectPropertyKind::MethodProperty(method)
                if method.kind == ObjectMethodKind::Method && named(&method.key) =>
            {
                Some(None)
            }
            _ => None,
        })
        .flatten()
}

/// A call's name as the script writes it, which the reader does not resolve.
fn target(name: String) -> Target {
    Target {
        name,
        full: None,
        namespaces: Vec::new(),
        arity: 0,
        package: None,
        subpath: None,
        module: None,
    }
}

/// The values that are a constant or a template, leaving out those known only at run time.
fn textual(values: Vec<Worked>) -> Vec<Worked> {
    values
        .into_iter()
        .filter(|value| !matches!(value, Worked::Unknown(_)))
        .collect()
}

/// The pieces a value stands for in a template: its text, its own pieces, or a hole.
fn parts(value: Option<Worked>) -> Vec<Part> {
    match value {
        Some(Worked::Constant(text)) => vec![Part::Literal(text)],
        Some(Worked::Template(pieces)) => pieces,
        Some(Worked::Unknown(read)) => vec![Part::Hole(read)],
        None => vec![Part::Hole(None)],
    }
}

/// A value made of parts, or unknown when it holds more than [`LARGEST`].
fn bounded(value: Worked) -> Worked {
    let size = match &value {
        Worked::Constant(text) => text.len(),
        Worked::Template(pieces) => pieces
            .iter()
            .map(|piece| match piece {
                Part::Literal(text) => text.len() + 1,
                Part::Hole(_) => 1,
            })
            .sum(),
        Worked::Unknown(_) => 0,
    };

    if size > LARGEST { Worked::Unknown(None) } else { value }
}

/// Pieces joined into a value: their text, when no hole is among them; a template otherwise, with text
/// that is side by side joined and empty text left out.
fn joined(pieces: Vec<Part>) -> Worked {
    let mut joined: Vec<Part> = Vec::new();

    for piece in pieces {
        match (joined.last_mut(), piece) {
            (_, Part::Literal(text)) if text.is_empty() => {}
            (Some(Part::Literal(before)), Part::Literal(text)) => before.push_str(&text),
            (_, piece) => joined.push(piece),
        }
    }

    if joined.iter().any(|piece| matches!(piece, Part::Hole(_))) {
        Worked::Template(joined)
    } else {
        Worked::Constant(
            joined
                .into_iter()
                .map(|piece| match piece {
                    Part::Literal(text) => text,
                    Part::Hole(_) => String::new(),
                })
                .collect(),
        )
    }
}
