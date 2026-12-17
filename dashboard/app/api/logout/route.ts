import { cookies } from "next/headers";
import { NextResponse } from "next/server";

export async function POST(request: Request) {
  const cookieStore = await cookies();
  cookieStore.delete("sentinel_session");
  const url = new URL("/login", request.url);
  return NextResponse.redirect(url, { status: 303 });
}
