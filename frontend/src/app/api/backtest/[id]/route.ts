import { NextRequest, NextResponse } from "next/server";

const API_BASE = process.env.BACKEND_API_URL ?? "http://api:8000";

interface RouteParams {
  params: { id: string };
}

export async function POST(req: NextRequest, { params }: RouteParams) {
  const body = await req.json();
  const res = await fetch(`${API_BASE}/strategies/${params.id}/backtest`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  const data = await res.json();
  return NextResponse.json(data, { status: res.status });
}
