import json
import shutil
import uuid
from pathlib import Path

from fastapi import APIRouter, File, Request, UploadFile

router = APIRouter()

UPLOAD_DIR = Path("/data/uploads")
UPLOAD_DIR.mkdir(parents=True, exist_ok=True)

REDIS_JOB_KEY = "rl:jobs"
REDIS_STATUS_KEY = "rl:job_status"


@router.post("/upload")
async def upload_trade_log(request: Request, file: UploadFile = File(...)):
    """Accept a CSV trade log and enqueue an RL training job."""
    job_id = str(uuid.uuid4())
    dest = UPLOAD_DIR / f"{job_id}.csv"
    with dest.open("wb") as f:
        shutil.copyfileobj(file.file, f)

    job_payload = json.dumps({"job_id": job_id, "csv_path": str(dest)})
    await request.app.state.redis.rpush(REDIS_JOB_KEY, job_payload)
    await request.app.state.redis.hset(REDIS_STATUS_KEY, job_id, "queued")

    return {"job_id": job_id, "status": "queued"}


@router.get("/status/{job_id}")
async def get_tuner_status(job_id: str, request: Request):
    """Return the current status of a training job."""
    status = await request.app.state.redis.hget(REDIS_STATUS_KEY, job_id)
    if status is None:
        return {"job_id": job_id, "status": "not_found"}
    return {"job_id": job_id, "status": status.decode()}
