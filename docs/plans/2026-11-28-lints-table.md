# The lints table and its fixes: implementation plan

**Goal:** the second of the spec's two pull requests: `.git-blame-ignore-revs` names the reformat's
commit, `Cargo.toml` turns on clippy's pedantic group and the compiler's `missing_docs`, every warning
they bring is settled, and `CONTRIBUTING.md` tells contributors how lints, formatting and blame work.

**Architecture:** the settings are checked by `scripts/rust-settings.test.mjs`, which the reformat plan
started; the warning fixes are edits in place, with `#[expect]` on the smallest item where a fix would
read worse; the notes go in `CONTRIBUTING.md` beside the gates, checked by
`scripts/contributing.test.mjs`. The branch is `feat/lints-table`, made from main after the reformat's
pull request (#55) merged with a merge commit, so the formatting commit keeps its hash there.

**Spec:** docs/specs/2026-11-28-lints-table-and-rustfmt-design.md

**Implements:** FMT-3, LINT-1, LINT-2, LINT-3, LINT-4, LINT-5, DOC-1, DOC-2

## Global constraints

- `.git-blame-ignore-revs` lists the formatting commit's hash on main,
  `10c0ec2f3fa3abc71f9d4f9650a49015540e1942` (`style: format the crate to a 120-column width`), with a
  comment naming it; this pull request holds no formatting-only commit of its own (FMT-3).
- `Cargo.toml` gains exactly `[lints.rust] missing_docs = "warn"` and
  `[lints.clippy] pedantic = { level = "warn", priority = -1 }` (LINT-1).
- Every warning is fixed by default, or silenced on the smallest item with
  `#[expect(lint, reason = "...")]` where the fix would read worse; never a crate-wide allow or a
  module-wide attribute; a fix that would change what the analyzer reads, parses or reports is never
  made (LINT-2).
- The seven case-sensitive extension comparisons keep today's behaviour, each silenced at its site; the
  five inside an `if` condition are bound to a named `let` that carries the `#[expect]` (LINT-3).
- A warning in code built on only some targets is settled like any other; a lint firing on only some
  targets in code built on all five is fixed, or silenced with `#[cfg_attr(<targets>, expect(...))]`
  (LINT-4).
- CI keeps `-D warnings`; a toolchain update that brings new pedantic lints fixes them in its own pull
  request (LINT-5).
- Commits use types that do not release: `chore`, `build`, `refactor`, `test`, `docs`.

## The decisions this plan makes

1. **`.git-blame-ignore-revs` lands in the first commit after the plan's own.** FMT-3 asks for the
   pull request's first commit; the branch's first commit is this plan (`docs:`), which changes no
   code, so the file goes in the first commit that does.
2. **The warnings were measured on main at `f7e2359`**, with the table added: 77 on Windows, the same in
   release and debug builds. 44 had a fix clippy applies itself (`cargo clippy --fix`): the `if let`
   for a single-pattern `match`, `map_or_default` for `map(..).unwrap_or_default()`, `assert_eq!` and
   `is_empty` checks in tests, raw strings without needless hashes, and backticks in one doc comment.
   Those are written out in the blocks below like every other fix; two of its `if let` rewrites needed
   a `;` that clippy's own fix left out.
3. **Fixed by hand:** `format!` collected into a `String` in `at_base` becomes a fold with `write!`;
   two match arms with one body in `glob.rs` become one `(_, false)` arm; the three wildcard arms that
   return a `Found` name `Found::Done(_)`; two bindings too close to `uses` are renamed `used_names` and
   `used_name`; `resolved` in `reading::read` becomes `resolutions`, too close to `resolver`; the test
   that builds a YAML chain writes with `writeln!` and builds its 98,000 items in a `Vec`, not a 16 KiB
   array on the stack.
4. **Silenced, each on its item, because the fix reads worse:**
   - `case_sensitive_file_extension_comparisons`, seven times (LINT-3, owner).
   - `option_option` on `complexity::Detail::base` and on the `key` of `yaml`'s `Open::Map`: each
     holds three states its comment names, read in one match; an enum for each would add a type to say
     what the comment says.
   - `too_many_lines` on `files::list`, `forms::Former::values` and `tsconfig::load`: `list` and `load`
     are one pass each, whose steps share the state they build; `values` is one match arm per kind of
     node, a table read as one.
   - `struct_field_names` on `imports::Name::name`: the export's own name, as spec USE-1 calls it;
     renaming it would touch every reader of an import for no gain in meaning.
   - `needless_pass_by_value` on `git::not_started`, so each call reads `map_err(not_started)`, and on
     the tests' `stack` helpers and `Project::hand_off`, so each test passes its `json!` values as they
     are.
5. **No fix changes behaviour.** Every edit keeps what the analyzer reads and reports; the release test
   suite gives the same results before and after.

## Review focus

- **Code built only on Unix or Linux was not linted here.** This machine builds Windows only, so the
  `#[cfg(unix)]` code in `src/launcher.rs`, `tests/file-list.test.rs` and `tests/life.test.rs`, and the
  `#[cfg(target_os = "linux")]` test, have not been through the pedantic lints. CI's run on all five
  targets is the check (LINT-4); a warning there is settled on the branch by the same rules, an
  amendment with its reason.
- **A fix that changes behaviour.** `map_or_default`, the `if let` rewrites and the renamed bindings
  must do exactly what the code did. Pinned by Task 3's and Task 4's test lines, which run the whole
  release suite, and by comparing its results with main's.
- **An `#[expect]` that a toolchain update leaves unfulfilled.** It fails the lint gate; LINT-5 says the
  update's pull request settles it.

### Task 1: Blame skips the reformat

**Implements:** FMT-3

**Test:** `node --test scripts/rust-settings.test.mjs`

**Files:**
- Modify: `scripts/rust-settings.test.mjs`
- Create: `.git-blame-ignore-revs`

**Interfaces:**
- Consumes: the formatting commit `10c0ec2f3fa3abc71f9d4f9650a49015540e1942` on main.
- Produces: `.git-blame-ignore-revs`, which Task 5's notes name.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/rust-settings.test.mjs
<<<<<<< find
  assert.equal(settings, 'edition = "2024"\nmax_width = 120\n');
});
=======
  assert.equal(settings, 'edition = "2024"\nmax_width = 120\n');
});

test('blame skips the commit that only reformatted the crate (spec FMT-3)', () => {
  const listed = readFileSync(join(ROOT, '.git-blame-ignore-revs'), 'utf8')
    .split(/\r?\n/u)
    .filter((line) => line.trim() !== '' && !line.startsWith('#'));

  assert.deepEqual(listed, ['10c0ec2f3fa3abc71f9d4f9650a49015540e1942']);
});
>>>>>>> replace
```

```bash
node --test scripts/rust-settings.test.mjs
```

Expected: the FMT-3 test fails with `ENOENT`; the FMT-1 test passes.

- [ ] **Step 2: List the commit**

```text path=.git-blame-ignore-revs
# style: format the crate to a 120-column width (rustfmt.toml, max_width 120), merged in #55
10c0ec2f3fa3abc71f9d4f9650a49015540e1942
```

- [ ] **Step 3: Run it and see it pass**

```bash
node --test scripts/rust-settings.test.mjs
git cat-file -t 10c0ec2f3fa3abc71f9d4f9650a49015540e1942
```

Expected: both tests pass; `git cat-file` prints `commit`.

- [ ] **Step 4: Commit**

```bash
git add scripts/rust-settings.test.mjs .git-blame-ignore-revs
git commit -m "chore: skip the reformat in blame"
```

Expected: one commit with the two files.

### Task 2: Turn on the pedantic lints

**Implements:** LINT-1

**Test:** `node --test scripts/rust-settings.test.mjs`

**Files:**
- Modify: `scripts/rust-settings.test.mjs`
- Modify: `Cargo.toml`

**Interfaces:**
- Consumes: `Cargo.toml` as it is on main.
- Produces: the `[lints]` table, which makes the lint gate fail until Tasks 3 and 4 settle the warnings.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/rust-settings.test.mjs
<<<<<<< find
  assert.deepEqual(listed, ['10c0ec2f3fa3abc71f9d4f9650a49015540e1942']);
});
=======
  assert.deepEqual(listed, ['10c0ec2f3fa3abc71f9d4f9650a49015540e1942']);
});

test("Cargo.toml turns on clippy's pedantic group and the compiler's missing_docs (spec LINT-1)", () => {
  const manifest = readFileSync(join(ROOT, 'Cargo.toml'), 'utf8').replaceAll('\r\n', '\n');

  assert.ok(
    manifest.includes(
      '\n[lints.rust]\nmissing_docs = "warn"\n\n[lints.clippy]\npedantic = { level = "warn", priority = -1 }\n'
    )
  );
});
>>>>>>> replace
```

```bash
node --test scripts/rust-settings.test.mjs
```

Expected: the LINT-1 test fails; the other two pass.

- [ ] **Step 2: Add the table**

```toml edit path=Cargo.toml
<<<<<<< find
# prints against the copy of SARIF's (spec FIX-3). Never part of the binary.
jsonschema = { version = "=0.61.2", default-features = false }
=======
# prints against the copy of SARIF's (spec FIX-3). Never part of the binary.
jsonschema = { version = "=0.61.2", default-features = false }

[lints.rust]
missing_docs = "warn"

[lints.clippy]
pedantic = { level = "warn", priority = -1 }
>>>>>>> replace
```

