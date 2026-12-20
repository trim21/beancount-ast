from enum import StrEnum


class BinaryOp(StrEnum):
    Add = "Add"
    Sub = "Sub"
    Mul = "Mul"
    Div = "Div"


class PriceOperator(StrEnum):
    PerUnit = "PerUnit"
    Total = "Total"


class CustomValueKind(StrEnum):
    String = "String"
    Date = "Date"
    Bool = "Bool"
    Amount = "Amount"
    Number = "Number"
    Account = "Account"
