# xsd-parser-xpath

`XPath` parser, compiler and reference evaluator for `xsd-parser`.

An expression goes through three steps: `Expr::parse` builds a syntax tree, `Program::compile` resolves names against a `StaticContext` and lowers the tree into an owned program, and `Program::evaluate` runs the program against any tree whose nodes implement `XNode` in a `DynamicContext`. The crate exists to run Schematron assertions as a reference, it is not a general purpose `XPath` engine.

## Supported subset

The evaluator implements `XPath` 2.0 semantics for `xs:string`, `xs:boolean`, `xs:integer`, `xs:decimal`, `xs:double`, `xs:float`, `xs:anyURI`, `xs:QName`, `xs:hexBinary`, `xs:base64Binary`, the dates, times and durations (`xs:dateTime`, `xs:date`, `xs:time`, the `xs:g*` types, `xs:duration`, `xs:yearMonthDuration`, `xs:dayTimeDuration`), every type derived from them (`xs:int`, `xs:token`, `xs:dateTimeStamp`, ...) and `xs:untypedAtomic` (the type of every node value), with path expressions, predicates, general and value comparisons, arithmetic, `for`, `some` and `every`, `if`, `to` ranges, set operators, the string concatenation operator `||` (the same as `concat`), the simple map operator `!` (the focus of the right operand is the item of the left one, the results are neither sorted nor deduplicated) and a library of the common string, numeric, boolean, node and sequence functions. The processor is not schema-aware: nothing is typed by a schema, node values stay untyped and need an explicit `xs:decimal(..)` or similar.

Comments `(: ... :)` nest and are skipped wherever whitespace may separate two tokens, also around the whole expression; inside a string literal, a name or a number they are no comments, and one that is not closed is a `ParseError` at its start.

The parser does not know the `XPath` 3.1 constructs for maps, arrays, lookups, function items, the arrow operator and partial application: such an expression is a `ParseError`. The compiler rejects the remaining constructs it cannot evaluate (for example `schema-element` tests, the namespace axis) with `CompileError::Unsupported`, and unknown functions with `CompileError::UnknownFunction`. Functions that are not built in, such as `document()`, are provided by the host through a `FunctionResolver`. The same resolver is handed to the `StaticContext` as `FunctionSignatures`, so the compiler knows which calls exist.

Built-in functions take precedence over host functions: a host `FunctionResolver` can add any function that is not built in, but it cannot override a built-in, the regex functions included. The streaming analysis relies on knowing what a built-in does.

User functions, as `xsl:function` declares them, come from a `FunctionLibrary` that is compiled once and handed to the `StaticContext`. A call evaluates its arguments in the scope of the caller, converts them to the declared parameter types and runs the body in a frame of its own, which sees the parameters, the function variables and the global variables of the `DynamicContext`, nothing else. The body has no focus: `.`, a relative step or `/` in it is a `CompileError::Unsupported`. A function may call itself and other functions; an evaluation that nests deeper than `MAX_EVAL_DEPTH` expressions, the calls below the program included, fails with `FOER0000`.

The regex functions `matches` (2-3 arguments), `replace` (3-4) and `tokenize` (2-3) are built in, on top of the `regex` crate. The flags are `s`, `m`, `i`, `x` and `q` (the pattern is literal text, only `i` still applies); an unknown flag fails with `FORX0001`. `.` (outside a class) matches everything but `\n` and `\r` unless `s` is set, `\s`, `\S`, `\w` and `\W` have their `XPath` meaning, and `#` and whitespace inside a character class are literal under `x`, and only the characters tab, line feed, carriage return and space are ignored outside a class. Only the `XPath` escapes are accepted (`\n`, `\r`, `\t`, `\d`, `\D`, `\s`, `\S`, `\w`, `\W`, `\p{..}` and `\P{..}` with a general category such as `Lu` or `L`, and a backslash before one of `\ | . - ^ ? * + { } ( ) [ ] $`), as is the group syntax `(?:...)`; anything else the crate would accept on top of that, such as `\b`, `\A`, `\x41` or `(?i)`, is rejected like the constructs it cannot express the `XPath` way, with `FORX0002`: character class subtraction, back-references, `\i`, `\c`, `\I`, `\C`, `\p{Is...}` and `\P{Is...}`, any other `\p{..}` name such as `l` or `Greek`, an unterminated `\p{`, and inside a class an unescaped `[` or `--` (`&&` and `~~` are literal characters there). An empty sequence as the pattern, the flags or the replacement is a type error (`XPTY0004`). A range ending in `-` such as `[+--]` is rejected too, write `[+\-]`. `replace` and `tokenize` reject a pattern that matches the empty string with `FORX0003`, `replace` rejects an invalid replacement with `FORX0004`. A literal pattern (with literal flags) is compiled together with the program, so a broken one is a `CompileError::InvalidRegex`; any other pattern is compiled on every evaluation, without a cache, and fails with an `EvalError`.

