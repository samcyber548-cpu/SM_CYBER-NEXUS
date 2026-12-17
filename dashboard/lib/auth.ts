import { createHmac, timingSafeEqual } from "crypto";
import { cookies } from "next/headers";

export type Role = "admin" | "viewer";

export type Session = {
  username: string;
  role: Role;
};

export function verifyCredentials(username: string, password: string): Role | null {
  if (
    username === process.env.DASHBOARD_ADMIN_USER &&
    password === process.env.DASHBOARD_ADMIN_PASSWORD
  ) {
    return "admin";
  }
  if (
    username === process.env.DASHBOARD_VIEWER_USER &&
    password === process.env.DASHBOARD_VIEWER_PASSWORD
  ) {
    return "viewer";
  }
  return null;
}

export function signSession(session: Session): string {
  const secret = process.env.DASHBOARD_SESSION_SECRET;
  if (!secret) {
    throw new Error("DASHBOARD_SESSION_SECRET is required");
  }
  const payload = Buffer.from(JSON.stringify(session)).toString("base64url");
  const signature = createHmac("sha256", secret).update(payload).digest("base64url");
  return `${payload}.${signature}`;
}

export function verifySession(token?: string): Session | null {
  if (!token) return null;
  const secret = process.env.DASHBOARD_SESSION_SECRET;
  if (!secret) return null;
  const [payload, signature] = token.split(".");
  if (!payload || !signature) return null;
  const expected = createHmac("sha256", secret).update(payload).digest("base64url");
  const signatureBuffer = Buffer.from(signature);
  const expectedBuffer = Buffer.from(expected);
  if (
    signatureBuffer.length !== expectedBuffer.length ||
    !timingSafeEqual(signatureBuffer, expectedBuffer)
  ) {
    return null;
  }
  try {
    const session = JSON.parse(Buffer.from(payload, "base64url").toString("utf8"));
    if (
      typeof session.username === "string" &&
      (session.role === "admin" || session.role === "viewer")
    ) {
      return session as Session;
    }
  } catch {
    return null;
  }
  return null;
}

export async function getSession(): Promise<Session | null> {
  const cookieStore = await cookies();
  return verifySession(cookieStore.get("sentinel_session")?.value);
}