- [ ] **Step 3: Run it and see it pass**

```bash
node --test scripts/rust-settings.test.mjs
cargo clippy --release --all-targets --locked -- -D warnings 2>&1 | grep -c "^error"
```

Expected: the three tests pass; clippy now fails, with the warnings Tasks 3 and 4 settle.

- [ ] **Step 4: Commit**

```bash
git add scripts/rust-settings.test.mjs Cargo.toml
git commit -m "build: turn on clippy's pedantic lints and missing docs"
```

Expected: one commit with the two files.

### Task 3: Settle the warnings in the analyzer's code

**Implements:** LINT-2, LINT-3, LINT-4

**Test:** `cargo clippy --release --bins --locked -- -D warnings && cargo test --release --locked`

**Files:**
- Modify: `src/complexity.rs`, `src/entries.rs`, `src/files.rs`, `src/findings.rs`, `src/forms.rs`,
  `src/functions.rs`, `src/git.rs`, `src/glob.rs`, `src/imports.rs`, `src/marks.rs`, `src/pages.rs`,
  `src/reading.rs`, `src/resolve.rs`, `src/tsconfig.rs`, `src/yaml.rs`

**Interfaces:**
- Consumes: the `[lints]` table from Task 2.
- Produces: a binary that builds with no warning under it; the renamed local `resolutions` in
  `reading::read` (the `Reading` field keeps the name `resolved`).

- [ ] **Step 1: See the warnings**

```bash
cargo clippy --release --bins --locked -- -D warnings 2>&1 | grep -c "^error"
```

Expected: a count above 0, the warnings in `src/`.

- [ ] **Step 2: Fix them**

```rust edit path=src/complexity.rs
<<<<<<< find
    pub over: Vec<&'static str>,
    /// Its scores at the base: none without a base, and `Some(None)` where the base does not have
    /// the function.
    pub base: Option<Option<Scores>>,
}
=======
    pub over: Vec<&'static str>,
    /// Its scores at the base: none without a base, and `Some(None)` where the base does not have
    /// the function.
    #[expect(
        clippy::option_option,
        reason = "the three states (no base, a base without the function, its scores there) are documented here and read in one match"
    )]
    pub base: Option<Option<Scores>>,
}
>>>>>>> replace
<<<<<<< find
/// What a new finding's message adds of the base: for each measure it is over, the base's score, and
/// where that was not over the limit, so (spec NEW-3).
pub fn at_base(over: &[&str], base: Scores, limits: Limits) -> String {
    over.iter()
        .map(|measure| {
            let was = base.score(measure);
            let against = match was.cmp(&limits.limit(measure).unwrap_or_default()) {
                Ordering::Greater => "",
                Ordering::Equal => ", at the limit",
                Ordering::Less => ", under the limit",
            };

            format!(" At the base its {measure} complexity was {was}{against}.")
        })
        .collect()
}

/// Reads the working tree as `audit` does, with the hand-off file given or with none, and returns the
=======
/// What a new finding's message adds of the base: for each measure it is over, the base's score, and
/// where that was not over the limit, so (spec NEW-3).
pub fn at_base(over: &[&str], base: Scores, limits: Limits) -> String {
    over.iter().fold(String::new(), |mut text, measure| {
        let was = base.score(measure);
        let against = match was.cmp(&limits.limit(measure).unwrap_or_default()) {
            Ordering::Greater => "",
            Ordering::Equal => ", at the limit",
            Ordering::Less => ", under the limit",
        };

        let _ = write!(text, " At the base its {measure} complexity was {was}{against}.");
        text
    })
}

/// Reads the working tree as `audit` does, with the hand-off file given or with none, and returns the
>>>>>>> replace
```

```rust edit path=src/entries.rs
<<<<<<< find
                continue;
            }

            match resolved(&command.folder, value).filter(|path| listed.contains(path.as_str())) {
                Some(path) => named.push((command.folder.as_str(), path)),
                None => {
                    let naming = match command.script {
                        Some(script) => format!("The script `{script}` in {}", command.file),
                        None => format!("A command in {}", command.file),
                    };

                    missing.insert((
                        command.file.clone(),
                        format!(
                            "{naming} names `{value}` after `{option}` as a configuration file of `{}`, and \
                             no listed file is there, so it adds no entry point.",
                            options.program
                        ),
                    ));
                }
            }
        }
    }
=======
                continue;
            }

            if let Some(path) = resolved(&command.folder, value).filter(|path| listed.contains(path.as_str())) {
                named.push((command.folder.as_str(), path));
            } else {
                let naming = match command.script {
                    Some(script) => format!("The script `{script}` in {}", command.file),
                    None => format!("A command in {}", command.file),
                };

                missing.insert((
                    command.file.clone(),
                    format!(
                        "{naming} names `{value}` after `{option}` as a configuration file of `{}`, and \
                         no listed file is there, so it adds no entry point.",
                        options.program
                    ),
                ));
            }
        }
    }
>>>>>>> replace
<<<<<<< find

/// The property paths a declaration's field holds, each a list of keys.
fn property_paths(value: Option<&Value>) -> Vec<Vec<String>> {
    value
        .and_then(Value::as_array)
        .map(|paths| {
            paths
                .iter()
                .map(|path| texts(Some(path)).into_iter().map(str::to_owned).collect())
                .collect()
        })
        .unwrap_or_default()
}

/// Whether the analyzer reads a glob a tool's configuration file states: one KEY-5 reads, that does not
=======

/// The property paths a declaration's field holds, each a list of keys.
fn property_paths(value: Option<&Value>) -> Vec<Vec<String>> {
    value.and_then(Value::as_array).map_or_default(|paths| {
        paths
            .iter()
            .map(|path| texts(Some(path)).into_iter().map(str::to_owned).collect())
            .collect()
    })
}

/// Whether the analyzer reads a glob a tool's configuration file states: one KEY-5 reads, that does not
>>>>>>> replace
<<<<<<< find
fn texts(declaration: Option<&Value>) -> Vec<&str> {
    declaration
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}
=======
fn texts(declaration: Option<&Value>) -> Vec<&str> {
    declaration
        .and_then(Value::as_array)
        .map_or_default(|list| list.iter().filter_map(Value::as_str).collect())
}
>>>>>>> replace
```

```rust edit path=src/files.rs
<<<<<<< find
    /// The kind of the file with the path given.
    fn of(path: &str) -> Self {
        let name = path.rsplit('/').next().unwrap_or(path);

        if DECLARATION_ENDINGS.iter().any(|ending| name.ends_with(ending)) {
            Self::Declaration
        } else if SCRIPT_ENDINGS.iter().any(|ending| name.ends_with(ending)) {
            Self::Script
        } else if name.ends_with(".vue") {
            Self::Vue
        } else if name.ends_with(".mdx") {
            Self::Mdx
        } else if name.ends_with(".html") {
            Self::Page
        } else if name == "package.json" {
            Self::Manifest
        } else if name == "jsconfig.json" || (name.starts_with("tsconfig") && name.ends_with(".json")) {
            Self::Tsconfig
        } else {
            Self::Other
=======
    /// The kind of the file with the path given.
    fn of(path: &str) -> Self {
        let name = path.rsplit('/').next().unwrap_or(path);
        #[expect(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "the analyzer matches extensions by case on purpose, as TypeScript and the bundlers do"
        )]
        let vue = name.ends_with(".vue");
        #[expect(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "the analyzer matches extensions by case on purpose, as TypeScript and the bundlers do"
        )]
        let mdx = name.ends_with(".mdx");
        #[expect(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "the analyzer matches extensions by case on purpose, as TypeScript and the bundlers do"
        )]
        let html = name.ends_with(".html");
        #[expect(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "the analyzer matches extensions by case on purpose, as TypeScript and the bundlers do"
        )]
        let json = name.ends_with(".json");

        if DECLARATION_ENDINGS.iter().any(|ending| name.ends_with(ending)) {
            Self::Declaration
        } else if SCRIPT_ENDINGS.iter().any(|ending| name.ends_with(ending)) {
            Self::Script
        } else if vue {
            Self::Vue
        } else if mdx {
            Self::Mdx
        } else if html {
            Self::Page
        } else if name == "package.json" {
            Self::Manifest
        } else if name == "jsconfig.json" || (name.starts_with("tsconfig") && json) {
            Self::Tsconfig
        } else {
            Self::Other
>>>>>>> replace
<<<<<<< find
}

/// Asks git for the file list of the root. What was left out on the way is added to the notices.
pub fn list(root: &Path, notices: &mut Vec<Notice>) -> Result<Listing, Stop> {
    root_spelling(root)?;
=======
}

/// Asks git for the file list of the root. What was left out on the way is added to the notices.
#[expect(
    clippy::too_many_lines,
    reason = "one pass over git's list, each step of spec LIST-1 to LIST-10 in order; split, the steps would lose the state they share"
)]
pub fn list(root: &Path, notices: &mut Vec<Notice>) -> Result<Listing, Stop> {
    root_spelling(root)?;
>>>>>>> replace
```

