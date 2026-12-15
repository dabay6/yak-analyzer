# yak-graph plan 13: how a call's path is read through a choice or a helper: implementation plan

**Goal:** a call whose path is chosen by a conditional, built by a helper a rule names, or made on a
chained call's result links as the code reads (the spec's amendment of 2026-12-05, "How a call's path is
read through a choice or a helper").

**Architecture:** the built-in reader reports one string use for each branch of a conditional, and gives
a conditional constant read through an import each branch's value; it names, on a helper call's
argument, the call the helper call is passed to, and, on the helper call's result, the helper call. The
reader protocol carries both as optional fields. A rule's call name with a namespace also matches a call's
chained name, read from its receiver chain, for every rule kind; and an HTTP call rule may name formats,
whose argument is the path of the call the helper call is passed to. This is plan 13, its own pull request
stacked on plan 12's.

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** FACT-12, FACT-13, RULE-17, RULE-18, RULE-19, TEST-9

## Global constraints

- A rule's data names every helper and every client; the analyzer names none (RULE-1, RULE-17).
- The analyzer's interface version stays 1 (VERS-1): the hand-off schema and the reader protocol only add.
- A reader never runs the project's code, never writes inside a checkout, never uses the network and starts
  no program (READ-5).
- The C# reader is unchanged (FACT-12, FACT-13): it reports no conditional's branches and no helper call.
- The motivating repositories are private: every test uses made-up projects (TEST-7, TEST-9).
- Nothing of this item's stacked branches merges until TEST-5 passes on the motivating repositories.

## The decisions this plan makes

1. **Four tasks, by requirement.** Chained names (task 1, RULE-19); a conditional's branches (task 2,
   FACT-12); the helper call in the facts, the protocol and the built-in reader (task 3, FACT-13); and
   formats in the rule, the schema and the call ends, with TEST-1's made-up projects (task 4, RULE-17,
   RULE-18), whose proof cannot fail before the formats exist.
2. **The call a helper call is passed to is held on the string use, beside its site,** in the analyzer's
   facts (`StringUse::passed`), and written inside the argument site in the protocol, as FACT-13 says.
   An argument site is built in many places that never carry one, references among them; the string use is
   the one place that does.
3. **The protocol's fields:** `passed`, an argument site, inside a string use's `argument`; and `helper`
   on a string use, with the helper's `call`, its `receiver`, and `strings`, the positions of its arguments
   that may be strings, each a whole number from 0 or a name.
4. **A helper's string positions** are those of its arguments, up to the first spread, that give at least
   one value, a conditional's branches counted: the same arguments the reader reports as string uses.
5. **Branches are read at every site a string use has:** a call's argument, a decorator's, a declared
   value, an assigned one. A receiver's given strings are not split (FACT-12): each keeps its one value.
6. **A conditional constant read through an import** gives the values the one file that declares it
   gives, each once; where the read lands in several files, the values they agree on, and none where they
   differ, as before. In a template's part it stays a part known only at run time unless it has one value.
7. **The matching function is `names_call(name, call, receiver)`,** beside `names`, used wherever a rule's
   name meets a call that has a receiver: an HTTP call's, a route call's, a group call's, a dispatch
   rule's sending call, a procedure call's, and a format's. An attribute and a marker keep `names`.
8. **A format's end takes the method of the call the helper call is passed to,** as the rule names that
   call, and the format's argument's value. Formats are read per rule: a rule without them still makes its
   end of no value from the helper call's result.

## Review focus

- **Two packs naming the same call, one with formats:** the rule without formats still makes an end of no
  value from the helper call's result (RULE-17, decision 8). The linking pools the ends of each rule; no
  test writes two rules for one call. Task 4's tests read one rule at a time.
- **`this.client.extend(…).post(…)`:** the reader already writes `this.client` as `client`, so the chained
  name is `client.extend.post`. No test writes `this`; task 1's tests write chained names directly.
- **A client made at a module's top and used in a function** gives no receiver (FACT-1), so its call is
  named `api.post` and matches only that name. The existing receiver tests pin the same-function rule.
- **A conditional nested past the depth** gives one use of no value. No test nests 32 conditionals.

### Task 1: a rule's call name with a namespace matches a call's chained name

**Implements:** RULE-19, TEST-9

**Test:** `cargo test --release --locked --bins -- linking::`

**Files:**
- Modify: `src/linking/names.rs`
- Modify: `src/linking/names/tests.rs`
- Modify: `src/linking/calls.rs`
- Modify: `src/linking/calls/tests.rs`
- Modify: `src/linking/dispatch.rs`
- Modify: `src/linking/procedures.rs`
- Modify: `src/linking/routes.rs`
- Modify: `src/linking/routes/tests.rs`

**Interfaces:**
- Consumes: `facts::Receiver`, `facts::Target`, `rules::Name`.
- Produces: `linking::names::names_call(name: &Name, call: &Target, receiver: Option<&Receiver>) -> bool`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=src/linking/names/tests.rs
<<<<<<< find
use super::{declares, names};
use crate::facts::SymbolKind;
=======
use super::{declares, names, names_call};
use crate::facts::{Receiver, SymbolKind, Target};
>>>>>>> replace
<<<<<<< find
    assert!(!names(&name("MapPost"), &mapped));
}
=======
    assert!(!names(&name("MapPost"), &mapped));
}

#[test]
fn a_name_with_a_namespace_matches_a_calls_chained_name_compared_whole() {
    let on = |call: Target, outer: Option<Box<Receiver>>| Receiver {
        call,
        strings: Vec::new(),
        outer,
    };
    let extend = on(unresolved("client.extend", &[]), None);
    let post = unresolved("post", &[]);

    // `client.extend({ … }).post(…)`, and the same call written whole.
    assert!(names_call(&name("client.extend.post"), &post, Some(&extend)));
    assert!(names_call(&name("post"), &post, Some(&extend)));
    assert!(names_call(
        &name("client.extend.post"),
        &unresolved("client.extend.post", &[]),
        None
    ));
    assert!(!names_call(&name("extend.post"), &post, Some(&extend)));
    assert!(!names_call(&name("client.extend.post"), &post, None));
    assert!(!names_call(
        &name("client.extend.post"),
        &unresolved("http.post", &[]),
        None
    ));

    // Each call after the first by the last part of its name: `api.extend(…).items(…).post(…)`.
    let items = on(
        unresolved("items", &[]),
        Some(Box::new(on(unresolved("api.extend", &[]), None))),
    );

    assert!(names_call(&name("api.extend.items.post"), &post, Some(&items)));

    // The C# reader writes a member call by its member name alone: `client.Extend(…).Post(…)`. A file's
    // namespaces are not put before a chained name.
    let csharp = on(unresolved("Extend", &["Acme.Http"]), None);
    let csharp_post = unresolved("Post", &["Acme.Http"]);

    assert!(names_call(&name("Extend.Post"), &csharp_post, Some(&csharp)));
    assert!(!names_call(&name("Acme.Http.Extend.Post"), &csharp_post, Some(&csharp)));
}
>>>>>>> replace
```

```rust edit path=src/linking/calls/tests.rs
<<<<<<< find
use crate::facts::{Facts, File, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{Kind, Method};
=======
use crate::facts::{Argument, Facts, File, Receiver, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{Kind, Method, Position};
>>>>>>> replace
<<<<<<< find
            call("src/api/uri.ts", "Uri", 3, Method::Any, Some("/count")),
        ]
    );
}
=======
            call("src/api/uri.ts", "Uri", 3, Method::Any, Some("/count")),
        ]
    );
}