## Streaming

The `stream` module evaluates many queries in one pass over a node store, so a consumer of an event stream can keep only the nodes the queries need. A `Query` is an optional context `Pattern`, excluding patterns, `let` bindings and expressions. A `QueryPlan` bundles queries: `QueryPlan::new` keeps the nodes a query needs, `QueryPlan::with_accumulators` folds aggregates such as `count` and `sum` while the document streams by and drops the nodes they came from. An `Evaluator` runs a plan over any `NodeStore` in document order and reports to a `QuerySink`. With the `roxmltree` feature, `RoxStore` and `evaluate_rox` run a plan on a full `roxmltree` document, which is the easy way to compare a plan against the reference evaluator.

```rust
# #[cfg(feature = "roxmltree")]
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use xsd_parser_xpath::stream::{
    evaluate_rox, NodeType, Outcome, Pattern, Query, QueryId, QueryPlan, QuerySink, RoxStore,
};
use xsd_parser_xpath::{AtomicValue, Expr, Program, RoxNode, StaticContext, XNode};

/// Collects `(query, expression, values)` of every result.
struct Collect(Vec<(usize, usize, Vec<AtomicValue>)>);

impl<'d, 'i: 'd> QuerySink<RoxStore<'d, 'i>> for Collect {
    type Tag = ();

    fn candidate(&mut self, _: QueryId, _: RoxNode<'d, 'i>, _: NodeType<'_, RoxStore<'d, 'i>>) {}

    fn result<'n, TNode>(
        &mut self,
        query: QueryId,
        expression: usize,
        _: &(),
        outcome: Outcome<'_, 'n, TNode>,
    ) where
        TNode: XNode<'n>,
    {
        if let Ok(sequence) = outcome.into_value() {
            self.0.push((query.0, expression, sequence.atomize()));
        }
    }
}

let ctx = StaticContext::new();
let invoice = Pattern::compile(&Expr::parse("//invoice")?, &ctx)?;
let count = Program::compile(&Expr::parse("count(line)")?, &ctx)?;
let plan = QueryPlan::with_accumulators(vec![
    Query::new().with_context(invoice).with_expression(count),
]);

let document = roxmltree::Document::parse(r#"<doc><invoice><line/><line/></invoice></doc>"#)?;
let mut store = RoxStore::new(&document);
let mut sink = Collect(Vec::new());
evaluate_rox(&plan, RoxNode::root(&document), &mut store, &mut sink, None);

assert_eq!(sink.0, [(0, 0, vec![AtomicValue::from(2)])]);
# Ok(())
# }
# #[cfg(not(feature = "roxmltree"))]
# fn main() {}
```

## Features

- `roxmltree` implements the node trait for `roxmltree` documents (`RoxNode`). The arena document of `xsd-parser` lives in the crate `xsd-parser-document`.

## Limits

