import asyncio
import json

from fastapi import APIRouter, Request, WebSocket, WebSocketDisconnect

router = APIRouter()


@router.websocket("/live")
async def live_odds(websocket: WebSocket, request: Request):
    """Stream normalised live odds from the `odds:live` Redis stream."""
    await websocket.accept()
    r = request.app.state.redis
    last_id = "$"
    try:
        while True:
            entries = await r.xread({"odds:live": last_id}, block=200, count=20)
            for _stream, messages in entries or []:
                for msg_id, fields in messages:
                    await websocket.send_text(fields[b"data"].decode())
                    last_id = msg_id
    except WebSocketDisconnect:
        pass
