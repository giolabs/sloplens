from dataclasses import dataclass

from fastapi import HTTPException


@dataclass(frozen=True)
class LineItem:
    price_cents: int
    qty: int


def subtotal(items: list[LineItem]) -> int:
    return sum(i.price_cents * i.qty for i in items)


def require_positive(amount: int) -> int:
    # The payment gateway rejects zero-amount charges with an opaque 500.
    if amount <= 0:
        raise HTTPException(status_code=422, detail="amount must be positive")
    return amount