- `xs:integer` is exact up to `Integer::MAX_DIGITS` (10,000) digits of `xsd-parser-types`: a result with more digits fails with `FOAR0002`, a cast of a longer text with `FOCA0003`. `xs:decimal` is its `Decimal`: at most 28 fraction digits and 28-29 significant digits in total. Results beyond the range fail with `FOAR0002`, casts and decimal literals with more digits fail with `FOCA0006` or are parse errors.
- Expressions are limited by `MAX_NESTING_DEPTH` (16 levels of nesting), compiled programs by `MAX_PROGRAM_DEPTH` (128 levels, a `for`, `let`, `some` or `every` binding counts as one), evaluation by `MAX_EVAL_DEPTH` (256 nested expressions at run time, the calls of user functions included, `FOER0000`; a chain of `let`s costs one level) and `to` ranges by `MAX_RANGE_ITEMS` (10 million items, `XPDY0130`). A predicate that the accumulators run as a program of its own has a budget of its own, so a program close to `MAX_EVAL_DEPTH` can fail in the reference and the projection and pass in the accumulators. All are fixed constants that report an oversized expression as an error instead of overflowing the stack or filling the memory. They are no protection against hostile expressions, which can still take very long to plan: review expressions from untrusted sources before you use them. Operator and path chains and the `when` branches of a function are evaluated in loops, so only real nesting costs stack, not the length of a chain.
- Nodes of several trees can share one sequence (for example code lists from `document()`). They are ordered by the `Ord` of the node type, which never interleaves two trees. Host functions such as `document()` own the trees they return nodes from.
- `namespace-uri()` returns `xs:string`, not `xs:anyURI`.
- `xs:QName` is built from a string literal only (`xs:QName('p:x')`, `'p:x' cast as xs:QName`): the prefix is resolved when the expression is compiled, and anything else (a computed string, a node, a sequence) is a compile error. `xs:NOTATION`, `xs:anyAtomicType`, `xs:anySimpleType` and the list types are no cast targets and no constructors. The casts follow one table of the specification, a cast the table forbids fails with `XPTY0004`, a text that is no value of the target with `FORG0001`. A derived type is checked against its facets, and `xs:dateTimeStamp` needs a time zone. `xs:anyURI` compares and sorts as a string, binary values and names compare with `=` and `!=` only. Derived types are instances of their bases and are accepted where a base is declared (`instance of`, sequence types, parameters and results of user functions), and the numbers promote to `xs:float` and `xs:double`, `xs:anyURI` to `xs:string`.
- Names in expressions are ASCII only.
- Dates, times and durations have constructors, casts, `castable as`, `instance of`, comparisons, `distinct-values`, `min`/`max` (not for the `xs:g*` types and `xs:duration`) and the operators of the specification: a date, time or duration plus or minus a year-month or day-time duration, the difference of two dates or times of one type, durations plus, minus, times and divided by a number, and the ratio of two durations of one type. `sum` and `avg` take durations of one of the two types. A result beyond the years or the length the types hold fails with `FODT0001` and `FODT0002`. The functions `dateTime`, the 21 component functions (`year-from-dateTime`, `hours-from-time`, `years-from-duration`, ...), `adjust-dateTime-to-timezone`, `adjust-date-to-timezone`, `adjust-time-to-timezone`, `current-dateTime`, `current-date`, `current-time` and `implicit-timezone` are available. The current time is read from the system clock when an expression first asks for it and is the same for every expression of the pass; `current_date_time` on `DynamicContext`, `Evaluator`, `QueryStream` and `RuleStream` sets it instead. A value without a time zone gets the implicit time zone of the pass, UTC by default; set it with `implicit_timezone` on `DynamicContext`, `Evaluator`, `QueryStream` or `RuleStream`, one setting for every rule of a pass. The `xs:g*` types and `xs:duration` compare with `=` and `!=` only, every other comparison fails with `XPTY0004`.
- A lookup that can involve a date, an `xs:float`, an `xs:anyURI`, an `xs:QName` or a binary value (`l[@d = $x]` with `$x` from such a source) is not indexed by the accumulators: it keeps its candidates and compares them with the rules of the type. A key whose type is not known to the planner counts as one of them. A derived type uses the index of its base.
- Streaming: an expression the plan cannot stream keeps the nodes it reads; that costs memory, never correctness. Shapes that keep nodes per matched item or are slow:
  - Positional predicates (`l[1]`, `l[last()]`) and keyed comparisons with `<` or `>` are not accumulated.
  - A simple map (`count(l ! v)`) is never accumulated: it stays in the program that reads the accumulator results and keeps the nodes both operands reach.
  - A predicate that compares with a value later in the document, for example `count(t[@c = /r/h/c])` at a line whose header comes after the lines: every match waits for the end of the document with the nodes its predicate reads.
  - Joins between items of the same document, for example `some $p in //l/id satisfies $p = p` or `every $i in //l[..] satisfies .. sum(for $c in //l[pid = $i/id] return ..)`: the values of every item are kept to the end of the document, and a loop over one document path inside a loop over another takes time quadratic in the number of items.
  - A rule whose context repeats per item and that evaluates an absolute path through the items' parent, for example a test on `/r/h/c` at every `/r/l`: it walks all kept items each time, so projection time is quadratic in the number of items. The accumulator plan does not keep the items and stays linear.
  - An accumulated path is accumulated only up to its first predicated step plus predicate-free steps after it; a predicate on a later step (`count(l[@t = 'a']/v[@n])`) keeps every candidate.
  - Keyed accumulators take one key: a predicate with several keys (`l[a = $x and b = $y]`), a `normalize-space(..)` key, or a key on a step after the predicated step keeps every candidate.
  - The leaf guard (`not(*)`, `empty(*)`, `count(*) = 0` as a predicate or `and` operand of the last step of a context pattern) is recognised in context patterns only, not in tests, lets or accumulated paths. It is not recognised under `or`, in a nested `not`, as `not(*[p])`, `not(node())` or `count(*) < 1`; those keep the subtree. A guarded leaf that another rule holds longer keeps its text until that hold ends.

## Example

```rust
use xsd_parser_xpath::{DynamicContext, Expr, Program, RoxNode, StaticContext};

let doc = roxmltree::Document::parse(r#"<invoice total="10.50"/>"#)?;
let expr = Expr::parse("xs:decimal(/invoice/@total) > 10")?;
let program = Program::compile(&expr, &StaticContext::new())?;
let result = program.evaluate(&DynamicContext::new(RoxNode::root(&doc)))?;
assert!(result.effective_boolean_value()?);
# Ok::<(), Box<dyn std::error::Error>>(())
```