```rust edit path=src/findings.rs
<<<<<<< find
/// The unused files, exports and types, by the uses given, in every file the analyzer reports on but
/// the files given (spec KIND-1, KIND-2; ignoring spec DEAD-1).
fn unused(reading: &Reading, uses: &Uses, unreported: &BTreeSet<String>, found: &mut Vec<Finding>) {
    let used: BTreeSet<(&str, Option<&str>)> = uses
        .list
        .iter()
        .map(|used| (used.file.as_str(), used.name.as_deref()))
=======
/// The unused files, exports and types, by the uses given, in every file the analyzer reports on but
/// the files given (spec KIND-1, KIND-2; ignoring spec DEAD-1).
fn unused(reading: &Reading, uses: &Uses, unreported: &BTreeSet<String>, found: &mut Vec<Finding>) {
    let used_names: BTreeSet<(&str, Option<&str>)> = uses
        .list
        .iter()
        .map(|used| (used.file.as_str(), used.name.as_deref()))
>>>>>>> replace
<<<<<<< find
        for export in &read.exports {
            let name = export.name.as_str();

            if used.contains(&(path, None)) || used.contains(&(path, Some(name))) {
                continue;
            }
=======
        for export in &read.exports {
            let name = export.name.as_str();

            if used_names.contains(&(path, None)) || used_names.contains(&(path, Some(name))) {
                continue;
            }
>>>>>>> replace
```

```rust edit path=src/forms.rs
<<<<<<< find
    /// Writes the values that make two nodes of one kind differ: every field oxc's `ContentEq` compares
    /// that is not a child node, and which optional child is present where two are of one type (spec
    /// SAME-1).
    fn values(&mut self, kind: AstKind<'_>) {
        match kind {
            AstKind::IdentifierName(node) => self.name(node.name.as_str()),
=======
    /// Writes the values that make two nodes of one kind differ: every field oxc's `ContentEq` compares
    /// that is not a child node, and which optional child is present where two are of one type (spec
    /// SAME-1).
    #[expect(
        clippy::too_many_lines,
        reason = "one arm per kind of node, a table read as one; split, it would scatter the table"
    )]
    fn values(&mut self, kind: AstKind<'_>) {
        match kind {
            AstKind::IdentifierName(node) => self.name(node.name.as_str()),
>>>>>>> replace
<<<<<<< find
            }
            AstKind::JSXText(node) => self.string(&rendered(node.value.as_str())),
            AstKind::RegExpLiteral(node) => {
                self.string(&format!("/{}/{:?}", node.regex.pattern.text.as_str(), node.regex.flags))
            }
            AstKind::Directive(node) => self.string(node.directive.as_str()),
            AstKind::NumericLiteral(node) => self.number(&node.value.to_bits().to_le_bytes()),
=======
            }
            AstKind::JSXText(node) => self.string(&rendered(node.value.as_str())),
            AstKind::RegExpLiteral(node) => {
                self.string(&format!("/{}/{:?}", node.regex.pattern.text.as_str(), node.regex.flags));
            }
            AstKind::Directive(node) => self.string(node.directive.as_str()),
            AstKind::NumericLiteral(node) => self.number(&node.value.to_bits().to_le_bytes()),
>>>>>>> replace
<<<<<<< find
                )
            )),
            AstKind::TSMethodSignature(node) => {
                self.flags(format_args!("{:?}", (&node.computed, &node.kind, &node.optional)))
            }
            AstKind::TSNamedTupleMember(node) => self.flags(format_args!("{}", node.optional)),
            AstKind::TSNamespaceDeclaration(node) => {
                self.flags(format_args!("{:?}", (&node.declare, &node.kind)));
            }
            AstKind::TSPropertySignature(node) => {
                self.flags(format_args!("{:?}", (&node.computed, &node.optional, &node.readonly)))
            }
            AstKind::TSTypeAliasDeclaration(node) => self.flags(format_args!("{}", node.declare)),
            AstKind::TSTypeOperator(node) => self.flags(format_args!("{:?}", node.operator)),
=======
                )
            )),
            AstKind::TSMethodSignature(node) => {
                self.flags(format_args!("{:?}", (&node.computed, &node.kind, &node.optional)));
            }
            AstKind::TSNamedTupleMember(node) => self.flags(format_args!("{}", node.optional)),
            AstKind::TSNamespaceDeclaration(node) => {
                self.flags(format_args!("{:?}", (&node.declare, &node.kind)));
            }
            AstKind::TSPropertySignature(node) => {
                self.flags(format_args!("{:?}", (&node.computed, &node.optional, &node.readonly)));
            }
            AstKind::TSTypeAliasDeclaration(node) => self.flags(format_args!("{}", node.declare)),
            AstKind::TSTypeOperator(node) => self.flags(format_args!("{:?}", node.operator)),
>>>>>>> replace
<<<<<<< find
                let piece = (token.kind() == Kind::JSXText)
                    .then(|| text.get(offset(token.start())..offset(token.end())))
                    .flatten();
                let (last, held) = match piece {
                    Some(piece) => {
                        let content = u32::try_from(piece.trim_end().len()).unwrap_or(u32::MAX);
                        let held = piece.split('\n').skip(1).filter(|line| !line.trim().is_empty()).count();

                        (lines.at(token.start() + content.saturating_sub(1)), held)
                    }
                    None => {
                        let last = lines.at(token.end().saturating_sub(1).max(token.start()));

                        (last, last - first)
                    }
                };

                starts.push(token.start());
=======
                let piece = (token.kind() == Kind::JSXText)
                    .then(|| text.get(offset(token.start())..offset(token.end())))
                    .flatten();
                let (last, held) = if let Some(piece) = piece {
                    let content = u32::try_from(piece.trim_end().len()).unwrap_or(u32::MAX);
                    let held = piece.split('\n').skip(1).filter(|line| !line.trim().is_empty()).count();

                    (lines.at(token.start() + content.saturating_sub(1)), held)
                } else {
                    let last = lines.at(token.end().saturating_sub(1).max(token.start()));

                    (last, last - first)
                };

                starts.push(token.start());
>>>>>>> replace
```

```rust edit path=src/functions.rs
<<<<<<< find
        .first()
        .and_then(Argument::as_expression)
        .and_then(literal)
        .map(|text| format!("\"{text}\""))
        .unwrap_or_default();

    chain(callee).map(|callee| format!("{callee}({first})"))
}
=======
        .first()
        .and_then(Argument::as_expression)
        .and_then(literal)
        .map_or_default(|text| format!("\"{text}\""));

    chain(callee).map(|callee| format!("{callee}({first})"))
}
>>>>>>> replace
```

```rust edit path=src/git.rs
<<<<<<< find
}

/// The stop for a git that cannot be started.
fn not_started(error: std::io::Error) -> Stop {
    let (oldest_major, oldest_minor) = OLDEST;
=======
}

/// The stop for a git that cannot be started.
#[expect(
    clippy::needless_pass_by_value,
    reason = "taken by value so that each call reads `map_err(not_started)`"
)]
fn not_started(error: std::io::Error) -> Stop {
    let (oldest_major, oldest_minor) = OLDEST;
>>>>>>> replace
```

