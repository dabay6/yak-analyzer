# C# reader: type a value from an unseen generic call's type argument

**Status:** draft.

**Work item:** `2026-12-05-csharp-var-from-generic-call`. It answers no issue. It was found on
2026-12-05 by comparing yak-analyzer with codegraph, another code-graph tool, on the same C# code:
codegraph links the call below and yak-analyzer does not.

**Amends:** `docs/specs/2026-11-30-yak-graph-first-slice-design.md` (**the first slice** below): its
FACT-1 references (a member used on a value whose type is guessed, GUESS-3) and FACT-8 (a value whose
type is guessed now has one, GUESS-4).

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md`
in the yakshaver repository, through the first slice, which set aside the design spec's non-goal
against languages beyond TypeScript and JavaScript. This item covers no design-spec requirement of its
own: it corrects how the C# reader carries out the first slice's FACT-1 and FACT-8.

The requirement IDs are this spec's own. A reference to another spec's ID names that spec; an ID with
no spec named, such as FACT-8 or CS-1, is the first slice's.

How to read the marks: **owner** marks what the owner decided in this item's brainstorm, which is on
the work item's record (`yak work brainstorm-show --item 2026-12-05-csharp-var-from-generic-call`).
**Session's call** marks a choice the Claude session that wrote this spec made, which the owner rules
on by approving this spec. **The builder** is whoever plans and carries out this spec. **The idea
review** and **the spec review** are the brainstorm's two rounds of fresh readers: three on the idea
before this spec was written (the **idea readers**), then four stages on this spec. Their findings
are on the same record.

## Intent

The C# reader (`readers/dotnet/CSharp`) reads C# with Roslyn, the C# compiler's library. It builds
each project's compilation from the project's own `.cs` files and the assemblies of the .NET runtime
the reader runs on, and nothing else (CS-1): no NuGet package is ever loaded. Where the compiler can
work out what a name means, the reader reports a reference **resolved**, with the symbol's full name;
where it cannot, the reference is **unresolved**, reported by the name as written (FACT-3).

This code is common wherever .NET's dependency injection is used:

```csharp
public async Task<Item> Get(IServiceProvider services, int id)
{
    var repository = services.GetRequiredService<IRepository>();
    return await repository.GetAsync(id);
}
```

`GetRequiredService<T>` is an extension method from the `Microsoft.Extensions.DependencyInjection`
package, so the compiler cannot find it, and the call's result has no type (Roslyn's error type).
The `var` local takes that type, and the reader drops `repository.GetAsync(id)` altogether: it gives
no reference for a member used on a value whose type is not resolved (`Named` in
`readers/dotnet/CSharp/FileReader.cs`). So yak-graph (the analyzer's graph of what code uses
what, across projects and languages, built from the readers' facts by the first slice) does not
know that `Get` calls
`IRepository.GetAsync`, and a change to `IRepository.GetAsync` does not show `Get` as affected. The
same member used through a constructor-injected field, `private readonly IRepository repository;`,
is found, because the field's type is written in the code.

The owner: "anytime code like this exists, `var x = GetRequiredService<T>()` isn't linked to the
member it calls. It's a miss that needs to be corrected."

The fix: when the reader cannot see the method a call calls, and the call gives exactly one type
argument, which is a type declared in the analyzed code, the call's result is taken to be of that
type. This is a **guess**: the reader cannot know what an unseen method returns. It is chosen
because the methods that look like this (`GetRequiredService<T>`, `GetService<T>`, `Resolve<T>`, a
project's own service locator) almost always return `T`, and because the limits below keep a wrong
guess from adding much.

**Terms:**

- **An unseen method:** for a call `x.M<T>(...)` or `M<T>(...)`, Roslyn finds no method named `M`
  that takes one type parameter: its symbol information has no symbol, and no candidate symbol that
  is a method with exactly one type parameter. A candidate of another arity does not count: on
  `IServiceProvider`, a runtime interface, Roslyn offers the non-generic `GetService(Type)` as a
  wrong-arity candidate for `GetService<IRepository>()`, which is still unseen. The guess replaces
  only Roslyn's error type: when Roslyn gives an unseen call's result a real type, such as `object`
  from a wrong-arity candidate, that type is kept and there is no guess (session's call, from the
  spec review: replacing a type the compiler binds against could change references to its members
  reported today). So `GetService<T>` on `IServiceProvider` is covered only if Roslyn gives it the
  error type; the builder finds out which, and GTEST-1 holds the answer either way. How the reader names the unseen call itself does not change: if it reports
  `GetService` resolved to the wrong-arity candidate today, as its overload handling may, it still
  does. A call to a generic method of the analyzed code, or of the .NET runtime, with one type
  parameter is never unseen, even when the compiler cannot choose between its overloads or its
  return type is unresolved.
- **A guessable call:** a call to an unseen method, written with exactly one type argument
  (`M<IRepository>()`), where that type argument resolves to a type declared in the analyzed code: in
  the project's own files, or in a C# project it references (CS-5): a class, interface, struct,
  record or enum, generic or not. A type argument that is a type parameter (`M<T>()` inside a generic
  method), a type from the runtime, a type not resolved (from a package), or a type built from one of
  the analyzed code's types (an array `Item[]`, a nullable struct `Item?`, a tuple) makes the call
  not guessable (session's call: these are rare as service types, and each would need its own
  lookup).
- **The guessed type:** the type argument of a guessable call, as declared, with its own type
  arguments if it has any (`IRepository<Order>`). Whether the call is guessable is decided by the
  type argument's own type alone: `IRepository<ExternalDto>`, with `ExternalDto` from a package, is
  guessable, and its members are found on `IRepository<T>` as declared (session's call).

## Goals, non-goals and anti-goals

**Goals:**

- `repository.GetAsync(id)` in the code above gives the same reference to `IRepository.GetAsync`
  that the same call through a constructor-injected field gives (owner).
- The same holds for every way the code commonly writes it: the chained call with no local, the `?.`
  form, and a `var` local later reassigned (GUESS-2).
- The value's guessed type is the same everywhere the reader asks for a value's type, so a member
  used on it and the value given to a call agree (GUESS-4). Session's call, from the idea review.

**Non-goals:**

- Any call into a package's own types. `GetRequiredService<ILogger<Foo>>().LogInformation(...)`
  stays unlinked, as today: mapping the analyzed code alongside someone else's code is not a goal
  (owner).
- `await` on a generic call (`var x = await factory.CreateAsync<IRepository>();`), calls with two or
  more type arguments, and the `GetRequiredService(typeof(IRepository))` form (owner, on the
  session's proposal); and extension methods called on the guessed type (session's call:
  Alternatives, speculative binding).
- Typing what a guessed member returns. In `var item = await repository.GetAsync(id);
  item.Process();`, the compiler still sees `repository.GetAsync` as unresolved, so `item` has no
  type and `item.Process()` stays unlinked, as today. Carrying types onward through a guessed member
  is a second step with its own risks; it is left for a later item if the owner wants it (session's
  call).
- Marking a guessed reference as guessed. The reader protocol's shape does not change (session's
  call; Alternatives).
- Loading NuGet packages, or a list of known dependency-injection methods.

**Anti-goals,** failures even if it technically works:

- A guess that overrides a type the compiler knows. A method the reader can see keeps its real
  return type, whatever it is.
- A guess that adds references into types outside the analyzed code, such as `Foo.AddScoped` from
  `services.AddSingleton<Foo>().AddScoped<Bar>()` when `Foo` is a package's type (owner).
- Any reference that is reported today disappearing, or changing in any way but the one GUESS-5
  names: a call on a guessed value, named by the same written name, becomes resolved. Session's
  call, from the spec review: the brainstorm's "nothing that links today changes" is kept for every
  other fact.

## Requirements

The prefixes GUESS and GTEST are used by no other spec in `docs/specs/`, so a code comment may cite
these IDs without naming this spec.

### The guess

- **GUESS-1** A guessable call's result is taken to be of the guessed type, as Terms defines them. A
  call that is not guessable is read as today. Owner: any unseen method, not a list of known
  methods; and only a type declared in the analyzed code.
- **GUESS-2** A value has the guessed type when it is:
  - (a) a guessable call itself, wherever its value is used: as the receiver of a member
    (`services.GetRequiredService<IRepository>().GetAsync(id)`) or as an argument
    (`bus.Send(services.GetRequiredService<GetItem>())`);
  - (b) a `var` local whose initializer is a guessable call, with any parentheses or `!` around
    the call, which the reader sees through elsewhere. A later assignment to the local does
    not change this, since in C# a `var` local's type is its initializer's (session's call, from the
    idea review: the brainstorm first left reassigned locals out, with no reason the language
    backs);
  - (c) a `var` local whose initializer is another such `var` local, followed through a chain of
    locals as FACT-8 already follows them, to the same depth limit the reader uses there.

  A local declared with a written type (`IRepository repository = ...`) already has its type and is
  not changed.
- **GUESS-3** A member used on a value of the guessed type, by `.` or by `?.`, is a reference
  (FACT-1) to that member, resolved, with its full name, exactly as the same member used on a field
  of the guessed type is reported. The member is looked up by its name on the guessed type as the
  compiler's own name lookup does (Roslyn's `SemanticModel.LookupSymbols`, with the guessed type as
  the container): its base types and, for an interface, the interfaces it extends, are searched,
  and an override or a member that hides a base member stands for it: a member the lookup returns
  whose override or hiding member it also returns is dropped, so a class that overrides `GetAsync`
  gives its own `GetAsync`, whether or not the lookup already left the base member out. Overloads
  declared in one type are one symbol, as the reader already treats them, since they share a full
  name. When what is left has no member, or members of more than one full name (one name declared
  in two interfaces an interface extends, or overloads split between a type and its base), there is
  no reference. Session's call: this gives what the compiler binds for the same call on a field of
  the guessed type in every case but the last, overloads split across a hierarchy, where the field
  case gives a reference and this gives none; the reader would need overload resolution to choose,
  and the gap only loses a link, never adds a wrong one.

  When that member is called, the call is named by it everywhere the reader names a call: as the
  call a value or a string is given to (FACT-1, FACT-8) and as another call's receiver (FACT-1), the
  call is that member, resolved, as it is for a call on a field of the guessed type. Session's call,
  from the spec review: otherwise one call is resolved in one fact and unresolved in the next.
- **GUESS-4** The guessed type is also a value's type for FACT-8: a value given to a call
  (`bus.Send(repository)`, `bus.Send(services.GetRequiredService<GetItem>())`) gives FACT-8's
  reference to the guessed type, where today it gives none. This amends FACT-8's "a value with no
  written type gives no reference" for these values only. Session's call: one definition of a
  value's type keeps the two facts from disagreeing about the same value.
- **GUESS-5** Nothing the reader reports today disappears, and only one thing changes: a call made
  on a value of the guessed type, which today is named unresolved, by the name written (as the call
  a value or string is given to, or as a receiver), is named resolved by GUESS-3's second paragraph.
  Its written name stays the same, so a rule that names the call without a namespace matches it as
  before. A rule that names it with one (`IRepository.Save`) matches a resolved call by its full
  name (`names` in `src/linking/names.rs`), so such a rule may now match a call it did not, exactly
  as it already matches the same call on a field. Otherwise the guess only adds the references GUESS-3 and GUESS-4 describe, where today there is
  none.

### Documentation

- **GUESS-6** The guess is described where a reader of the code and of the reader's facts would look:
  the doc comment of the code that makes it, and a short new paragraph in the C# reader's README
  (`readers/dotnet/CSharp/README.md`, the package's page, which today says what the reader reads and
  reports but not how it types values). Each says that the type is a guess and what limits it.

### Proof

Each test sits in `readers/dotnet/Tests/CSharpReaderTests.cs` and follows its tests: a made-up
project read with `CSharpReader`, its facts compared whole with `Project.Expect`.

- **GTEST-1** The motivating code, with `IRepository` declared in the project, gives a reference
  from the method to `IRepository.GetAsync`, resolved, and the same code with a constructor-injected
  field in place of the local gives the same reference. `services.GetService<IRepository>()` on
  `IServiceProvider`, the wrong-arity case of Terms, gives that reference if Roslyn gives the call
  the error type, and today's facts if it gives a real type; the test holds whichever the builder
  finds. The test fails on main today.
- **GTEST-2** GUESS-2's other forms each give that reference: the chained call (a), `repository?.GetAsync(id)`,
  a reassigned `var` local (b), and a local initialized from another (c); and a member the interface
  inherits from an interface it extends, and a guessed class that overrides a base class's member,
  which gives its own member (GUESS-3).
- **GTEST-3** Each case that must give no guess gives today's facts: a type argument from a package
  (`GetRequiredService<ILogger<Foo>>()`); a type argument that is a type parameter; a call with two
  type arguments; a method of the project with the same shape, `T Get<T>()`, which keeps the type
  the compiler infers; and a seen method whose return type is not its type argument, such as a
  project method `IQueryable<T> Query<T>()`, whose members are not looked up on `T`; a type
  argument that is an array of a project type; and, on a guessed value, a member name the guessed
  type does not have, and one name declared in two interfaces the guessed interface extends, which
  give no reference (GUESS-3).
- **GTEST-4** `bus.Send(repository)`, with `repository` from GUESS-2 (b), gives FACT-8's reference to
  `IRepository` with the call `Send` and position 0 (GUESS-4), and so does
  `bus.Send(services.GetRequiredService<GetItem>())` to `GetItem` (GUESS-2 (a)). And
  `repository.Save(item)` and `repository.Query("sql")`, with `item` of a project type, report their
  call resolved, with the written name `Save` or `Query` and the full name of `IRepository`'s member,
  in the argument's reference and the string use, as on a field (GUESS-3's second paragraph); and
  `repository.Query("a").Run("b")` names `Query`, resolved the same way, as the receiver of `Run`'s
  string use. `bus.Send(services.GetService<GetItem>())` on `IServiceProvider` gives the reference
  to `GetItem` too when GTEST-1 finds the wrong-arity call has the error type, and today's facts
  otherwise (Terms).
- **GTEST-5** The reader's whole existing test suite passes unchanged, with no expected output
  edited (GUESS-5).

## Alternatives considered

- **Recognize only a fixed list of known dependency-injection methods** (`GetRequiredService`,
  `GetService`, and the like). Every link it made would be right. Rejected (owner): it keeps missing
  `Resolve<T>` from other containers, a project's own service locator, and every method nobody
  added to the list, so the same miss comes back.
- **Guess for any unseen generic call, whatever its type argument.** Catches calls typed with a
  package's types too. Rejected (owner): a wrong guess then adds wrong references into types outside
  the code, such as `Foo.AddScoped` or `Order.Where` from `db.Query<Order>()`, which returns a query
  and not an `Order`, all three idea readers raised it, and linking the analyzed code alongside a
  package's is not a goal.
- **Load the project's NuGet packages,** so `GetRequiredService<T>` resolves and the compiler types
  the local itself. Rejected (session's call): CS-1 makes the reader source-only on purpose (owner,
  first slice), and the design spec's AN-5 asks for the same results whether or not dependencies are
  installed, which a yak worktree never has.
- **Mark a guessed reference** with a new field in the reader protocol. Lets a user tell a guess
  from a binding. Rejected (session's call): it changes the protocol every reader and the analyzer
  share, for a guess whose limits (GUESS-1) already keep it to types of the analyzed code, and
  nothing downstream would read the mark today.
- **Bind speculatively** with Roslyn's `GetSpeculativeSymbolInfo`, rewriting the receiver as the
  guessed type. Would find extension methods too. Rejected (session's call): it is a second binding
  pass with its own edge cases, for extension methods on a service interface, which are rare and a
  non-goal.

## Risks

- **A wrong guess links a wrong member.** An unseen method that takes a type argument of the
  analyzed code and returns something else, such as a package's `Query<Order>()` returning a query,
  gives a reference to `Order.Where` only if `Order`, a type of the analyzed code, has its own member
  named `Where`. Otherwise the lookup finds nothing (GUESS-3) and there is no reference, as today.
  Handling: accepted by the owner as the price of catching every service locator; the limit to types
  of the analyzed code (GUESS-1) and the lookup by name keep it rare, and GTEST-3 holds the cases
  that must not guess.
- **A wrong guess adds a wrong FACT-8 reference.** GUESS-4 has no member lookup to filter it: a
  guessable call passed straight to a call, such as `bus.Send(db.Query<Order>())` with `Query` from
  a package and `Order` declared in the code, gives a reference to `Order` with the call `Send`,
  where the value is really a query. Under the first slice's RULE-4, a send of `Order` could then
  link the method to `Order`'s handler, and IMP-1 make the method depend on `Order`. Handling: this
  needs an unseen generic method that returns something other than its type argument, called with a
  type of the analyzed code, whose result is passed, unawaited and unchanged, to another call;
  sending such a value is rare, since a query or a task is not a message. Session's call to accept
  it, so a value's type stays one definition (GUESS-4); dropping GUESS-4 instead would remove this
  risk and leave `bus.Send(repository)` and `repository.GetAsync()` disagreeing about the same
  value. The owner rules on it by approving this spec.
- **This is a guess where the reader elsewhere does not guess.** CS-3 does not pick a namespace for
  an unresolved symbol, citing the design spec's AN-7 ("it does not guess through what it cannot
  read"). AN-7 itself is about files the analyzer cannot read, and stops the run for them, so this
  spec goes against no requirement's text, but it does go against the reader's habit. Handling: the
  owner chose the guess knowing it is one; GUESS-6 writes it down where a reader of the code or the
  facts would look.
- **Whether a call is unseen depends on the runtime the reader runs on.** The reader's references
  are its process's trusted platform assemblies (CS-1). In production that is the .NET runtime and
  the reader's own dependencies (Roslyn and the reader protocol library), none of which holds
  `Microsoft.Extensions.DependencyInjection`; a future dependency of the reader could change that.
  The test host may load more
  assemblies, so `GetRequiredService` could bind in a test and the test pass for the wrong reason.
  Handling: GTEST-1's motivating test keeps the code as users write it, and the builder checks that
  `GetRequiredService` is unseen in the test host (as a case of GTEST-1, or by reading the test
  host's assemblies); if it is not, the test's receiver is a type the project does not declare, on
  which no extension method can bind.
- **Speed.** The guess runs only for a call that does not bind and has one type argument, and only
  when its value is used; it looks up one name. Every member used on a value whose type is not
  resolved now also checks whether that value has a guessed type, which is a look at the value's
  syntax and, for a local, its declaration. No measurable cost is expected, and none is measured
  (session's call).
- **Data, security and hosts.** The reader still only reads source, writes nothing and uses no
  network. Nothing here differs by machine beyond the runtime risk above.

## Left to the builder

- Where the guess lives in `FileReader.cs` and its name: one helper that gives a value's type, used
  by `Named`/`Use`/`Target` and `Called` for GUESS-3 and by `ValueType`/`WrittenType` for GUESS-4,
  or an equivalent that keeps one definition. The existing helpers `Unwrapped` (parentheses and `!`)
  and `Deepest` (the depth limit) already do what GUESS-2 asks of them. `Bound` treats overloads as
  one symbol for a syntax node; GUESS-3's lookup result, a list of symbols, needs the same rule
  (one full name, or none) applied to it, which `Bound`'s candidate check can share.
- The details of the `LookupSymbols` call GUESS-3 names (the position it is asked at, and how its
  result is filtered to members), as long as it gives the result GUESS-3 states.
- The tests' names and made-up code, and whether GTEST-2 and GTEST-3's cases are one test each or
  several, in the style of `CSharpReaderTests.cs`.
- The wording of GUESS-6's doc comment and README line.