#[test]
fn a_call_named_with_a_namespace_matches_a_chained_call_and_a_bare_name_any_call_of_it() {
    let post = |name: &str, receiver: Option<Box<Receiver>>| {
        Site::Argument(Argument {
            call: unresolved(name, &[]),
            position: Position::Index(0),
            receiver,
        })
    };
    let extend = Some(Box::new(Receiver {
        call: unresolved("client.extend", &[]),
        strings: Vec::new(),
        outer: None,
    }));
    let facts = Facts {
        files: vec![File {
            strings: vec![
                string("upload", constant("/files"), post("post", extend), 2),
                string("mock", constant("/files"), post("http.post", None), 3),
            ],
            ..file("src/files.ts")
        }],
        ..Facts::default()
    };
    let posted = || Method::Named("POST".to_owned());

    assert_eq!(
        read(
            &facts,
            &json!({ "kind": "httpCall", "calls": [{ "name": "client.extend.post", "method": "POST", "argument": 0 }] })
        ),
        vec![call("src/files.ts", "upload", 2, posted(), Some("files"))]
    );
    assert_eq!(
        read(
            &facts,
            &json!({ "kind": "httpCall", "calls": [{ "name": "post", "method": "POST", "argument": 0 }] })
        ),
        vec![
            call("src/files.ts", "upload", 2, posted(), Some("files")),
            call("src/files.ts", "mock", 3, posted(), Some("files")),
        ]
    );
}
>>>>>>> replace
```

```rust edit path=src/linking/routes/tests.rs
<<<<<<< find
            route("Routes.cs", "Acme.Api.Routes.Map", 7, get(), None),
        ]
    );
}
=======
            route("Routes.cs", "Acme.Api.Routes.Map", 7, get(), None),
        ]
    );
}

#[test]
fn a_group_call_named_with_a_namespace_matches_by_its_chained_name() {
    let facts = Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Api", "Routes", 2),
                declared(SymbolKind::Member, "Acme.Api.Routes", "Map", 4),
            ],
            strings: vec![string(
                "Acme.Api.Routes.Map",
                constant("/{id}"),
                Site::Argument(Argument {
                    call: unresolved("MapGet", &[]),
                    position: Position::Index(0),
                    receiver: Some(on(
                        "MapGroup",
                        vec![given(0, constant("/items"))],
                        Some(on(
                            "WithOpenApi",
                            Vec::new(),
                            Some(on("MapGroup", vec![given(0, constant("/v1"))], None)),
                        )),
                    )),
                }),
                6,
            )],
            ..file("Routes.cs")
        }],
        ..Facts::default()
    };

    // Only the group call made on `WithOpenApi`'s result has the chained name the rule gives.
    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpRoute",
                "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }],
                "groupCalls": [{ "name": "MapGroup.WithOpenApi.MapGroup", "argument": 0 }]
            })
        ),
        vec![route("Routes.cs", "Acme.Api.Routes.Map", 6, get(), Some("items/{id}"))]
    );
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --release --locked --bins -- linking::`
Expected: the build fails: `names_call` is not found in `super`.

- [ ] **Step 3: Write the code**

```rust edit path=src/linking/names.rs
<<<<<<< find
//! name once one of the namespaces its file brings in is put before it (yak-graph spec CS-3).
=======
//! name once one of the namespaces its file brings in is put before it (yak-graph spec CS-3).
//!
//! A call made on another call's result also has a chained name: the names of its receiver chain's calls,
//! from the one the chain starts with, then its own, the first whole and each after it by the last part of
//! its name. A rule's name with a namespace matches a call whose chained name it is, compared whole, so
//! `client.extend.post` matches `client.extend({ … }).post(…)` (yak-graph spec RULE-19).
>>>>>>> replace
<<<<<<< find
use crate::facts::{Declaration, Target};
=======
use crate::facts::{Declaration, Receiver, Target};
>>>>>>> replace
<<<<<<< find
/// Whether a full name is the name wanted, or ends with a dot and the name wanted.
=======
/// Whether the rule's name names a call: as it names the symbol the call names, or, for a name with a
/// namespace, as the call's chained name, compared whole (yak-graph spec RULE-19).
pub fn names_call(name: &Name, call: &Target, receiver: Option<&Receiver>) -> bool {
    names(name, call)
        || (name.qualifier.is_some()
            && arity_fits(name, call.arity)
            && receiver.is_some_and(|receiver| chained(call, receiver) == written(name)))
}

/// A call's chained name: the names of the calls of its receiver chain, from the one the chain starts
/// with, then its own, joined by dots, the first whole and each after it by the last part of its name.
fn chained(call: &Target, receiver: &Receiver) -> String {
    let mut calls = vec![call];
    let mut step = Some(receiver);

    while let Some(receiver) = step {
        calls.push(&receiver.call);
        step = receiver.outer.as_deref();
    }

    calls
        .iter()
        .rev()
        .enumerate()
        .map(|(at, call)| {
            if at == 0 {
                call.name.as_str()
            } else {
                last_part(&call.name)
            }
        })
        .collect::<Vec<_>>()
        .join(".")
}

/// Whether a full name is the name wanted, or ends with a dot and the name wanted.
>>>>>>> replace
```

```rust edit path=src/linking/calls.rs
<<<<<<< find
use super::names::{declares, names};
=======
use super::names::{declares, names_call};
>>>>>>> replace
<<<<<<< find
                    .find(|mapped| names(&mapped.name, &argument.call) && mapped.argument == argument.position)
=======
                    .find(|mapped| {
                        names_call(&mapped.name, &argument.call, argument.receiver.as_deref())
                            && mapped.argument == argument.position
                    })
>>>>>>> replace
```

```rust edit path=src/linking/dispatch.rs
<<<<<<< find
use super::names::names;
=======
use super::names::{names, names_call};
>>>>>>> replace
<<<<<<< find
                    || reference
                        .call
                        .as_ref()
                        .is_some_and(|argument| rule.sends.iter().any(|send| names(send, &argument.call)));
=======
                    || reference.call.as_ref().is_some_and(|argument| {
                        rule.sends
                            .iter()
                            .any(|send| names_call(send, &argument.call, argument.receiver.as_deref()))
                    });
>>>>>>> replace
```

```rust edit path=src/linking/procedures.rs
<<<<<<< find
use super::names::names;
=======
use super::names::{names, names_call};
>>>>>>> replace
<<<<<<< find
            let called = matches!(&string.site, Site::Argument(argument) if rule
                .calls
                .iter()
                .any(|call| names(&call.name, &argument.call) && call.argument == argument.position));
=======
            let called = match &string.site {
                Site::Argument(argument) => rule.calls.iter().any(|call| {
                    names_call(&call.name, &argument.call, argument.receiver.as_deref())
                        && call.argument == argument.position
                }),
                _ => false,
            };
>>>>>>> replace
```

```rust edit path=src/linking/routes.rs
<<<<<<< find
use super::names::names;
=======
use super::names::{names, names_call};
>>>>>>> replace
<<<<<<< find
            rule.calls
                .iter()
                .find(|mapped| names(&mapped.name, &argument.call) && mapped.argument == argument.position)
=======
            rule.calls.iter().find(|mapped| {
                names_call(&mapped.name, &argument.call, argument.receiver.as_deref())
                    && mapped.argument == argument.position
            })
>>>>>>> replace
<<<<<<< find
            .filter(|group_call| names(&group_call.name, &receiver.call))
=======
            .filter(|group_call| names_call(&group_call.name, &receiver.call, receiver.outer.as_deref()))
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --release --locked --bins -- linking::`
Expected: every test passes, `a_name_with_a_namespace_matches_a_calls_chained_name_compared_whole`,
`a_call_named_with_a_namespace_matches_a_chained_call_and_a_bare_name_any_call_of_it` and
`a_group_call_named_with_a_namespace_matches_by_its_chained_name` among them.

- [ ] **Step 5: Commit**

```bash
git add src/linking
git commit -m "feat(graph): match a rule's call name with a namespace by a call's chained name"
```
Expected: one commit, the hooks passing.

### Task 2: one string use for each branch of a conditional

**Implements:** FACT-12, TEST-9

**Test:** `cargo test --release --locked --bins -- strings:: readers::built_in`

**Files:**
- Modify: `src/strings.rs`
- Modify: `src/strings/tests.rs`
- Modify: `src/readers/built_in.rs`
- Modify: `src/readers/built_in/tests.rs`

**Interfaces:**
- Consumes: nothing new.
- Produces: the built-in reader's string uses, one for each branch of a conditional at every site; a read
  of an import of a conditional constant, one use for each of its values. `Finder::branches`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=src/strings/tests.rs
<<<<<<< find
    assert_eq!(
        Worked::Unknown(Some(read(0, "Uri", &[]))).moved(2),
        Worked::Unknown(Some(read(2, "Uri", &[])))
    );
}
=======
    assert_eq!(
        Worked::Unknown(Some(read(0, "Uri", &[]))).moved(2),
        Worked::Unknown(Some(read(2, "Uri", &[])))
    );
}

#[test]
fn reports_a_use_for_each_branch_of_a_conditional_written_in_place_or_bound_once_to_a_name() {
    let script = "\
export function load(flag: boolean) {
  get(flag ? '/a' : '/b');
  get(flag ? '/a' : flag ? '/b' : '/c');
  const chosen = flag ? '/a' : '/a';
  get(chosen);
  get(flag ? '/a' : undefined);
  get(`x/${flag ? 'a' : 'b'}`);
  get(flag ? 3 : 4);
  get(flag || '/a');
}
";
    let found: Vec<Text> = strings("src/load.ts", script)
        .into_iter()
        .filter(|found| matches!(&found.site, Site::Argument(_)))
        .collect();
    let used = |value: Value, line: usize| text(value, argument("get", 0), line, &["load"]);

    assert_eq!(
        found,
        vec![
            used(constant("/a"), 2),
            used(constant("/b"), 2),
            // A branch that is a conditional gives its own branches.
            used(constant("/a"), 3),
            used(constant("/b"), 3),
            used(constant("/c"), 3),
            // Two branches of the same value give one use.
            used(constant("/a"), 5),
            // A branch that is never a string gives none.
            used(constant("/a"), 6),
            // A conditional inside a template is a part known only at run time.
            used(template(&[Some("x/"), None]), 7),
            // `||` is not a conditional.
            used(Value::Unknown, 9),
        ]
    );
}
>>>>>>> replace
```

