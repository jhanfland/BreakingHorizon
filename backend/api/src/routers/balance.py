from fastapi import APIRouter

router = APIRouter()

# In-memory fake balance ledger. Replace with Postgres persistence.
_fake_balance: float = 10_000.0


@router.get("/fake")
async def get_fake_balance():
    return {"balance": _fake_balance}


@router.patch("/fake")
async def update_fake_balance(body: dict):
    global _fake_balance
    _fake_balance = float(body["balance"])
    return {"balance": _fake_balance}
