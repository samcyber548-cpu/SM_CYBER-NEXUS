import { NextResponse } from "next/server";
import { getSession } from "@/lib/auth";
import { fetchEvents } from "@/lib/events";

export async function GET() {
  const session = await getSession();
  if (!session) {
    return NextResponse.json({ error: "unauthorized" }, { status: 401 });
  }
  return NextResponse.json(await fetchEvents(100));
}