```rust edit path=src/readers/built_in/tests.rs
<<<<<<< find
            &Value::Template(vec![Piece::Hole, Piece::Literal("/x".to_owned())]),
        ]
    );
}
=======
            &Value::Template(vec![Piece::Hole, Piece::Literal("/x".to_owned())]),
        ]
    );
}

#[test]
fn gives_a_read_of_a_conditional_constant_each_of_its_branches_values() {
    let outcome = read(
        "built-in-branches",
        &[
            (
                "src/paths.ts",
                Kind::Script,
                "export const Chosen = Math.random() > 0.5 ? '/api/a' : '/api/b';\n",
            ),
            (
                "src/pay.ts",
                Kind::Script,
                "import { Chosen } from './paths';\nexport const pay = () => [post(Chosen), post(`${Chosen}/x`)];\n",
            ),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };
    let pay = facts
        .files
        .iter()
        .find(|file| file.path == "src/pay.ts")
        .expect("the file was read");

    // In a template's part, a value of two branches is known only at run time (yak-graph spec FACT-12).
    assert_eq!(
        pay.strings.iter().map(|used| &used.value).collect::<Vec<_>>(),
        [
            &Value::Constant("/api/a".to_owned()),
            &Value::Constant("/api/b".to_owned()),
            &Value::Template(vec![Piece::Hole, Piece::Literal("/x".to_owned())]),
        ]
    );
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --release --locked --bins -- strings:: readers::built_in`
Expected: `reports_a_use_for_each_branch_of_a_conditional_written_in_place_or_bound_once_to_a_name` and
`gives_a_read_of_a_conditional_constant_each_of_its_branches_values` fail: each conditional is one use of
no value.

- [ ] **Step 3: Write the code**

```rust edit path=src/strings.rs
<<<<<<< find
//! work it out from the file the import leads to (yak-graph spec FACT-10).
=======
//! work it out from the file the import leads to (yak-graph spec FACT-10).
//!
//! A string used where its value is a conditional, written in place or through names bound once to it,
//! is one use for each branch, each worked out as any value is and each value once; a branch that is
//! never a string gives none. A conditional inside a template or a `+` is a part known only at run time
//! (yak-graph spec FACT-12).
>>>>>>> replace
<<<<<<< find
            if let Some(value) = self.value(expression, 0) {
                let site = Site::Argument(Argument {
=======
            for value in self.branches(expression, 0) {
                let site = Site::Argument(Argument {
>>>>>>> replace
<<<<<<< find
    /// The value of an expression, worked out afresh.
=======
    /// The values an expression may be, each once: one for each branch of a conditional, written in place
    /// or reached through names bound once, each worked out as any value is; the expression's own value
    /// otherwise; none for one that is never a string (yak-graph spec FACT-12).
    fn branches(&self, expression: &Expression<'a>, depth: usize) -> Vec<Worked> {
        let mut values = Vec::new();

        self.branch(expression, depth, &mut values);

        values
    }

    /// Adds to the values found those an expression may be, each once.
    fn branch(&self, expression: &Expression<'a>, depth: usize, values: &mut Vec<Worked>) {
        if depth <= DEPTH {
            match expression.get_inner_expression() {
                Expression::ConditionalExpression(conditional) => {
                    self.branch(&conditional.consequent, depth + 1, values);
                    self.branch(&conditional.alternate, depth + 1, values);

                    return;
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
                        self.branch(init, depth + 1, values);

                        return;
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
    }

    /// The value of an expression, worked out afresh.
>>>>>>> replace
<<<<<<< find
                value => {
                    if let Some(value) = textual(self.value(value, 0)) {
                        self.found(value, Site::Declared(named), property.value.span().start);
                    }
                }
=======
                value => {
                    for each in textual(self.branches(value, 0)) {
                        self.found(each, Site::Declared(named.clone()), property.value.span().start);
                    }
                }
>>>>>>> replace
<<<<<<< find
    fn declares(&mut self, name: String, value: &Expression<'a>) {
        match value.get_inner_expression() {
            Expression::ObjectExpression(object) => self.members(object, ""),
            inner => {
                if let Some(value) = textual(self.value(inner, 0)) {
                    self.found(value, Site::Declared(name), inner.span().start);
                }
            }
=======
    fn declares(&mut self, name: &str, value: &Expression<'a>) {
        match value.get_inner_expression() {
            Expression::ObjectExpression(object) => self.members(object, ""),
            inner => {
                for each in textual(self.branches(inner, 0)) {
                    self.found(each, Site::Declared(name.to_owned()), inner.span().start);
                }
            }
>>>>>>> replace
<<<<<<< find
                self.declares(identifier.name.to_string(), init);
=======
                self.declares(&identifier.name, init);
>>>>>>> replace
<<<<<<< find
            self.declares(name.display().to_string(), value);
=======
            self.declares(&name.display().to_string(), value);
>>>>>>> replace
<<<<<<< find
                    if let Some(value) = self.value(expression, 0) {
                        self.found(value, attribute(position), expression.span().start);
                    }
=======
                    for value in self.branches(expression, 0) {
                        self.found(value, attribute(position), expression.span().start);
                    }
>>>>>>> replace
<<<<<<< find
                if let ObjectPropertyKind::ObjectProperty(property) = property
                    && property.kind == PropertyKind::Init
                    && let Some(key) = property.key.static_name()
                    && let Some(value) = textual(self.value(&property.value, 0))
                {
                    self.found(
                        value,
                        Site::Assigned(key.display().to_string()),
                        property.value.span().start,
                    );
                }
=======
                if let ObjectPropertyKind::ObjectProperty(property) = property
                    && property.kind == PropertyKind::Init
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
>>>>>>> replace
<<<<<<< find
        if assignment.operator == AssignmentOperator::Assign
            && let AssignmentTarget::StaticMemberExpression(member) = &assignment.left
            && let Some(value) = textual(self.value(&assignment.right, 0))
        {
            self.found(
                value,
                Site::Assigned(member.property.name.to_string()),
                assignment.right.span().start,
            );
        }
=======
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
>>>>>>> replace
<<<<<<< find
/// A value that is a constant or a template; none for one known only at run time, or never a string.
fn textual(value: Option<Worked>) -> Option<Worked> {
    value.filter(|value| !matches!(value, Worked::Unknown(_)))
}
=======
/// The values that are a constant or a template, leaving out those known only at run time.
fn textual(values: Vec<Worked>) -> Vec<Worked> {
    values
        .into_iter()
        .filter(|value| !matches!(value, Worked::Unknown(_)))
        .collect()
}
>>>>>>> replace
```

