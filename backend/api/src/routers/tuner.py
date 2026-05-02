import shutil
import uuid
from pathlib import Path

from fastapi import APIRouter, File, UploadFile

router = APIRouter()

UPLOAD_DIR = Path("/data/uploads")
UPLOAD_DIR.mkdir(parents=True, exist_ok=True)


@router.post("/upload")
async def upload_trade_log(file: UploadFile = File(...)):
    """Accept a CSV trade log and enqueue an RL training job."""
    job_id = str(uuid.uuid4())
    dest = UPLOAD_DIR / f"{job_id}.csv"
    with dest.open("wb") as f:
        shutil.copyfileobj(file.file, f)
    # TODO: enqueue job_id to rl_trainer via Redis pub/sub
    return {"job_id": job_id, "status": "queued"}


@router.get("/status/{job_id}")
async def get_tuner_status(job_id: str):
    # TODO: query Postgres for job status
    return {"job_id": job_id, "status": "unknown"}
