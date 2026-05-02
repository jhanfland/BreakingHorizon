import { NextRequest, NextResponse } from "next/server";

const API_BASE = process.env.BACKEND_API_URL ?? "http://api:8000";

export async function GET() {
  const res = await fetch(`${API_BASE}/strategies`);
  const data = await res.json();
  return NextResponse.json(data);
}

export async function POST(req: NextRequest) {
  const body = await req.json();
  const res = await fetch(`${API_BASE}/strategies`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  const data = await res.json();
  return NextResponse.json(data, { status: res.status });
}