```rust edit path=src/readers/built_in.rs
<<<<<<< find
//! file the import leads to, where that file's own code gives it a value (yak-graph spec FACT-10).
=======
//! file the import leads to, where that file's own code gives it a value (yak-graph spec FACT-10); a read
//! that is the whole string takes each value a conditional there gives it, one use for each (yak-graph
//! spec FACT-12).
>>>>>>> replace
<<<<<<< find
use crate::strings::{Imported, Text};
=======
use crate::strings::{Imported, Text, Worked};
>>>>>>> replace
<<<<<<< find
/// FACT-10).
type Constants<'s> = BTreeMap<(&'s str, &'s str), &'s Text>;
=======
/// FACT-10). A conditional gives a symbol one string for each branch (yak-graph spec FACT-12).
type Constants<'s> = BTreeMap<(&'s str, &'s str), Vec<&'s Text>>;
>>>>>>> replace
<<<<<<< find
        .flat_map(|text| {
            let value = valued(reading, landing, constants, path, read, text, 0);

            holders(path, read, &text.within)
                .into_iter()
                .map(move |within| StringUse {
                    within: Some(within),
                    value: value.clone(),
                    site: text.site.clone(),
                    line: line(text.line),
                })
        })
=======
        .flat_map(|text| {
            let values = valued(reading, landing, constants, path, read, text, 0);

            holders(path, read, &text.within).into_iter().flat_map(move |within| {
                values.clone().into_iter().map(move |value| StringUse {
                    within: Some(within.clone()),
                    value,
                    site: text.site.clone(),
                    line: line(text.line),
                })
            })
        })
>>>>>>> replace
<<<<<<< find
            if gives {
                constants.entry((path.as_str(), holder.as_str())).or_insert(text);
            }
=======
            if gives {
                constants
                    .entry((path.as_str(), holder.as_str()))
                    .or_insert_with(Vec::new)
                    .push(text);
            }
>>>>>>> replace
<<<<<<< find
/// A string's value: as its file works it out, with each read of an import given the value the file the
/// import leads to gives it, followed no more than [`DEPTH`] imports deep (yak-graph spec FACT-10).
fn valued<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    constants: &Constants<'s>,
    path: &'s str,
    read: &'s Read,
    text: &'s Text,
    depth: usize,
) -> Value {
    match &text.imported {
        Some(worked) if depth < DEPTH => {
            worked.settled(&mut |imported| known(reading, landing, constants, path, read, imported, depth))
        }
        Some(worked) => worked.settled(&mut |_| None),
        None => text.value.clone(),
    }
}

/// The value a read of an import stands for: the one value the symbol it lands on is given in each file
/// that declares it, where that value is a constant or a template; nothing otherwise, as where a file
/// that declares it gives it none.
fn known<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    constants: &Constants<'s>,
    path: &'s str,
    read: &'s Read,
    imported: &'s Imported,
    depth: usize,
) -> Option<Value> {
    let mut values: Vec<Value> = Vec::new();

    for (_, reached) in landing.of(
        path,
        imported.import,
        read.imports.get(imported.import)?,
        Some(&imported.name),
    ) {
        for (file, export) in reached {
            let export = export?;
            // A file that only passes the name on gives it no value of its own.
            let Some((file, target)) = reading
                .scripts
                .read
                .get_key_value(&file)
                .filter(|(_, target)| target.exports.iter().any(|each| each.name == export))
            else {
                continue;
            };
            let symbol = std::iter::once(export)
                .chain(imported.members.iter().cloned())
                .collect::<Vec<_>>()
                .join(".");
            let text = constants.get(&(file.as_str(), symbol.as_str()))?;
            let value = valued(reading, landing, constants, file, target, text, depth + 1);

            if !values.contains(&value) {
                values.push(value);
            }
        }
    }

    match values.as_slice() {
        [value @ (Value::Constant(_) | Value::Template(_))] => Some(value.clone()),
        _ => None,
    }
}
=======
/// A string's values: as its file works it out, with each read of an import given the value the file the
/// import leads to gives it, followed no more than [`DEPTH`] imports deep (yak-graph spec FACT-10); a read
/// that is the whole string gives each of the values that file gives it, one for each branch of a
/// conditional (yak-graph spec FACT-12).
fn valued<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    constants: &Constants<'s>,
    path: &'s str,
    read: &'s Read,
    text: &'s Text,
    depth: usize,
) -> Vec<Value> {
    match &text.imported {
        Some(Worked::Unknown(Some(imported))) if depth < DEPTH => {
            let values = values_of(reading, landing, constants, path, read, imported, depth);

            if values.is_empty() {
                vec![Value::Unknown]
            } else {
                values
            }
        }
        Some(worked) if depth < DEPTH => {
            vec![worked.settled(&mut |imported| known(reading, landing, constants, path, read, imported, depth))]
        }
        Some(worked) => vec![worked.settled(&mut |_| None)],
        None => vec![text.value.clone()],
    }
}

/// The value a read of an import stands for in a part of a template: the one value the symbol it lands on
/// is given, where that value is a constant or a template; nothing otherwise, as where the file that
/// declares it gives it none, or gives it one for each branch of a conditional (yak-graph spec FACT-12).
fn known<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    constants: &Constants<'s>,
    path: &'s str,
    read: &'s Read,
    imported: &'s Imported,
    depth: usize,
) -> Option<Value> {
    match values_of(reading, landing, constants, path, read, imported, depth).as_slice() {
        [value @ (Value::Constant(_) | Value::Template(_))] => Some(value.clone()),
        _ => None,
    }
}

/// The values a read of an import stands for: those the symbol it lands on is given in the file that
/// declares it, each once; where it lands in several files, the values they agree on, and none where they
/// differ; none where a file that declares it gives it none.
fn values_of<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    constants: &Constants<'s>,
    path: &'s str,
    read: &'s Read,
    imported: &'s Imported,
    depth: usize,
) -> Vec<Value> {
    let Some(import) = read.imports.get(imported.import) else {
        return Vec::new();
    };
    let mut given: Vec<Vec<Value>> = Vec::new();

    for (_, reached) in landing.of(path, imported.import, import, Some(&imported.name)) {
        for (file, export) in reached {
            let Some(export) = export else {
                return Vec::new();
            };
            // A file that only passes the name on gives it no value of its own.
            let Some((file, target)) = reading
                .scripts
                .read
                .get_key_value(&file)
                .filter(|(_, target)| target.exports.iter().any(|each| each.name == export))
            else {
                continue;
            };
            let symbol = std::iter::once(export)
                .chain(imported.members.iter().cloned())
                .collect::<Vec<_>>()
                .join(".");
            let Some(texts) = constants.get(&(file.as_str(), symbol.as_str())) else {
                return Vec::new();
            };
            let mut values = Vec::new();

            for text in texts {
                for value in valued(reading, landing, constants, file, target, text, depth + 1) {
                    if !values.contains(&value) {
                        values.push(value);
                    }
                }
            }

            if !given.contains(&values) {
                given.push(values);
            }
        }
    }

    match given.as_slice() {
        [values] => values.clone(),
        _ => Vec::new(),
    }
}
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --release --locked --bins -- strings:: readers::built_in`
Expected: every test passes, the two new ones among them.

- [ ] **Step 5: Commit**

```bash
git add src/strings.rs src/strings src/readers/built_in.rs src/readers/built_in
git commit -m "feat(graph): report a string use for each branch of a conditional"
```
Expected: one commit, the hooks passing.

### Task 3: the call a helper call is passed to, and the helper call on its result

**Implements:** FACT-13, RULE-18, TEST-9

**Test:** `cargo test --release --locked --bins -- strings:: readers::`

**Files:**
- Modify: `src/facts.rs`
- Modify: `src/strings.rs`
- Modify: `src/strings/tests.rs`
- Modify: `src/readers/built_in.rs`
- Modify: `src/readers/built_in/tests.rs`
- Modify: `src/readers/protocol.rs`
- Modify: `src/readers/protocol/tests.rs`
- Modify: `src/linking/sample.rs`
- Modify: `tests/reader/protocol.schema.json`

**Interfaces:**
- Consumes: task 2's `Finder::branches`.
- Produces: `facts::StringUse` gains `passed: Option<Argument>` and `helper: Option<Helper>`;
  `facts::Helper { call: Target, receiver: Option<Box<Receiver>>, strings: Vec<Position> }`;
  `strings::Text` gains the same two fields. The protocol's argument site gains `passed`, and its string
  use `helper`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=src/strings/tests.rs
