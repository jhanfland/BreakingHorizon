import { NextRequest, NextResponse } from "next/server";

const API_BASE = process.env.BACKEND_API_URL ?? "http://api:8000";

export async function POST(req: NextRequest) {
  const formData = await req.formData();
  const res = await fetch(`${API_BASE}/tuner/upload`, {
    method: "POST",
    body: formData,
  });
  const data = await res.json();
  return NextResponse.json(data, { status: res.status });
}
