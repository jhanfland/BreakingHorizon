from fastapi import APIRouter

router = APIRouter()


@router.get("/")
async def list_strategies():
    # TODO: query Postgres for stored strategy configs
    return []


@router.post("/")
async def create_strategy(body: dict):
    # TODO: persist strategy config to Postgres
    return {"id": "stub", **body}


@router.post("/{strategy_id}/backtest")
async def run_backtest(strategy_id: str, body: dict):
    # TODO: trigger deterministic replay in rl_trainer and stream results
    return {"strategy_id": strategy_id, "status": "queued"}