<<<<<<< find
use crate::facts::{Argument, Given, Piece, Receiver, Site, Target, Value};
=======
use crate::facts::{Argument, Given, Helper, Piece, Receiver, Site, Target, Value};
>>>>>>> replace
<<<<<<< find
        within: within.iter().map(|name| (*name).to_owned()).collect(),
        imported: None,
    }
}
=======
        within: within.iter().map(|name| (*name).to_owned()).collect(),
        imported: None,
        passed: None,
        helper: None,
    }
}
>>>>>>> replace
<<<<<<< find
    assert_eq!(
        Worked::Unknown(Some(read(0, "Uri", &[]))).moved(2),
        Worked::Unknown(Some(read(2, "Uri", &[])))
    );
}
=======
    assert_eq!(
        Worked::Unknown(Some(read(0, "Uri", &[]))).moved(2),
        Worked::Unknown(Some(read(2, "Uri", &[])))
    );
}

#[test]
fn names_the_call_a_helper_call_is_passed_to_and_the_helper_call_on_its_result() {
    let script = "\
export function load(id: string) {
  client.get(formatPath('items/{0}', id), 2);
  client.get(
    formatPath('items/{0}', id),
  );
  client.get(outer(inner('x')));
  client.get(id ? formatPath('a', id) : 'b');
}
";
    let site = |call: &str, position: u32| Argument {
        call: named(call),
        position: Position::Index(position),
        receiver: None,
    };
    let used = |value: Value, call: &str, position: u32, line: usize| {
        text(value, Site::Argument(site(call, position)), line, &["load"])
    };
    let helper = |call: &str, strings: &[u32]| {
        Some(Helper {
            call: named(call),
            receiver: None,
            strings: strings.iter().map(|at| Position::Index(*at)).collect(),
        })
    };
    let result = |call: &str, line: usize, made_by: Option<Helper>| Text {
        helper: made_by,
        ..used(Value::Unknown, call, 0, line)
    };
    let given = |value: Value, call: &str, position: u32, line: usize, to: Argument| Text {
        passed: Some(to),
        ..used(value, call, position, line)
    };
    let found: Vec<Text> = strings("src/load.ts", script)
        .into_iter()
        .filter(|found| matches!(&found.site, Site::Argument(_)))
        .collect();

    assert_eq!(
        found,
        vec![
            result("client.get", 2, helper("formatPath", &[0, 1])),
            given(constant("items/{0}"), "formatPath", 0, 2, site("client.get", 0)),
            given(Value::Unknown, "formatPath", 1, 2, site("client.get", 0)),
            // A call written over several lines: each use is on the line its argument starts on.
            result("client.get", 4, helper("formatPath", &[0, 1])),
            given(constant("items/{0}"), "formatPath", 0, 4, site("client.get", 0)),
            given(Value::Unknown, "formatPath", 1, 4, site("client.get", 0)),
            // A helper of a helper: each names the call it is passed to, and only that one.
            result("client.get", 6, helper("outer", &[0])),
            Text {
                passed: Some(site("client.get", 0)),
                ..result("outer", 6, helper("inner", &[0]))
            },
            given(constant("x"), "inner", 0, 6, site("outer", 0)),
            // A branch that is a helper call is not passed to the call itself.
            used(Value::Unknown, "client.get", 0, 7),
            used(constant("b"), "client.get", 0, 7),
            used(constant("a"), "formatPath", 0, 7),
            used(Value::Unknown, "formatPath", 1, 7),
        ]
    );
}
>>>>>>> replace
```

```rust edit path=src/readers/built_in/tests.rs
<<<<<<< find
    let used = |within: &str, value: Value, site: Site, line: u32| StringUse {
        within: Some(within.to_owned()),
        value,
        site,
        line,
    };
=======
    let used = |within: &str, value: Value, site: Site, line: u32| StringUse {
        within: Some(within.to_owned()),
        value,
        site,
        line,
        passed: None,
        helper: None,
    };
>>>>>>> replace
```

```rust edit path=src/readers/protocol/tests.rs
<<<<<<< find
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, File, Given, Note, Piece, Published, Receiver, Reference, Relation,
    Site, StringUse, SymbolKind, Target, Unparsed, Value,
};
=======
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, File, Given, Helper, Note, Piece, Published, Receiver, Reference,
    Relation, Site, StringUse, SymbolKind, Target, Unparsed, Value,
};
>>>>>>> replace
<<<<<<< find
                    outer: None,
                })),
            }),
            line: 4,
        },
=======
                    outer: None,
                })),
            }),
            line: 4,
            passed: None,
            helper: None,
        },
>>>>>>> replace
<<<<<<< find
                on: Some(3),
            },
            line: 2,
        },
=======
                on: Some(3),
            },
            line: 2,
            passed: None,
            helper: None,
        },
>>>>>>> replace
<<<<<<< find
            site: Site::Assigned("CommandText".to_owned()),
            line: 7,
        },
=======
            site: Site::Assigned("CommandText".to_owned()),
            line: 7,
            passed: None,
            helper: None,
        },
>>>>>>> replace
<<<<<<< find
            site: Site::Declared("Name".to_owned()),
            line: 8,
        },
=======
            site: Site::Declared("Name".to_owned()),
            line: 8,
            passed: None,
            helper: None,
        },
>>>>>>> replace
<<<<<<< find
            Err("in a `dependency` message, `line` must be a whole number from 1".to_owned()),
        ]
    );
}
=======
            Err("in a `dependency` message, `line` must be a whole number from 1".to_owned()),
        ]
    );
}

#[test]
fn reads_the_call_a_helper_call_is_passed_to_and_the_helper_call_on_its_result() {
    let line = concat!(
        r#"{"type":"file","path":"src/items.ts","declarations":[],"references":[],"#,
        r#""strings":[{"within":"load","value":"items/{0}","#,
        r#""site":{"argument":{"call":{"name":"formatPath"},"position":0,"#,
        r#""passed":{"call":{"name":"client.get"},"position":0}}},"line":2},"#,
        r#"{"within":"load","value":null,"site":{"argument":{"call":{"name":"client.get"},"position":0}},"#,
        r#""helper":{"call":{"name":"formatPath"},"strings":[0,"values"]},"line":2}],"relations":[]}"#
    );
    let site = |call: &str| Argument {
        call: named(call),
        position: Position::Index(0),
        receiver: None,
    };

    assert!(valid(line));
    assert_eq!(
        message(line),
        Ok(Message::File(File {
            path: "src/items.ts".to_owned(),
            declarations: Vec::new(),
            references: Vec::new(),
            strings: vec![
                StringUse {
                    within: Some("load".to_owned()),
                    value: Value::Constant("items/{0}".to_owned()),
                    site: Site::Argument(site("formatPath")),
                    line: 2,
                    passed: Some(site("client.get")),
                    helper: None,
                },
                StringUse {
                    within: Some("load".to_owned()),
                    value: Value::Unknown,
                    site: Site::Argument(site("client.get")),
                    line: 2,
                    passed: None,
                    helper: Some(Helper {
                        call: named("formatPath"),
                        receiver: None,
                        strings: vec![Position::Index(0), Position::Name("values".to_owned())],
                    }),
                },
            ],
            relations: Vec::new(),
        }))
    );
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --release --locked --bins -- strings:: readers::`
Expected: the build fails: `Helper` is not found in `crate::facts`, and `StringUse` and `Text` have no
fields `passed` and `helper`.

- [ ] **Step 3: Write the code**

```rust edit path=src/facts.rs
<<<<<<< find
    /// How it is used.
    pub site: Site,
    /// The line it is on.
    pub line: u32,
}
=======
    /// How it is used.
    pub site: Site,
    /// The line it is on.
    pub line: u32,
    /// When it is an argument of a helper call, the call the helper call is passed to (yak-graph spec
    /// FACT-13).
    pub passed: Option<Argument>,
    /// When it is a helper call's result, a value known only at run time, that helper call (yak-graph spec
    /// FACT-13).
    pub helper: Option<Helper>,
}

