import abc

from beancount_ast._ast import (
    File,
    KeyValueBool,
    KeyValueDate,
    KeyValueNumber,
    KeyValueRaw,
    KeyValueString,
    KeyValueUnquotedString,
    NumberBinary,
    NumberLiteral,
    NumberMissing,
    Span,
)


class KeyValueValue(abc.ABC):
    pass


class NumberExpr(abc.ABC):
    @property
    def span(self) -> Span: ...
    @property
    def file(self) -> File: ...
    def dump(self) -> str: ...


KeyValueValue.register(KeyValueBool)
KeyValueValue.register(KeyValueDate)
KeyValueValue.register(KeyValueNumber)
KeyValueValue.register(KeyValueRaw)
KeyValueValue.register(KeyValueString)
KeyValueValue.register(KeyValueUnquotedString)

NumberExpr.register(NumberBinary)
NumberExpr.register(NumberLiteral)
NumberExpr.register(NumberMissing)
