"""
Inference service entry point.

Subscribes to the `odds:live` Redis stream, runs each normalised
OddsEvent through the active sparse neural network, and publishes
InferencePredictions to the `predictions:live` stream.

Target latency: < 50ms per inference call.
"""

import asyncio
import json
import os

import redis.asyncio as aioredis

from model import SparseInferenceModel


async def main() -> None:
    redis_url = os.environ["REDIS_URL"]
    checkpoint_dir = os.environ.get("MODEL_CHECKPOINT_DIR", "/checkpoints")

    r = await aioredis.from_url(redis_url)
    model = SparseInferenceModel.load(checkpoint_dir)

    last_id = "$"
    while True:
        # Block on new entries in the odds:live stream for up to 100ms
        entries = await r.xread({"odds:live": last_id}, block=100, count=50)
        for _stream, messages in entries or []:
            for msg_id, fields in messages:
                event = json.loads(fields[b"data"])
                prediction = model.predict(event)
                await r.xadd(
                    "predictions:live",
                    {"data": json.dumps(prediction), "source_id": msg_id},
                )
                last_id = msg_id


if __name__ == "__main__":
    asyncio.run(main())