/// A helper call whose result is a call's argument (yak-graph spec FACT-13).
#[derive(Clone, Debug, PartialEq)]
pub struct Helper {
    /// The method or function called.
    pub call: Target,
    /// The call whose result it is made on, as an argument's.
    pub receiver: Option<Box<Receiver>>,
    /// The positions of its arguments that may be strings, each a string use of its own.
    pub strings: Vec<Position>,
}
>>>>>>> replace
```

```rust edit path=src/strings.rs
<<<<<<< find
//! (yak-graph spec FACT-12).
=======
//! (yak-graph spec FACT-12).
//!
//! A string that is an argument of a helper call, a call whose result is another call's argument, also
//! names the call the helper call is passed to; and the helper call's result, a value known only at run
//! time, names the helper call, with the positions of its arguments that may be strings. One level is
//! named: the call a helper call is passed to names none of its own (yak-graph spec FACT-13).
>>>>>>> replace
<<<<<<< find
use crate::facts::{Argument, Given, Piece, Receiver, Site, Target, Value};
=======
use crate::facts::{Argument, Given, Helper, Piece, Receiver, Site, Target, Value};
>>>>>>> replace
<<<<<<< find
    /// Where a part of it reads an import, its value with each such part marked with the read (yak-graph
    /// spec FACT-10).
    pub imported: Option<Worked>,
}
=======
    /// Where a part of it reads an import, its value with each such part marked with the read (yak-graph
    /// spec FACT-10).
    pub imported: Option<Worked>,
    /// When it is an argument of a helper call, the call the helper call is passed to (yak-graph spec
    /// FACT-13).
    pub passed: Option<Argument>,
    /// When it is a helper call's result, that helper call (yak-graph spec FACT-13).
    pub helper: Option<Helper>,
}
>>>>>>> replace
<<<<<<< find
        found: Vec::new(),
        values: RefCell::default(),
        declaring: Vec::new(),
    };
=======
        found: Vec::new(),
        values: RefCell::default(),
        declaring: Vec::new(),
        passed: HashMap::new(),
    };
>>>>>>> replace
<<<<<<< find
    /// (yak-graph spec FACT-11).
    declaring: Vec<u32>,
}
=======
    /// (yak-graph spec FACT-11).
    declaring: Vec<u32>,
    /// The call each helper call met so far is passed to, by the helper call's span (yak-graph spec
    /// FACT-13).
    passed: HashMap<(u32, u32), Argument>,
}
>>>>>>> replace
<<<<<<< find
            within: self.holders.of(offset),
            imported: value.reads().then_some(value),
        });
    }

    /// Records each argument of a call that may be a string, up to the first spread, which leaves the
    /// positions after it unknown.
    fn called(&mut self, callee: &Expression<'a>, arguments: &[Passed<'a>]) {
        let Some(name) = written(callee) else {
            return;
        };
        let receiver = self.receiver(callee, 0);

        for (position, argument) in (0..).zip(arguments) {
            let Some(expression) = argument.as_expression() else {
                break;
            };

            for value in self.branches(expression, 0) {
                let site = Site::Argument(Argument {
                    call: target(name.clone()),
                    position: Position::Index(position),
                    receiver: receiver.clone(),
                });

                self.found(value, site, expression.span().start);
            }
        }
    }
=======
            within: self.holders.of(offset),
            imported: value.reads().then_some(value),
            passed: None,
            helper: None,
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
>>>>>>> replace
<<<<<<< find
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        self.called(&call.callee, &call.arguments);
=======
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        self.called(&call.callee, &call.arguments, call.span);
>>>>>>> replace
<<<<<<< find
    fn visit_new_expression(&mut self, call: &NewExpression<'a>) {
        self.called(&call.callee, &call.arguments);
=======
    fn visit_new_expression(&mut self, call: &NewExpression<'a>) {
        self.called(&call.callee, &call.arguments, call.span);
>>>>>>> replace
```

```rust edit path=src/readers/built_in.rs
<<<<<<< find
                    site: text.site.clone(),
                    line: line(text.line),
                })
            })
        })
=======
                    site: text.site.clone(),
                    line: line(text.line),
                    passed: text.passed.clone(),
                    helper: text.helper.clone(),
                })
            })
        })
>>>>>>> replace
```

```rust edit path=src/linking/sample.rs
<<<<<<< find
    StringUse {
        within: Some(within.to_owned()),
        value,
        site,
        line,
    }
=======
    StringUse {
        within: Some(within.to_owned()),
        value,
        site,
        line,
        passed: None,
        helper: None,
    }
>>>>>>> replace
```

```rust edit path=src/readers/protocol.rs
<<<<<<< find
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, File, Given, Note, Piece, Published, Receiver, Reference, Relation,
    Site, StringUse, SymbolKind, Target, Unparsed, Value,
};
=======
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, File, Given, Helper, Note, Piece, Published, Receiver, Reference,
    Relation, Site, StringUse, SymbolKind, Target, Unparsed, Value,
};
>>>>>>> replace
<<<<<<< find
        site: nested(fields, "site", site)?,
        line: line(fields)?,
    })
}
=======
        site: nested(fields, "site", site)?,
        line: line(fields)?,
        passed: passed(fields)?,
        helper: optional(fields, "helper", helper)?,
    })
}

/// The call the helper call a string is an argument of is passed to, which an argument site may name
/// (yak-graph spec FACT-13).
fn passed(fields: &Map<String, Json>) -> Result<Option<Argument>, String> {
    match fields
        .get("site")
        .and_then(|site| site.get("argument"))
        .and_then(Json::as_object)
    {
        // The message names where the field is, as a field read through `nested` does.
        Some(argument) => optional(argument, "passed", self::argument)
            .map_err(|problem| format!("in `site`, in `argument`, {problem}")),
        None => Ok(None),
    }
}

/// The helper call a string of no value is the result of (yak-graph spec FACT-13).
fn helper(fields: &Map<String, Json>) -> Result<Helper, String> {
    Ok(Helper {
        call: nested(fields, "call", target)?,
        receiver: optional(fields, "receiver", receiver)?.map(Box::new),
        strings: positions(fields)?,
    })
}

/// The positions of a helper call's arguments that may be strings: each a whole number from 0, or a name.
fn positions(fields: &Map<String, Json>) -> Result<Vec<Position>, String> {
    let wrong = || "`strings` must be a list of whole numbers from 0 and argument names".to_owned();

    match fields.get("strings") {
        None => Ok(Vec::new()),
        Some(Json::Array(listed)) => listed
            .iter()
            .map(|each| match each {
                Json::Number(number) => number
                    .as_u64()
                    .and_then(|number| u32::try_from(number).ok())
                    .map(Position::Index),
                Json::String(name) if !name.is_empty() => Some(Position::Name(name.clone())),
                _ => None,
            })
            .collect::<Option<Vec<Position>>>()
            .ok_or_else(wrong),
        Some(_) => Err(wrong()),
    }
}
>>>>>>> replace
```

```json edit path=tests/reader/protocol.schema.json
<<<<<<< find
        "receiver": { "oneOf": [{ "$ref": "#/$defs/receiver" }, { "type": "null" }] }
      },
      "required": ["call", "position"],
=======
        "receiver": { "oneOf": [{ "$ref": "#/$defs/receiver" }, { "type": "null" }] },
        "passed": {
          "oneOf": [{ "$ref": "#/$defs/argument" }, { "type": "null" }],
          "description": "For a string that is an argument of a helper call, the call the helper call is passed to."
        }
      },
      "required": ["call", "position"],
>>>>>>> replace
<<<<<<< find
      "required": ["position", "value"],
      "additionalProperties": false
    },
=======
      "required": ["position", "value"],
      "additionalProperties": false
    },
    "helper": {
      "type": "object",
      "description": "A helper call whose result is a call's argument, with the positions of its arguments that may be strings.",
      "properties": {
        "call": { "$ref": "#/$defs/target" },
        "receiver": { "oneOf": [{ "$ref": "#/$defs/receiver" }, { "type": "null" }] },
        "strings": { "type": "array", "items": { "$ref": "#/$defs/position" } }
      },
      "required": ["call"],
      "additionalProperties": false
    },
>>>>>>> replace
<<<<<<< find
        "site": { "$ref": "#/$defs/site" },
        "line": { "$ref": "#/$defs/line" }
      },
      "required": ["value", "site", "line"],