```rust edit path=src/glob.rs
<<<<<<< find
                expression.push_str(match (at_start, at_end) {
                    // `**` alone matches every path.
                    (true, true) => ".*",
                    // `**/` at the start matches any number of whole folders, none included.
                    (true, false) => "(?:[^/]+/)*",
                    // `/**` at the end matches everything under the folder before it.
                    (false, true) => ".+",
                    // `/**/` in the middle matches any number of whole folders, none included.
                    (false, false) => "(?:[^/]+/)*",
                });

                // The slash after a `**` that is not at the end is part of what was written above.
=======
                expression.push_str(match (at_start, at_end) {
                    // `**` alone matches every path.
                    (true, true) => ".*",
                    // `**/` at the start, and `/**/` in the middle, match any number of whole folders, none
                    // included.
                    (_, false) => "(?:[^/]+/)*",
                    // `/**` at the end matches everything under the folder before it.
                    (false, true) => ".+",
                });

                // The slash after a `**` that is not at the end is part of what was written above.
>>>>>>> replace
```

```rust edit path=src/imports.rs
<<<<<<< find
#[derive(Debug, PartialEq, Eq)]
pub struct Name {
    /// The export of the target it names: the export's name, `default`, or `*` for the namespace.
    pub name: String,
    /// The binding it makes in the importing file, where it makes one.
    pub local: Option<String>,
=======
#[derive(Debug, PartialEq, Eq)]
pub struct Name {
    /// The export of the target it names: the export's name, `default`, or `*` for the namespace.
    #[expect(
        clippy::struct_field_names,
        reason = "a `Name` is a name an import brings in, and this is the export's own name, as spec USE-1 says"
    )]
    pub name: String,
    /// The binding it makes in the importing file, where it makes one.
    pub local: Option<String>,
>>>>>>> replace
<<<<<<< find
        .iter()
        .any(|ending| path.ends_with(ending));

    if path.ends_with(".tsx") {
        SourceType::tsx()
    } else if typescript {
        SourceType::ts().with_typescript_definition(declaration)
=======
        .iter()
        .any(|ending| path.ends_with(ending));

    #[expect(
        clippy::case_sensitive_file_extension_comparisons,
        reason = "the analyzer matches extensions by case on purpose, as TypeScript and the bundlers do"
    )]
    let tsx = path.ends_with(".tsx");

    if tsx {
        SourceType::tsx()
    } else if typescript {
        SourceType::ts().with_typescript_definition(declaration)
>>>>>>> replace
<<<<<<< find
    // The functions are found and scored in the same parse (complexity spec FN-3), and the statements
    // read (duplication spec COPY-5).
    let units = functions::units(&parsed.program, &semantic, &lines);
    let lists = lens
        .map(|lens| forms::lists(&parsed.program, &parsed.tokens, text, &lines, lens))
        .unwrap_or_default();

    Ok(Read {
        imports: finder.imports,
=======
    // The functions are found and scored in the same parse (complexity spec FN-3), and the statements
    // read (duplication spec COPY-5).
    let units = functions::units(&parsed.program, &semantic, &lines);
    let lists = lens.map_or_default(|lens| forms::lists(&parsed.program, &parsed.tokens, text, &lines, lens));

    Ok(Read {
        imports: finder.imports,
>>>>>>> replace
<<<<<<< find
                .any(|reference| !self.exporting(reference.node_id()))
        });

        match found.iter_mut().find(|export| export.name == name) {
            Some(export) => {
                export.is_type &= is_type;
                export.used_in_file |= used_in_file;
            }
            None => {
                let (line, column) = self.lines.place(span.start);

                found.push(Export {
                    name,
                    is_type,
                    line,
                    column,
                    used_in_file,
                });
            }
        }
    }
=======
                .any(|reference| !self.exporting(reference.node_id()))
        });

        if let Some(export) = found.iter_mut().find(|export| export.name == name) {
            export.is_type &= is_type;
            export.used_in_file |= used_in_file;
        } else {
            let (line, column) = self.lines.place(span.start);

            found.push(Export {
                name,
                is_type,
                line,
                column,
                used_in_file,
            });
        }
    }
>>>>>>> replace
<<<<<<< find
                    continue;
                }

                let used = if imported == EVERY {
                    member(nodes.parent_kind(node), node)
                } else {
                    Some(imported.clone())
                };

                if uses.iter().all(|earlier| earlier.name != used) {
                    uses.push(Used {
                        name: used,
                        line: self.lines.at(nodes.kind(node).span().start),
                    });
                }
=======
                    continue;
                }

                let used_name = if imported == EVERY {
                    member(nodes.parent_kind(node), node)
                } else {
                    Some(imported.clone())
                };

                if uses.iter().all(|earlier| earlier.name != used_name) {
                    uses.push(Used {
                        name: used_name,
                        line: self.lines.at(nodes.kind(node).span().start),
                    });
                }
>>>>>>> replace
```

```rust edit path=src/marks.rs
<<<<<<< find
fn globs(declaration: Option<&Value>) -> Vec<&str> {
    declaration
        .and_then(Value::as_array)
        .map(|globs| globs.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// Whether a path lies under the folder and the glob matches it relative to that folder.
=======
fn globs(declaration: Option<&Value>) -> Vec<&str> {
    declaration
        .and_then(Value::as_array)
        .map_or_default(|globs| globs.iter().filter_map(Value::as_str).collect())
}

/// Whether a path lies under the folder and the glob matches it relative to that folder.
>>>>>>> replace
```

```rust edit path=src/pages.rs
<<<<<<< find

/// Adds each identifier-shaped word of a text to the words given, with the line of its first place;
/// `first` is the line the text begins on. With `tags`, a word written with hyphens is also added in
/// camelCase and in PascalCase, as a template names a component by its tag (spec USE-4). This is a
/// scan and not a compiler: it finds more names than a compiler would, never fewer.
fn words(text: &str, first: usize, tags: bool, found: &mut BTreeMap<String, usize>) {
    let is_word = |each: char| each.is_alphanumeric() || each == '_' || each == '$';
=======

/// Adds each identifier-shaped word of a text to the words given, with the line of its first place;
/// `first` is the line the text begins on. With `tags`, a word written with hyphens is also added in
/// camelCase and in `PascalCase`, as a template names a component by its tag (spec USE-4). This is a
/// scan and not a compiler: it finds more names than a compiler would, never fewer.
fn words(text: &str, first: usize, tags: bool, found: &mut BTreeMap<String, usize>) {
    let is_word = |each: char| each.is_alphanumeric() || each == '_' || each == '$';
>>>>>>> replace
<<<<<<< find
            .unwrap_or(lines.len());
        let stop = lines.get(end).map_or(text.len(), |(at, _)| *at);

        match imports::read_statements(&text[start..stop]) {
            Ok(found) => imports.extend(found.into_iter().map(|import| moved(import, index))),
            Err(_) => {
                skipped.push(Skipped::Statement { line: index + 1 });

                // A statement that does not parse is text, so its words are the text's.
                for (offset, (_, line)) in lines[index..end].iter().enumerate() {
                    words(line, index + offset + 1, false, &mut named);
                }
            }
        }
=======
            .unwrap_or(lines.len());
        let stop = lines.get(end).map_or(text.len(), |(at, _)| *at);

        if let Ok(found) = imports::read_statements(&text[start..stop]) {
            imports.extend(found.into_iter().map(|import| moved(import, index)));
        } else {
            skipped.push(Skipped::Statement { line: index + 1 });

            // A statement that does not parse is text, so its words are the text's.
            for (offset, (_, line)) in lines[index..end].iter().enumerate() {
                words(line, index + offset + 1, false, &mut named);
            }
        }
>>>>>>> replace
<<<<<<< find
            at += 1;
        }

        let value = match bytes[at] {
            quote @ (b'"' | b'\'') => {
                let close = text[at + 1..].find(char::from(quote))? + at + 1;
                let value = &text[at + 1..close];

                at = close + 1;
                value
            }
            _ => {
                let begins = at;

                while bytes
                    .get(at)
                    .is_some_and(|byte| !byte.is_ascii_whitespace() && *byte != b'>')
                {
                    at += 1;
                }

                &text[begins..at]
            }
        };

        attributes.push((attribute, Some(value.to_owned())));
=======
            at += 1;
        }

        let value = if let quote @ (b'"' | b'\'') = bytes[at] {
            let close = text[at + 1..].find(char::from(quote))? + at + 1;
            let value = &text[at + 1..close];

            at = close + 1;
            value
        } else {
            let begins = at;

            while bytes
                .get(at)
                .is_some_and(|byte| !byte.is_ascii_whitespace() && *byte != b'>')
            {
                at += 1;
            }

            &text[begins..at]
        };

        attributes.push((attribute, Some(value.to_owned())));
>>>>>>> replace
```

```rust edit path=src/reading.rs
<<<<<<< find
/// RUN-4, steps 1 to 5; LIST-1).
pub fn start(hand_off_path: Option<&Path>) -> Result<Start, Stop> {
    let mut notices = Vec::new();
    let handed = match hand_off_path {
        Some(path) => {
            let handed = hand_off::read(path)?;

            declarations::check(&handed.stacks)?;

            if handed.truncated {
                notices.push(Notice::new(
                    "detection-cut-short",
                    None,
                    "yak's detection stopped at its limit of folders, so the folders the hand-off file lists \
                     are not the whole workspace."
                        .to_owned(),
                ));
            }

            Some(handed)
        }
        None => {
            notices.push(Notice::new(
                "no-hand-off-file",
                None,
                "No hand-off file was given, so the project is read from its own standard files, with no \
                 declarations."
                    .to_owned(),
            ));

            None
        }
    };

    // The root is the folder the hand-off file names, whatever folder the analyzer was started in, and
=======
/// RUN-4, steps 1 to 5; LIST-1).
pub fn start(hand_off_path: Option<&Path>) -> Result<Start, Stop> {
    let mut notices = Vec::new();
    let handed = if let Some(path) = hand_off_path {
        let handed = hand_off::read(path)?;

        declarations::check(&handed.stacks)?;

        if handed.truncated {
            notices.push(Notice::new(
                "detection-cut-short",
                None,
                "yak's detection stopped at its limit of folders, so the folders the hand-off file lists \
                 are not the whole workspace."
                    .to_owned(),
            ));
        }

        Some(handed)
    } else {
        notices.push(Notice::new(
            "no-hand-off-file",
            None,
            "No hand-off file was given, so the project is read from its own standard files, with no \
             declarations."
                .to_owned(),
        ));

        None
    };

    // The root is the folder the hand-off file names, whatever folder the analyzer was started in, and
>>>>>>> replace
<<<<<<< find
    let duplication = Settings::of(handed);
    let scripts = scripts::read(tree, files, &marks.data, duplication.lens(), &mut notices, stages)?;
    let resolver = stages.time("resolve", || Resolver::new(&listing, &packages, &configs));
    let resolved = stages.time("resolve", || resolver.resolve(tree.root(), &scripts))?;
    let mut entries = stages.time("entries", || {
        entries::find(
            &entries::Project {
=======
    let duplication = Settings::of(handed);
    let scripts = scripts::read(tree, files, &marks.data, duplication.lens(), &mut notices, stages)?;
    let resolver = stages.time("resolve", || Resolver::new(&listing, &packages, &configs));
    let resolutions = stages.time("resolve", || resolver.resolve(tree.root(), &scripts))?;
    let mut entries = stages.time("entries", || {
        entries::find(
            &entries::Project {
>>>>>>> replace
<<<<<<< find
                packages: &packages,
                configs: &configs,
                resolver: &resolver,
                resolved: &resolved,
                handed,
            },
            &mut notices,
=======
                packages: &packages,
                configs: &configs,
                resolver: &resolver,
                resolved: &resolutions,
                handed,
            },
            &mut notices,
>>>>>>> replace
<<<<<<< find
    // An unreported file is an entry point, made one once the faults are found (ignoring spec READ-2).
    entries.unreported(&marks);

    let uses = stages.time("uses", || uses::find(&scripts, &resolved, &entries));

    // git failing while the base was read stops the run (dead-code spec COMMIT-4).
    tree.failure()?;
=======
    // An unreported file is an entry point, made one once the faults are found (ignoring spec READ-2).
    entries.unreported(&marks);

    let uses = stages.time("uses", || uses::find(&scripts, &resolutions, &entries));

    // git failing while the base was read stops the run (dead-code spec COMMIT-4).
    tree.failure()?;
>>>>>>> replace
<<<<<<< find
        marks,
        packages,
        scripts,
        resolved,
        entries,
        uses,
        notices,
=======
        marks,
        packages,
        scripts,
        resolved: resolutions,
        entries,
        uses,
        notices,
>>>>>>> replace
```

```rust edit path=src/resolve.rs
<<<<<<< find
    /// Where one import leads, before git is asked about what led to no file (spec RES-2).
    fn one(&self, importing: &str, import: &Import) -> Result<(Found, Rule), Stop> {
        let specifier = written_path(&import.specifier);

        if import.form == Form::Src && importing.ends_with(".html") {
            return Ok((self.page(importing, specifier), Rule::Page));
        }
=======
    /// Where one import leads, before git is asked about what led to no file (spec RES-2).
    fn one(&self, importing: &str, import: &Import) -> Result<(Found, Rule), Stop> {
        let specifier = written_path(&import.specifier);
        #[expect(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "the analyzer matches extensions by case on purpose, as TypeScript and the bundlers do"
        )]
        let from_page = importing.ends_with(".html");

        if import.form == Form::Src && from_page {
            return Ok((self.page(importing, specifier), Rule::Page));
        }
>>>>>>> replace
<<<<<<< find

            match self.relative(target) {
                Found::Missing(missing) => asked.extend(missing),
                found => return found,
            }
        }
=======

            match self.relative(target) {
                Found::Missing(missing) => asked.extend(missing),
                found @ Found::Done(_) => return found,
            }
        }
>>>>>>> replace
<<<<<<< find
    fn relative(&self, path: &str) -> Found {
        let mut asked = match self.locate(path, true) {
            Found::Missing(asked) => asked,
            found => return found,
        };

        for candidate in self.sources(self.package_folder(path), path, false) {
=======
    fn relative(&self, path: &str) -> Found {
        let mut asked = match self.locate(path, true) {
            Found::Missing(asked) => asked,
            found @ Found::Done(_) => return found,
        };

        for candidate in self.sources(self.package_folder(path), path, false) {
>>>>>>> replace
<<<<<<< find
        {
            match found {
                Found::Missing(missing) => asked = missing,
                found => return found,
            }
        }
=======
        {
            match found {
                Found::Missing(missing) => asked = missing,
                found @ Found::Done(_) => return found,
            }
        }
>>>>>>> replace
```

```rust edit path=src/tsconfig.rs
<<<<<<< find
/// CFG-1, CFG-3, CFG-4). `packages` is there when the `package.json` files' fields hold their forms,
/// for an `extends` that names a workspace package. At the base, a config that would stop the run is
/// skipped with a notice instead, and governs nothing (dead-code spec COMMIT-4).
pub fn load(
    tree: &Tree,
    files: &[File],
=======
/// CFG-1, CFG-3, CFG-4). `packages` is there when the `package.json` files' fields hold their forms,
/// for an `extends` that names a workspace package. At the base, a config that would stop the run is
/// skipped with a notice instead, and governs nothing (dead-code spec COMMIT-4).
#[expect(
    clippy::too_many_lines,
    reason = "one pass over the configs in order, each step of spec CFG-1 to CFG-4 in turn; split, the steps would lose the state they share"
)]
pub fn load(
    tree: &Tree,
    files: &[File],
>>>>>>> replace
<<<<<<< find
    /// of two as long (spec RES-2, step 2).
    pub fn paths(&self, config: &TsConfig, specifier: &str) -> Option<Mapped> {
        let paths = config.compiler_options.paths.as_ref()?;
        let (key, star) = match paths.get_key_value(specifier).filter(|(key, _)| !key.contains('*')) {
            Some((key, _)) => (key.as_str(), None),
            None => {
                let mut best: Option<(&str, &str)> = None;

                for key in paths.keys() {
                    let Some((before, after)) = key.split_once('*') else {
                        continue;
                    };
                    let fits = !after.contains('*')
                        && specifier.len() >= before.len() + after.len()
                        && specifier.starts_with(before)
                        && specifier.ends_with(after);

                    if fits && best.is_none_or(|(_, chosen)| before.len() > chosen.len()) {
                        best = Some((key, before));
                    }
                }

                let (key, before) = best?;
                let after = &key[before.len() + 1..];

                (key, Some(&specifier[before.len()..specifier.len() - after.len()]))
            }
        };

        Some(Mapped {
=======
    /// of two as long (spec RES-2, step 2).
    pub fn paths(&self, config: &TsConfig, specifier: &str) -> Option<Mapped> {
        let paths = config.compiler_options.paths.as_ref()?;
        let (key, star) = if let Some((key, _)) = paths.get_key_value(specifier).filter(|(key, _)| !key.contains('*')) {
            (key.as_str(), None)
        } else {
            let mut best: Option<(&str, &str)> = None;

            for key in paths.keys() {
                let Some((before, after)) = key.split_once('*') else {
                    continue;
                };
                let fits = !after.contains('*')
                    && specifier.len() >= before.len() + after.len()
                    && specifier.starts_with(before)
                    && specifier.ends_with(after);

                if fits && best.is_none_or(|(_, chosen)| before.len() > chosen.len()) {
                    best = Some((key, before));
                }
            }

            let (key, before) = best?;
            let after = &key[before.len() + 1..];

            (key, Some(&specifier[before.len()..specifier.len() - after.len()]))
        };

        Some(Mapped {
>>>>>>> replace
<<<<<<< find

        let path = normalized(parent(config), text);
        // TypeScript adds `.json` to a target that is not there without it.
        let tried: Vec<String> = if path.ends_with(".json") {
            vec![path]
        } else {
=======

        let path = normalized(parent(config), text);
        // TypeScript adds `.json` to a target that is not there without it.
        #[expect(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "the analyzer matches extensions by case on purpose, as TypeScript and the bundlers do"
        )]
        let tried: Vec<String> = if path.ends_with(".json") {
            vec![path]
        } else {
>>>>>>> replace
<<<<<<< find
    fields
        .get("references")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|reference| reference.get("path")?.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// A file that is not TypeScript as TypeScript asks about it: a `.ts` file of the same name in the same
=======
    fields
        .get("references")
        .and_then(Value::as_array)
        .map_or_default(|list| {
            list.iter()
                .filter_map(|reference| reference.get("path")?.as_str().map(str::to_owned))
                .collect()
        })
}

/// A file that is not TypeScript as TypeScript asks about it: a `.ts` file of the same name in the same
>>>>>>> replace
```

```rust edit path=src/yaml.rs
<<<<<<< find
    /// of another kind, whose value is passed over.
    Map {
        entries: Vec<(String, Rc<Node>)>,
        key: Option<Option<String>>,
    },
}
=======
    /// of another kind, whose value is passed over.
    Map {
        entries: Vec<(String, Rc<Node>)>,
        #[expect(
            clippy::option_option,
            reason = "no key waiting, a key of another kind, and a text key are the three states the comment above names"
        )]
        key: Option<Option<String>>,
    },
}
>>>>>>> replace
```

- [ ] **Step 3: Run the checks**

```bash
cargo fmt --check
cargo clippy --release --bins --locked -- -D warnings
cargo clippy --bins --locked -- -D warnings
cargo test --release --locked 2>&1 | grep "^test result:"
```

Expected: rustfmt prints nothing; both clippy runs report no warning; every `test result:` line says `ok`
with `0 failed`, the same counts as on main.

- [ ] **Step 4: Commit**

```bash
git add -u -- src
git commit -m "refactor: settle the pedantic lints in the analyzer"
```

Expected: one commit with the fifteen `src/` files.

### Task 4: Settle the warnings in the tests

**Implements:** LINT-2, LINT-4

**Test:** `cargo clippy --release --all-targets --locked -- -D warnings && cargo test --release --locked`

**Files:**
- Modify: `tests/audit.test.rs`, `tests/cli.test.rs`, `tests/complexity.test.rs`,
  `tests/declarations.test.rs`, `tests/duplication.test.rs`, `tests/entries.test.rs`,
  `tests/hand-off.test.rs`, `tests/life.test.rs`, `tests/packages.test.rs`, `tests/support/project.rs`,
  `tests/unreported.rs`

**Interfaces:**
- Consumes: the `[lints]` table from Task 2, and the analyzer from Task 3.
- Produces: tests that build with no warning; no test's expectation changes.

- [ ] **Step 1: See the warnings**

```bash
cargo clippy --release --all-targets --locked -- -D warnings 2>&1 | grep -c "^error"
```

Expected: a count above 0, the warnings in `tests/`.

- [ ] **Step 2: Fix them**

```rust edit path=tests/audit.test.rs
<<<<<<< find
}

/// One stack named `typescript` that holds the declarations given, the pack's and the project's.
fn stack(pack: Value, project: Value) -> Value {
    json!([{ "name": "typescript", "interfaceVersion": 1, "pack": pack, "project": project }])
}
=======
}

/// One stack named `typescript` that holds the declarations given, the pack's and the project's.
#[expect(
    clippy::needless_pass_by_value,
    reason = "taken by value so that each test passes its `json!` declarations as they are"
)]
fn stack(pack: Value, project: Value) -> Value {
    json!([{ "name": "typescript", "interfaceVersion": 1, "pack": pack, "project": project }])
}
>>>>>>> replace
<<<<<<< find
        .filter(|result| result["ruleId"] == json!("circular-dependency"))
        .collect();
    let related = |result: &Value| -> Vec<(String, u64)> {
        result["relatedLocations"]
            .as_array()
            .map(|locations| {
                locations
                    .iter()
                    .map(|location| {
                        let place = &location["physicalLocation"];

                        (
                            place["artifactLocation"]["uri"].as_str().expect("a file").to_owned(),
                            place["region"]["startLine"].as_u64().expect("a line"),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default()
    };

    // One finding for each set, at the first import of its first file by path that loads another file
=======
        .filter(|result| result["ruleId"] == json!("circular-dependency"))
        .collect();
    let related = |result: &Value| -> Vec<(String, u64)> {
        result["relatedLocations"].as_array().map_or_default(|locations| {
            locations
                .iter()
                .map(|location| {
                    let place = &location["physicalLocation"];

                    (
                        place["artifactLocation"]["uri"].as_str().expect("a file").to_owned(),
                        place["region"]["startLine"].as_u64().expect("a line"),
                    )
                })
                .collect()
        })
    };

    // One finding for each set, at the first import of its first file by path that loads another file
>>>>>>> replace
<<<<<<< find
    let accepted = accepting(3);
    let stale = accepting(2);

    assert!(duplicates(&accepted).is_empty());
    assert!(!notifications(&accepted).contains(&("accepted-group-not-found", None)));
    assert_eq!(duplicates(&stale).len(), 1);
    assert!(notifications(&stale).contains(&("accepted-group-not-found", None)));
=======
    let accepted = accepting(3);
    let stale = accepting(2);

    assert_eq!(
        duplicates(&accepted),
        [] as [(std::vec::Vec<(&str, u64, u64)>, std::option::Option<&str>); 0]
    );
    assert!(!notifications(&accepted).contains(&("accepted-group-not-found", None)));
    assert_eq!(duplicates(&stale).len(), 1);
    assert!(notifications(&stale).contains(&("accepted-group-not-found", None)));
>>>>>>> replace
```

```rust edit path=tests/cli.test.rs
<<<<<<< find
        String::from_utf8_lossy(&output.stdout),
        format!("yak-analyzer {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert!(output.stderr.is_empty());
}

#[test]
=======
        String::from_utf8_lossy(&output.stdout),
        format!("yak-analyzer {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(output.stderr, [] as [u8; 0]);
}

#[test]
>>>>>>> replace
<<<<<<< find
         \"configEntries\",\"scriptCommands\",\"commandFiles\"],\"handOffFormats\":[1],\
         \"interfaceVersion\":1}\n"
    );
    assert!(output.stderr.is_empty());
}

#[test]
=======
         \"configEntries\",\"scriptCommands\",\"commandFiles\"],\"handOffFormats\":[1],\
         \"interfaceVersion\":1}\n"
    );
    assert_eq!(output.stderr, [] as [u8; 0]);
}

#[test]
>>>>>>> replace
<<<<<<< find
    let document: Value = serde_json::from_slice(&output.stdout).expect("graph prints JSON");

    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(document["handOff"], json!(false));
    assert_eq!(document["files"], json!([]));
    assert_eq!(document["packages"], json!([]));
=======
    let document: Value = serde_json::from_slice(&output.stdout).expect("graph prints JSON");

    assert!(output.status.success());
    assert_eq!(output.stderr, [] as [u8; 0]);
    assert_eq!(document["handOff"], json!(false));
    assert_eq!(document["files"], json!([]));
    assert_eq!(document["packages"], json!([]));
>>>>>>> replace
<<<<<<< find
    let notifications = &run["invocations"][0]["toolExecutionNotifications"];

    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(report["version"], json!("2.1.0"));
    assert_eq!(report["runs"].as_array().map(Vec::len), Some(1));
    assert_eq!(run["tool"]["driver"]["name"], json!("yak-analyzer"));
=======
    let notifications = &run["invocations"][0]["toolExecutionNotifications"];

    assert!(output.status.success());
    assert_eq!(output.stderr, [] as [u8; 0]);
    assert_eq!(report["version"], json!("2.1.0"));
    assert_eq!(report["runs"].as_array().map(Vec::len), Some(1));
    assert_eq!(run["tool"]["driver"]["name"], json!("yak-analyzer"));
>>>>>>> replace
<<<<<<< find
    let error = String::from_utf8_lossy(&output.stderr);

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert_eq!(error.lines().count(), 1);
    assert!(error.contains("complexity [--hand-off <file>] [--all], and duplication [--hand-off <file>] [--all]"));
}
=======
    let error = String::from_utf8_lossy(&output.stderr);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, [] as [u8; 0]);
    assert_eq!(error.lines().count(), 1);
    assert!(error.contains("complexity [--hand-off <file>] [--all], and duplication [--hand-off <file>] [--all]"));
}
>>>>>>> replace
```

```rust edit path=tests/complexity.test.rs
<<<<<<< find
        let line = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(2), "{options:?}");
        assert!(output.stdout.is_empty());
        assert!(line.contains("complexity [--hand-off <file>] [--all]"), "{line}");
    }
=======
        let line = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(2), "{options:?}");
        assert_eq!(output.stdout, [] as [u8; 0]);
        assert!(line.contains("complexity [--hand-off <file>] [--all]"), "{line}");
    }
>>>>>>> replace
<<<<<<< find
    project
        .write(
            "src/scores.ts",
            r#"export function plain() {}
export function nested(a, b) { if (a) { if (b) {} } }
export function chained(a, b) { if (a) {} else if (b) {} else {} }
export function elsewise(a, b) { if (a) {} else { if (b) {} } }
=======
    project
        .write(
            "src/scores.ts",
            r"export function plain() {}
export function nested(a, b) { if (a) { if (b) {} } }
export function chained(a, b) { if (a) {} else if (b) {} else {} }
export function elsewise(a, b) { if (a) {} else { if (b) {} } }
>>>>>>> replace
<<<<<<< find
export function builds(a) { return class { static { if (a) {} } }; }
export function defaults(a = b ?? 1) {}
class Top { static { if (x) {} } }
"#,
        )
        .commit();
=======
export function builds(a) { return class { static { if (a) {} } }; }
export function defaults(a = b ?? 1) {}
class Top { static { if (x) {} } }
",
        )
        .commit();
>>>>>>> replace
<<<<<<< find
    project
        .write(
            "src/card.tsx",
            r#"export function Card({ a, b, c, d, e, f }) {
  const [x] = useState(0);
  useEffect(() => {});
  return <div>{a && b && x}</div>;
}
export const Panel = memo(() => { useMemo(() => 1); return <i />; });
export function helper() { useState(0); return <b />; }
"#,
        )
        .commit();
=======
    project
        .write(
            "src/card.tsx",
            r"export function Card({ a, b, c, d, e, f }) {
  const [x] = useState(0);
  useEffect(() => {});
  return <div>{a && b && x}</div>;
}
export const Panel = memo(() => { useMemo(() => 1); return <i />; });
export function helper() { useState(0); return <b />; }
",
        )
        .commit();
>>>>>>> replace
<<<<<<< find
        )
        .write(
            "src/props.tsx",
            r#"export function Defaulted({ a, b, c, d, e } = {}) { return <i />; }
export function Nested({ a: { b, c, d, e, f } }) { return <i />; }
export function Rest({ a, b, c, d, ...rest }) { return <i />; }
export function Outer({ a, b, c, d, e }) { return () => <i />; }
export function fields(a) { return class { x = a ? 1 : 2; }; }
"#,
        )
        .commit();
=======
        )
        .write(
            "src/props.tsx",
            r"export function Defaulted({ a, b, c, d, e } = {}) { return <i />; }
export function Nested({ a: { b, c, d, e, f } }) { return <i />; }
export function Rest({ a, b, c, d, ...rest }) { return <i />; }
export function Outer({ a, b, c, d, e }) { return () => <i />; }
export function fields(a) { return class { x = a ? 1 : 2; }; }
",
        )
        .commit();
>>>>>>> replace
```

```rust edit path=tests/declarations.test.rs
<<<<<<< find
    let output = run(&["graph", "--hand-off", &written(&place, &handed)]);

    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(output.stderr.is_empty());
}

#[test]
=======
    let output = run(&["graph", "--hand-off", &written(&place, &handed)]);

    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(output.stderr, [] as [u8; 0]);
}

#[test]
>>>>>>> replace
```

```rust edit path=tests/duplication.test.rs
<<<<<<< find

/// Two functions whose bodies are the same: lines 2 to 6, and lines 9 to 15 with a blank line and a
/// comment among them.
const BODIES: &str = r#"export function first(items: number[]) {
  const total = items.length;
  if (total > 10) {
    return total * 2;
=======

/// Two functions whose bodies are the same: lines 2 to 6, and lines 9 to 15 with a blank line and a
/// comment among them.
const BODIES: &str = r"export function first(items: number[]) {
  const total = items.length;
  if (total > 10) {
    return total * 2;
>>>>>>> replace
<<<<<<< find
  }
  return total;
}
"#;

/// The document `duplication` prints for the checkout with the options given. The run must succeed and
/// write no line.
=======
  }
  return total;
}
";

/// The document `duplication` prints for the checkout with the options given. The run must succeed and
/// write no line.
>>>>>>> replace
<<<<<<< find
        let line = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(2), "{options:?}");
        assert!(output.stdout.is_empty());
        assert!(line.contains("duplication [--hand-off <file>] [--all]"), "{line}");
    }
}
=======
        let line = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(2), "{options:?}");
        assert_eq!(output.stdout, [] as [u8; 0]);
        assert!(line.contains("duplication [--hand-off <file>] [--all]"), "{line}");
    }
}
>>>>>>> replace
<<<<<<< find
    project
        .write(
            "src/grow.ts",
            r#"export function grow(first: number, second: number, third: number) {
  let total = 0;
  total += compute(first, second, third);
  total += compute(first, second, third);
  total += compute(first, second, third);
  return total;
}
"#,
        )
        .commit();
=======
    project
        .write(
            "src/grow.ts",
            r"export function grow(first: number, second: number, third: number) {
  let total = 0;
  total += compute(first, second, third);
  total += compute(first, second, third);
  total += compute(first, second, third);
  return total;
}
",
        )
        .commit();
>>>>>>> replace
<<<<<<< find
    project
        .write(
            "src/d.ts",
            r#"export function a() {
  step(one, two, three);
  finish(one, two, three);
}
=======
    project
        .write(
            "src/d.ts",
            r"export function a() {
  step(one, two, three);
  finish(one, two, three);
}
>>>>>>> replace
<<<<<<< find
  step(one, two, three);
  other(one, two, three);
}
"#,
        )
        .commit();
=======
  step(one, two, three);
  other(one, two, three);
}
",
        )
        .commit();
>>>>>>> replace
<<<<<<< find
    project
        .write(
            "src/count.ts",
            r#"export function first(items: number[], offset: number) {
  const total: number = items.length + offset;
}
export function second(items: number[], offset: number) {
=======
    project
        .write(
            "src/count.ts",
            r"export function first(items: number[], offset: number) {
  const total: number = items.length + offset;
}
export function second(items: number[], offset: number) {
>>>>>>> replace
<<<<<<< find
export function third(items: number[], offset: number) {
  const total: number = items.length + offset;
}
"#,
        )
        .write(
            "src/point.ts",
=======
export function third(items: number[], offset: number) {
  const total: number = items.length + offset;
}
",
        )
        .write(
            "src/point.ts",
>>>>>>> replace
<<<<<<< find
        )
        .write(
            "src/n.ts",
            r#"export function gamma(label: string) {
  const size = measure(label, 10);
  return describe(label, size * 10);
}
=======
        )
        .write(
            "src/n.ts",
            r"export function gamma(label: string) {
  const size = measure(label, 10);
  return describe(label, size * 10);
}
>>>>>>> replace
<<<<<<< find
  const size = measure(label, 20);
  return describe(label, size * 20);
}
"#,
        )
        .commit();
=======
  const size = measure(label, 20);
  return describe(label, size * 20);
}
",
        )
        .commit();
>>>>>>> replace
<<<<<<< find
    // Lines 2, 3, 4, 6 and 8 hold a token; the blank lines 5 and 7 inside the JSX text add none, as
    // they add nothing to what JSX renders (spec SIZE-1, SAME-1).
    assert_eq!(document["groups"][0]["lines"], json!(5));
    assert!(
        groups(&looking(
            &project,
            &json!({ "duplicationMinimum": 5, "duplicationMinimumLines": 6 })
        ))
        .is_empty()
    );
}
=======
    // Lines 2, 3, 4, 6 and 8 hold a token; the blank lines 5 and 7 inside the JSX text add none, as
    // they add nothing to what JSX renders (spec SIZE-1, SAME-1).
    assert_eq!(document["groups"][0]["lines"], json!(5));
    assert_eq!(
        groups(&looking(
            &project,
            &json!({ "duplicationMinimum": 5, "duplicationMinimumLines": 6 })
        )),
        [] as [std::vec::Vec<(&str, u64, u64)>; 0]
    );
}
>>>>>>> replace
```

```rust edit path=tests/entries.test.rs
<<<<<<< find
#[path = "support/project.rs"]
mod project;

use serde_json::{Value, json};

use project::{Project, notices, paths, printed, stopped};
=======
#[path = "support/project.rs"]
mod project;

use std::fmt::Write as _;

use serde_json::{Value, json};

use project::{Project, notices, paths, printed, stopped};
>>>>>>> replace
<<<<<<< find
}

/// One stack named `typescript` that holds the declarations given, the pack's and the project's.
fn stack(pack: Value, project: Value) -> Value {
    json!([{ "name": "typescript", "interfaceVersion": 1, "pack": pack, "project": project }])
}
=======
}

/// One stack named `typescript` that holds the declarations given, the pack's and the project's.
#[expect(
    clippy::needless_pass_by_value,
    reason = "taken by value so that each test passes its `json!` declarations as they are"
)]
fn stack(pack: Value, project: Value) -> Value {
    json!([{ "name": "typescript", "interfaceVersion": 1, "pack": pack, "project": project }])
}
>>>>>>> replace
<<<<<<< find
    let mut chain = String::new();

    for level in 0..500 {
        chain.push_str(&format!("{}k{level}: &a{level}\n", " ".repeat(level)));
    }

    chain.push_str(&format!("{}k500: [{}]\n", " ".repeat(500), ["x"; 98_000].join(", ")));

    project
        .write("package.json", r#"{ "name": "root" }"#)
=======
    let mut chain = String::new();

    for level in 0..500 {
        let _ = writeln!(chain, "{}k{level}: &a{level}", " ".repeat(level));
    }

    let _ = writeln!(chain, "{}k500: [{}]", " ".repeat(500), vec!["x"; 98_000].join(", "));

    project
        .write("package.json", r#"{ "name": "root" }"#)
>>>>>>> replace
```

```rust edit path=tests/hand-off.test.rs
<<<<<<< find
    let printed: Value = serde_json::from_slice(&output.stdout).expect("graph prints JSON");

    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    // The checkout is empty, so the two globs the hand-off file declares match nothing (spec KEY-5).
    let nothing = |key: &str, glob: &str, source: &str| {
        json!({
=======
    let printed: Value = serde_json::from_slice(&output.stdout).expect("graph prints JSON");

    assert!(output.status.success());
    assert_eq!(output.stderr, [] as [u8; 0]);
    // The checkout is empty, so the two globs the hand-off file declares match nothing (spec KEY-5).
    let nothing = |key: &str, glob: &str, source: &str| {
        json!({
>>>>>>> replace
```

```rust edit path=tests/life.test.rs
<<<<<<< find
/// The document a run printed, which must have succeeded and written no line.
fn printed(output: &Output) -> Value {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(output.stderr.is_empty());

    serde_json::from_slice(&output.stdout).expect("the binary prints JSON")
}
=======
/// The document a run printed, which must have succeeded and written no line.
fn printed(output: &Output) -> Value {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(output.stderr, [] as [u8; 0]);

    serde_json::from_slice(&output.stdout).expect("the binary prints JSON")
}
>>>>>>> replace
<<<<<<< find
    let ended = binary.wait_with_output().expect("the binary ends");

    assert!(!ended.status.success());
    assert!(ended.stdout.is_empty());

    // Within thirty seconds no git it started is still running, and nothing under the root, `.git`
    // included, has changed: no lock is left (dead-code spec LIFE-2).
=======
    let ended = binary.wait_with_output().expect("the binary ends");

    assert!(!ended.status.success());
    assert_eq!(ended.stdout, [] as [u8; 0]);

    // Within thirty seconds no git it started is still running, and nothing under the root, `.git`
    // included, has changed: no lock is left (dead-code spec LIFE-2).
>>>>>>> replace
```

```rust edit path=tests/packages.test.rs
<<<<<<< find
use project::{Project, notices, paths, printed, stopped};

/// One stack named `typescript` that holds the declarations given, the pack's and the project's.
fn stack(pack: Value, project: Value) -> Value {
    json!([{ "name": "typescript", "interfaceVersion": 1, "pack": pack, "project": project }])
}
=======
use project::{Project, notices, paths, printed, stopped};

/// One stack named `typescript` that holds the declarations given, the pack's and the project's.
#[expect(
    clippy::needless_pass_by_value,
    reason = "taken by value so that each test passes its `json!` declarations as they are"
)]
fn stack(pack: Value, project: Value) -> Value {
    json!([{ "name": "typescript", "interfaceVersion": 1, "pack": pack, "project": project }])
}
>>>>>>> replace
```

```rust edit path=tests/support/project.rs
<<<<<<< find

    /// Writes a hand-off file that names the folder given as the root, with the folders yak's detection
    /// looked in and the stacks given, and returns the file's path.
    pub fn hand_off(&self, root: &Path, folders: &[&str], stacks: Value) -> String {
        let folder = self.home.join("hand-off");
        let file = folder.join("hand-off.json");
=======

    /// Writes a hand-off file that names the folder given as the root, with the folders yak's detection
    /// looked in and the stacks given, and returns the file's path.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "taken by value so that each test passes its `json!` stacks as they are"
    )]
    pub fn hand_off(&self, root: &Path, folders: &[&str], stacks: Value) -> String {
        let folder = self.home.join("hand-off");
        let file = folder.join("hand-off.json");
>>>>>>> replace
<<<<<<< find
/// The document a successful run printed.
pub fn printed(output: &Output) -> Value {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(output.stderr.is_empty());

    serde_json::from_slice(&output.stdout).expect("the binary prints JSON")
}
=======
/// The document a successful run printed.
pub fn printed(output: &Output) -> Value {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(output.stderr, [] as [u8; 0]);

    serde_json::from_slice(&output.stdout).expect("the binary prints JSON")
}
>>>>>>> replace
```

```rust edit path=tests/unreported.rs
<<<<<<< find
use project::{Project, printed, stopped};

/// One stack named `typescript` whose project declares what is given.
fn stack(declared: Value) -> Value {
    json!([{ "name": "typescript", "interfaceVersion": 1, "pack": {}, "project": declared }])
}
=======
use project::{Project, printed, stopped};

/// One stack named `typescript` whose project declares what is given.
#[expect(
    clippy::needless_pass_by_value,
    reason = "taken by value so that each test passes its `json!` declarations as they are"
)]
fn stack(declared: Value) -> Value {
    json!([{ "name": "typescript", "interfaceVersion": 1, "pack": {}, "project": declared }])
}
>>>>>>> replace
<<<<<<< find

    // `spare` and the unused `docs/note.ts` are left out, and nothing is reported (ignoring spec
    // DEAD-1).
    assert!(found(&run).is_empty());
    // Two globs that match one file each count its finding; a glob that two stacks state is one notice;
    // a glob with no effect, or matching only a data file, says 0; a glob that matches nothing gives
    // its own notice instead (ignoring spec COUNT-1, COUNT-2, KEY-8).
=======

    // `spare` and the unused `docs/note.ts` are left out, and nothing is reported (ignoring spec
    // DEAD-1).
    assert_eq!(found(&run), [] as [(&str, &str, std::option::Option<u64>); 0]);
    // Two globs that match one file each count its finding; a glob that two stacks state is one notice;
    // a glob with no effect, or matching only a data file, says 0; a glob that matches nothing gives
    // its own notice instead (ignoring spec COUNT-1, COUNT-2, KEY-8).
>>>>>>> replace
<<<<<<< find
    );
    // The package `extra` holds only unreported files, so it gives no notice that its kinds are not
    // reported (ignoring spec READ-3).
    assert!(sentences(&run, "kinds-not-reported").is_empty());
}

#[test]
=======
    );
    // The package `extra` holds only unreported files, so it gives no notice that its kinds are not
    // reported (ignoring spec READ-3).
    assert_eq!(sentences(&run, "kinds-not-reported"), [] as [&str; 0]);
}

#[test]
>>>>>>> replace
<<<<<<< find
    for entry in [format!("{wide}/3"), format!("{wide}/2")] {
        let accepted = audit(&project, &with(vec![entry, format!("{narrow}/2")]));

        assert!(duplicates(&accepted).is_empty());
        assert!(sentences(&accepted, "accepted-group-not-found").is_empty());
        assert_eq!(
            sentences(&accepted, "findings-unreported"),
            [
=======
    for entry in [format!("{wide}/3"), format!("{wide}/2")] {
        let accepted = audit(&project, &with(vec![entry, format!("{narrow}/2")]));

        assert_eq!(duplicates(&accepted), [] as [std::vec::Vec<(&str, u64, u64)>; 0]);
        assert_eq!(sentences(&accepted, "accepted-group-not-found"), [] as [&str; 0]);
        assert_eq!(
            sentences(&accepted, "findings-unreported"),
            [
>>>>>>> replace
```

- [ ] **Step 3: Run the checks**

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --release --locked 2>&1 | grep "^test result:"
```

Expected: rustfmt prints nothing; both clippy runs report no warning; every `test result:` line says `ok`
with `0 failed`, the same counts as on main.

- [ ] **Step 4: Commit**

```bash
git add -u -- tests
git commit -m "test: settle the pedantic lints in the tests"
```

Expected: one commit with the eleven `tests/` files.

### Task 5: Tell contributors how lints, formatting and blame work

**Implements:** DOC-1, DOC-2, LINT-5

**Test:** `node --test scripts/contributing.test.mjs`

**Files:**
- Modify: `scripts/contributing.test.mjs`
- Modify: `CONTRIBUTING.md`

**Interfaces:**
- Consumes: `.git-blame-ignore-revs` from Task 1, the `[lints]` table from Task 2.
- Produces: two sections of `CONTRIBUTING.md` under "The gates".

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
test("the gates it names run the scripts' tests as well as the launcher's (spec GATE-2)", () => {
=======
test('the guide says how lints, formatting and blame work (lints spec DOC-1, DOC-2, LINT-5)', () => {
  for (const said of [
    "turns on clippy's pedantic group",
    '`#[expect(clippy::<lint>, reason = "<why>")]`',
    'never with an `allow` for the whole crate',
    'fixes them in that same pull request',
    'git config blame.ignoreRevsFile .git-blame-ignore-revs',
    '`git rebase -X theirs F --exec "cargo fmt && git commit -a --amend --no-edit --allow-empty"`',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test("the gates it names run the scripts' tests as well as the launcher's (spec GATE-2)", () => {
>>>>>>> replace
```

```bash
node --test scripts/contributing.test.mjs
```

Expected: the new test fails on its first phrase; the others pass.

- [ ] **Step 2: Write the notes**

````markdown edit path=CONTRIBUTING.md
<<<<<<< find
`check-floor.mjs` fails when the binary asks for a newer system than the Node yak needs: glibc
2.28 on Linux, macOS 11.0, and no separately installed C runtime on Windows.
=======
`check-floor.mjs` fails when the binary asks for a newer system than the Node yak needs: glibc
2.28 on Linux, macOS 11.0, and no separately installed C runtime on Windows.

### Lints

`Cargo.toml` turns on clippy's pedantic group and the compiler's `missing_docs`, both at `warn`,
and the lint gate's `-D warnings` fails on every warning. A warning is fixed. Where the fix would
read worse than the code it replaces, the lint is silenced on the smallest item that covers it,
with `#[expect(clippy::<lint>, reason = "<why>")]`, never with an `allow` for the whole crate. An
expectation that stops firing is a warning of its own, so none is left behind. A lint that fires on
only some targets, in code every target builds, is silenced with
`#[cfg_attr(<those targets>, expect(...))]`.

A Rust update that brings new pedantic lints, such as Dependabot's `rust-toolchain` pull request,
fails the lint gate until it fixes them in that same pull request.

### Formatting and blame

`rustfmt.toml` sets the edition and a width of 120 columns. `.git-blame-ignore-revs` lists the
commits that only reformatted the code. GitHub's blame view skips them by itself; for a local
`git blame` to skip them too, run this once in the checkout:

```bash
git config blame.ignoreRevsFile .git-blame-ignore-revs
```

A branch begun before a reformat is rebased in three steps, not merged by hand. With `F` the
formatting commit's hash, as `.git-blame-ignore-revs` lists it:

1. `git rebase F^`, onto the commit just before the reformat, settling conflicts as usual;
2. `git rebase -X theirs F --exec "cargo fmt && git commit -a --amend --no-edit --allow-empty"`:
   each conflicting hunk keeps the branch's own side, and every replayed commit is formatted as it
   lands;
3. `git rebase main`, settling conflicts as usual.

Step 2 stops, to be settled by hand, on a conflict `-X theirs` cannot settle (a file deleted or
renamed on one side) and on a commit `cargo fmt` cannot parse; after settling it, run `cargo fmt`,
`git add` and `git rebase --continue`.
>>>>>>> replace
````

- [ ] **Step 3: Run it and see it pass**

```bash
node --test scripts/contributing.test.mjs
```

Expected: every test passes.

- [ ] **Step 4: Commit**

```bash
git add scripts/contributing.test.mjs CONTRIBUTING.md
git commit -m "docs: say how lints, formatting and blame work here"
```

Expected: one commit with the two files.
