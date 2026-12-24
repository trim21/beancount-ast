from syrupy.assertion import SnapshotAssertion

import beancount_ast

MIXED_CONTENT = """\
; comment line
option "title" "Demo"

2020-01-01 open Assets:Cash USD
2020-01-02 balance Assets:Cash 100 USD
2020-01-03 * "Payee" "Narration"
    Assets:Cash  -10 USD
    Expenses:Food  10 USD

2020-01-03 * "Payee" "Narration"
  Assets:Cash  -10 USD
  Expenses:Food  10 USD

2020-01-04 price USD 1.23 EUR
2020-01-05 event "location" "NYC"
2020-01-06 note Assets:Cash "ATM withdrawal"
2020-01-07 custom "x" "y"

plugin "beancount.plugins.auto_accounts"
include "other.bean"

2020-12-31 close Assets:Cash
"""


def test_parse_string_mixed_directives_snapshot(snapshot: SnapshotAssertion):
    file = beancount_ast.parse_string(MIXED_CONTENT, filename="mixed.bean")
    directive_dumps = [
        (directive.__class__.__name__, directive.dump())
        for directive in file.directives
    ]
    assert directive_dumps == snapshot


def test_dump_reconstructs_source():
    file = beancount_ast.parse_string(MIXED_CONTENT, filename="mixed.bean")
    directives = file.directives

    for directive in directives:
        expected = file.content[directive.span.start : directive.span.end]
        assert directive.dump() == expected

    transaction = next(
        d for d in directives if isinstance(d, beancount_ast.Transaction)
    )
    for posting in transaction.postings:
        expected = file.content[posting.span.start : posting.span.end]
        assert posting.dump() == expected

        if posting.amount is not None:
            amount_span = posting.amount.raw.span
            expected_amount = file.content[amount_span.start : amount_span.end]
            assert posting.amount.dump() == expected_amount

        if posting.cost_spec is not None:
            spec_span = posting.cost_spec.raw.span
            expected_spec = file.content[spec_span.start : spec_span.end]
            assert posting.cost_spec.dump() == expected_spec

    custom = next(d for d in directives if isinstance(d, beancount_ast.Custom))
    for value in custom.values:
        raw_span = value.raw.span
        expected_value = file.content[raw_span.start : raw_span.end]
        assert value.dump() == expected_value


def test_indent():
    content = """\
; comment line
2020-01-03 * "Payee" "Narration"
    Assets:Cash  -10 USD
    Expenses:Food        10 USD
""".strip()

    file = beancount_ast.parse_string(content, filename="mixed.bean")
    assert "\n".join([r.dump() for r in file.directives]).strip() == content


def test_indent2():
    content = """\
; comment line
2020-01-03 * "Payee" "Narration"
  Assets:Cash             -10 USD
  Expenses:Food  10 USD
""".strip()

    file = beancount_ast.parse_string(content, filename="mixed.bean")
    assert "\n".join([r.dump() for r in file.directives]).strip() == content


def test_repr_does_not_recurse_through_file_directives_cycle():
    file = beancount_ast.parse_string(
        "2020-01-01 open Assets:Cash USD\n", filename="repr.bean"
    )

    file_repr = repr(file)
    assert "File" in file_repr
    assert "directives: <directives" in file_repr

    directive_repr = repr(file.directives[0])
    assert "File" in directive_repr
    assert "directives: <directives" in directive_repr


def test_enum_and_union_types():
    file = beancount_ast.parse_string("""\
2020-01-01 open Assets:Cash USD
  string: "bar"
  boolean: true
  date: 2020-01-02
  unquoted: raw-value
  number: 1 + 2
2020-01-02 price USD 1.5 EUR
pushtag #a
poptag #a
2020-01-03 * "Payee" "Narration"
    Assets:Cash  1 + 2 USD @@ 20 USD
2020-01-04 custom "x" "y" 1 "z"
""")
    open_directive, price, push_tag, pop_tag, transaction, custom = file.directives

    assert isinstance(open_directive, beancount_ast.Directive)
    key_values = [kv.value.content for kv in open_directive.key_values]
    assert [type(value) for value in key_values] == [
        beancount_ast.KeyValueString,
        beancount_ast.KeyValueBool,
        beancount_ast.KeyValueDate,
        beancount_ast.KeyValueUnquotedString,
        beancount_ast.KeyValueNumber,
    ]
    assert all(isinstance(value, beancount_ast.KeyValueValue) for value in key_values)
    assert [value.content for value in key_values[:4]] == [
        '"bar"',
        True,
        "2020-01-02",
        "raw-value",
    ]
    number_value = key_values[4]
    assert number_value.raw == "1 + 2"
    assert isinstance(number_value.content, beancount_ast.NumberExpr)
    assert number_value.content.dump() == "1 + 2"
    raw_value = beancount_ast.KeyValueRaw("raw")
    assert isinstance(raw_value, beancount_ast.KeyValueValue)
    assert raw_value.content == "raw"

    assert isinstance(price, beancount_ast.Price)
    assert isinstance(push_tag, beancount_ast.PushTag)
    assert isinstance(pop_tag, beancount_ast.PopTag)
    assert push_tag.tag.content == "a"
    assert pop_tag.tag.content == "a"

    posting = transaction.postings[0]
    number = posting.amount.number
    assert isinstance(number, beancount_ast.NumberBinary)
    assert isinstance(number, beancount_ast.NumberExpr)
    assert isinstance(number.left, beancount_ast.NumberLiteral)
    assert isinstance(number.right, beancount_ast.NumberLiteral)
    assert number.left.literal.content == "1"
    assert number.right.literal.content == "2"
    assert number.op.content is beancount_ast.BinaryOp.Add
    assert number.dump() == "1 + 2"
    assert posting.price_operator.content is beancount_ast.PriceOperator.Total

    assert [value.kind for value in custom.values] == [
        beancount_ast.CustomValueKind.String,
        beancount_ast.CustomValueKind.Number,
        beancount_ast.CustomValueKind.String,
    ]


def test_number_missing_and_per_unit_price():
    file = beancount_ast.parse_string(
        '2020-01-01 * "Payee" "Narration"\n    Assets:Cash  10 USD @ EUR\n'
    )
    posting = file.directives[0].postings[0]
    assert posting.price_operator.content is beancount_ast.PriceOperator.PerUnit
    number = posting.price_annotation.number
    assert isinstance(number, beancount_ast.NumberMissing)
    assert isinstance(number, beancount_ast.NumberExpr)