=======
        "site": { "$ref": "#/$defs/site" },
        "line": { "$ref": "#/$defs/line" },
        "helper": {
          "oneOf": [{ "$ref": "#/$defs/helper" }, { "type": "null" }],
          "description": "For a value known only at run time that is a helper call's result, that helper call."
        }
      },
      "required": ["value", "site", "line"],
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --release --locked --bins -- strings:: readers::`
Expected: every test passes,
`names_the_call_a_helper_call_is_passed_to_and_the_helper_call_on_its_result` and
`reads_the_call_a_helper_call_is_passed_to_and_the_helper_call_on_its_result` among them.

- [ ] **Step 5: Commit**

```bash
git add src/facts.rs src/strings.rs src/strings src/readers src/linking/sample.rs tests/reader/protocol.schema.json
git commit -m "feat(graph): name the call a helper call is passed to, and the helper call on its result"
```
Expected: one commit, the hooks passing.

### Task 4: an HTTP call rule's formats, and TEST-1's made-up projects

**Implements:** RULE-17, RULE-18, TEST-9

**Test:** `cargo test --release --locked -- hand_off:: linking::calls a_call_through_a_path_helper`

**Files:**
- Modify: `src/hand_off/rules.rs`
- Modify: `src/hand_off/rules/tests.rs`
- Modify: `src/linking/calls.rs`
- Modify: `src/linking/calls/tests.rs`
- Modify: `tests/hand-off/hand-off-2.schema.json`
- Modify: `tests/proof.rs`

**Interfaces:**
- Consumes: task 1's `names_call`; task 3's `StringUse::passed`, `StringUse::helper` and `Helper`.
- Produces: `rules::Call` gains `formats: Vec<rules::Argument>`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=src/hand_off/rules/tests.rs
<<<<<<< find
            calls: vec![Mapped {
                name: simple("fetch"),
                method: Method::Any,
                argument: Position::Index(0),
            }],
        })))
    );
}
=======
            calls: vec![Mapped {
                name: simple("fetch"),
                method: Method::Any,
                argument: Position::Index(0),
            }],
            formats: Vec::new(),
        })))
    );
}

#[test]
fn reads_a_call_rule_with_the_helper_calls_that_build_a_path() {
    let rule = of(&json!({
        "kind": "httpCall",
        "calls": [{ "name": "client.get", "method": "GET", "argument": 0 }],
        "formats": [
            { "name": "formatPath", "argument": 0 },
            { "name": "Paths.Format", "argument": "template" }
        ]
    }));

    assert_eq!(
        rule,
        Ok(generic(Kind::Call(Call {
            calls: vec![Mapped {
                name: name(Some("client"), "get", None),
                method: get(),
                argument: Position::Index(0),
            }],
            formats: vec![
                Argument {
                    name: simple("formatPath"),
                    argument: Position::Index(0),
                },
                Argument {
                    name: name(Some("Paths"), "Format", None),
                    argument: Position::Name("template".to_owned()),
                },
            ],
            ..Call::default()
        })))
    );
}
>>>>>>> replace
<<<<<<< find
            calls: vec![Mapped {
                name: simple("fetch"),
                method: Method::Any,
                argument: Position::Index(1),
            }],
        })))
=======
            calls: vec![Mapped {
                name: simple("fetch"),
                method: Method::Any,
                argument: Position::Index(1),
            }],
            formats: Vec::new(),
        })))
>>>>>>> replace
<<<<<<< find
        (
            json!({ "kind": "httpCall", "files": [{ "glob": "../api/**" }] }),
            "in `files[0]`, `glob`: the glob `../api/**` is absolute or steps out of its folder with `..`",
        ),
=======
        (
            json!({ "kind": "httpCall", "files": [{ "glob": "../api/**" }] }),
            "in `files[0]`, `glob`: the glob `../api/**` is absolute or steps out of its folder with `..`",
        ),
        (
            json!({ "kind": "httpCall", "formats": [{ "name": "formatPath", "argument": 0 }] }),
            "a rule of the kind `httpCall` names at least one of `exports`, `types`, `files` and `calls`",
        ),
        (
            json!({ "kind": "httpCall", "calls": [{ "name": "get", "argument": 0 }], "formats": [{ "argument": 0 }] }),
            "in `formats[0]`, `name` is missing",
        ),
        (
            json!({
                "kind": "httpCall",
                "calls": [{ "name": "get", "argument": 0 }],
                "formats": [{ "name": "formatPath", "argument": -1 }]
            }),
            "in `formats[0]`, `argument` must be an argument's position, from 0, or its name",
        ),
>>>>>>> replace
```

```rust edit path=src/linking/calls/tests.rs
<<<<<<< find
use crate::facts::{Argument, Facts, File, Receiver, Site, StringUse, SymbolKind, Value};
=======
use crate::facts::{Argument, Facts, File, Helper, Receiver, Site, StringUse, SymbolKind, Value};
>>>>>>> replace
<<<<<<< find
#[test]
fn a_call_named_with_a_namespace_matches_a_chained_call_and_a_bare_name_any_call_of_it() {
=======
#[test]
fn takes_a_formats_argument_as_the_path_of_the_call_the_helper_call_is_passed_to() {
    let get = || Argument {
        call: unresolved("client.get", &[]),
        position: Position::Index(0),
        receiver: None,
    };
    let helper = |name: &str, strings: &[u32]| {
        Some(Helper {
            call: unresolved(name, &[]),
            receiver: None,
            strings: strings.iter().map(|at| Position::Index(*at)).collect(),
        })
    };
    let result = |line: u32, made_by: Option<Helper>| StringUse {
        helper: made_by,
        ..string("load", Value::Unknown, Site::Argument(get()), line)
    };
    let given = |value: Value, call: &str, position: u32, line: u32, to: Argument| StringUse {
        passed: Some(to),
        ..string("load", value, argument(unresolved(call, &[]), position), line)
    };
    let facts = Facts {
        files: vec![File {
            strings: vec![
                // A helper the rule names, given a constant: the constant is the call's path.
                result(2, helper("formatPath", &[0, 1])),
                given(constant("items/{0}"), "formatPath", 0, 2, get()),
                given(Value::Unknown, "formatPath", 1, 2, get()),
                // Given a value known only at run time: one call end of no value.
                result(3, helper("formatPath", &[0])),
                given(Value::Unknown, "formatPath", 0, 3, get()),
                // A helper the rule does not name: its result stays a call end of no value.
                result(4, helper("encode", &[0])),
                given(constant("items"), "encode", 0, 4, get()),
                // A helper with no string at the format's position: its result stays.
                result(5, helper("formatPath", &[])),
                // A helper call passed to a call the rule does not name makes no end.
                given(
                    constant("other"),
                    "formatPath",
                    0,
                    6,
                    Argument {
                        call: unresolved("log", &[]),
                        ..get()
                    },
                ),
            ],
            ..file("src/client.ts")
        }],
        ..Facts::default()
    };
    let rule = |formats: Json| {
        json!({
            "kind": "httpCall",
            "calls": [{ "name": "client.get", "method": "GET", "argument": 0 }],
            "formats": formats
        })
    };
    let at = |line: u32, path: Option<&str>| call("src/client.ts", "load", line, Method::Named("GET".to_owned()), path);
    let unchanged = vec![at(2, None), at(3, None), at(4, None), at(5, None)];

    assert_eq!(
        read(&facts, &rule(json!([{ "name": "formatPath", "argument": 0 }]))),
        vec![at(2, Some("items/{0}")), at(3, None), at(4, None), at(5, None)]
    );
    // With no formats, and with a format given by name, which no argument here is given by, each helper
    // call's result is a call end of no value, and no helper's argument makes one.
    assert_eq!(read(&facts, &rule(json!([]))), unchanged);
    assert_eq!(
        read(&facts, &rule(json!([{ "name": "formatPath", "argument": "template" }]))),
        unchanged
    );
}

#[test]
fn a_call_named_with_a_namespace_matches_a_chained_call_and_a_bare_name_any_call_of_it() {
>>>>>>> replace
```

```rust edit path=tests/proof.rs
<<<<<<< find
/// The front end's rule: the values of the `Routes` object are request paths, and so is the first
/// argument of a call of `get`, a GET (yak-graph spec RULE-3).
fn web_rules() -> Value {
    json!([{
        "pack": "generic",
        "kind": "httpCall",
        "exports": [{ "name": "Routes" }],
        "calls": [{ "name": "get", "method": "GET", "argument": 0 }]
    }])
}
=======
/// The front end's rule: the values of the `Routes` object are request paths, and so is the first
/// argument of a call of `get`, a GET, or the first argument of a `formatPath` passed there (yak-graph spec
/// RULE-3, RULE-17).
fn web_rules() -> Value {
    json!([{
        "pack": "generic",
        "kind": "httpCall",
        "exports": [{ "name": "Routes" }],
        "calls": [{ "name": "get", "method": "GET", "argument": 0 }],
        "formats": [{ "name": "formatPath", "argument": 0 }]
    }])
}
>>>>>>> replace
<<<<<<< find
            "{from}: {links:?}"
        );
    }
}

#[test]
fn a_front_end_that_uses_a_package_another_project_publishes_is_reached_through_the_package_link() {
=======
            "{from}: {links:?}"
        );
    }
}

#[test]
fn a_call_through_a_path_helper_and_a_call_choosing_between_two_paths_link_exactly() {
    let proof = Proof::new("proof-call-paths");

    proof
        .web
        .write(
            "src/part-paths.ts",
            "import { http } from './http';\n\nconst formatPath = (template: string, ...values: unknown[]) => \
             template;\n\nexport const partByPath = (id: number) => http.get(formatPath('/api/parts/{0}', \
             id));\n\nexport const partOrParts = (id?: number) =>\n  http.get(id === undefined ? '/api/parts' : \
             `/api/parts/${id}`);\n",
        )
        .commit();

    let hand_off = proof.hand_off(&[], csharp());
    let links = links_of(&proof.links(&hand_off));

    // The helper's argument is the call's path, and each branch of the choice is a path of its own: each
    // link is exact (RULE-17, FACT-12, TEST-9).
    for (from, to) in [
        ("src/part-paths.ts.partByPath", "Acme.Api.Parts.PartsController.Get"),
        ("src/part-paths.ts.partOrParts", "Acme.Api.Parts.PartsController.List"),
        ("src/part-paths.ts.partOrParts", "Acme.Api.Parts.PartsController.Get"),
    ] {
        assert!(
            links.contains(&(
                format!("acme/web {from}"),
                format!("acme/api {to}"),
                "http".to_owned(),
                "exact".to_owned(),
            )),
            "{from} to {to}: {links:?}"
        );
    }
}

#[test]
fn a_front_end_that_uses_a_package_another_project_publishes_is_reached_through_the_package_link() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --release --locked -- hand_off:: linking::calls a_call_through_a_path_helper`
Expected: the build fails: `Call` has no field `formats`.

- [ ] **Step 3: Write the code**

```rust edit path=src/hand_off/rules.rs
<<<<<<< find
/// The lists a call rule may name (yak-graph spec RULE-3).
const CALL_FIELDS: [&str; 4] = ["exports", "types", "files", "calls"];
=======
/// The lists a call rule may name, of which it names at least one (yak-graph spec RULE-3).
const CALL_LISTS: [&str; 4] = ["exports", "types", "files", "calls"];

/// The fields of a call rule: its lists, and the helper calls that build a path (yak-graph spec RULE-3,
/// RULE-17).
const CALL_FIELDS: [&str; 5] = ["exports", "types", "files", "calls", "formats"];
>>>>>>> replace
<<<<<<< find
    /// Files whose constants are paths.
    pub files: Vec<Globbed>,
    /// Calls whose argument is a path, each name with its HTTP method.
    pub calls: Vec<Mapped>,
}
=======
    /// Files whose constants are paths.
    pub files: Vec<Globbed>,
    /// Calls whose argument is a path, each name with its HTTP method.
    pub calls: Vec<Mapped>,
    /// Helper calls whose argument at a position is the path of the call they are passed to (yak-graph spec
    /// RULE-17).
    pub formats: Vec<Argument>,
}
>>>>>>> replace
<<<<<<< find
/// A call rule's lists (yak-graph spec RULE-3).
fn call(rule: &Map<String, Value>) -> Result<Call, String> {
    let call = Call {
        exports: entries(rule, "exports", valued)?,
        types: entries(rule, "types", valued)?,
        files: entries(rule, "files", globbed)?,
        calls: entries(rule, "calls", mapped)?,
    };

    if call == Call::default() {
        Err(none_named("httpCall", &CALL_FIELDS))
    } else {
        Ok(call)
    }
}
=======
/// A call rule's lists, and its formats (yak-graph spec RULE-3, RULE-17).
fn call(rule: &Map<String, Value>) -> Result<Call, String> {
    let call = Call {
        exports: entries(rule, "exports", valued)?,
        types: entries(rule, "types", valued)?,
        files: entries(rule, "files", globbed)?,
        calls: entries(rule, "calls", mapped)?,
        formats: entries(rule, "formats", argument)?,
    };
    let names_no_list =
        call.exports.is_empty() && call.types.is_empty() && call.files.is_empty() && call.calls.is_empty();

    if names_no_list {
        Err(none_named("httpCall", &CALL_LISTS))
    } else {
        Ok(call)
    }
}
>>>>>>> replace
```

```rust edit path=src/linking/calls.rs
<<<<<<< find
//! member of it, at any depth (yak-graph spec RULE-3a).
=======
//! member of it, at any depth (yak-graph spec RULE-3a).
//!
//! A helper call the rule names as a format, passed at a position a call of the rule names, gives that
//! call its path: the helper's argument at the format's position is the call end, with the call's method,
//! and the helper call's result makes none, so each such call makes one end. Where the helper's argument
//! at that position is not a string the reader reported, the result stays a call end of no value
//! (yak-graph spec RULE-17).
>>>>>>> replace
<<<<<<< find
use crate::facts::{Declaration, Site, SymbolKind};
=======
use crate::facts::{Argument, Declaration, Site, StringUse, SymbolKind};
>>>>>>> replace
<<<<<<< find
                Site::Argument(argument) => rule
                    .calls
                    .iter()
                    .find(|mapped| {
                        names_call(&mapped.name, &argument.call, argument.receiver.as_deref())
                            && mapped.argument == argument.position
                    })
                    .map(|mapped| &mapped.method),
=======
                Site::Argument(argument) => called(rule, string, argument),
>>>>>>> replace
<<<<<<< find
/// The method of a value the rule says is a path: one an export's object holds, at any depth, a type's
=======
/// The method of a call's argument the rule says is a path: an argument at the position a call of the rule
/// names, unless it is the result of a helper call the rule names as a format whose argument at the
/// format's position is a string; or that argument, when the helper call is passed at such a position
/// (yak-graph spec RULE-3, RULE-17).
fn called<'r>(rule: &'r Call, string: &StringUse, argument: &Argument) -> Option<&'r Method> {
    let mapped = |call: &Argument| {
        rule.calls
            .iter()
            .find(|mapped| {
                names_call(&mapped.name, &call.call, call.receiver.as_deref()) && mapped.argument == call.position
            })
            .map(|mapped| &mapped.method)
    };
    // The helper call's result, when the helper is a format given a string at the format's position.
    let result_of_format = string.helper.as_ref().is_some_and(|helper| {
        rule.formats.iter().any(|each| {
            names_call(&each.name, &helper.call, helper.receiver.as_deref()) && helper.strings.contains(&each.argument)
        })
    });
    // The string a format is given at the format's position.
    let given_to_format = rule.formats.iter().any(|each| {
        names_call(&each.name, &argument.call, argument.receiver.as_deref()) && each.argument == argument.position
    });
    let own = if result_of_format { None } else { mapped(argument) };

    own.or_else(|| string.passed.as_ref().filter(|_| given_to_format).and_then(mapped))
}

/// The method of a value the rule says is a path: one an export's object holds, at any depth, a type's
>>>>>>> replace
```

```json edit path=tests/hand-off/hand-off-2.schema.json
<<<<<<< find
        "calls": { "type": "array", "items": { "$ref": "#/$defs/mapped" } }
      },
      "required": ["pack", "kind"],
=======
        "calls": { "type": "array", "items": { "$ref": "#/$defs/mapped" } },
        "formats": { "type": "array", "items": { "$ref": "#/$defs/named" } }
      },
      "required": ["pack", "kind"],
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `dotnet test --solution readers/dotnet/Readers.slnx`
Expected: the C# reader builds and its tests pass, so the proof can read the made-up API.

Run: `cargo test --release --locked -- hand_off:: linking::calls a_call_through_a_path_helper`
Expected: every test passes, `reads_a_call_rule_with_the_helper_calls_that_build_a_path`,
`takes_a_formats_argument_as_the_path_of_the_call_the_helper_call_is_passed_to` and
`a_call_through_a_path_helper_and_a_call_choosing_between_two_paths_link_exactly` among them.

Run: `cargo test --release --locked --test proof`
Expected: every proof test passes.

- [ ] **Step 5: Commit**

```bash
git add src/hand_off src/linking/calls.rs src/linking/calls tests/hand-off/hand-off-2.schema.json tests/proof.rs
git commit -m "feat(graph): take a format's argument as the path of the call it is passed to"
```
Expected: one commit, the hooks passing.
