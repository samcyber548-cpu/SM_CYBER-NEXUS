import { cookies } from "next/headers";
import { redirect } from "next/navigation";
import { signSession, verifyCredentials } from "@/lib/auth";

async function login(formData: FormData) {
  "use server";
  const username = String(formData.get("username") || "");
  const password = String(formData.get("password") || "");
  const role = verifyCredentials(username, password);
  if (!role) {
    redirect("/login?error=invalid");
  }
  const cookieStore = await cookies();
  cookieStore.set("sentinel_session", signSession({ username, role }), {
    httpOnly: true,
    secure: process.env.NODE_ENV === "production",
    sameSite: "strict",
    path: "/",
    maxAge: 60 * 60 * 8,
  });
  redirect("/dashboard");
}

export default async function LoginPage({
  searchParams,
}: {
  searchParams: Promise<{ error?: string }>;
}) {
  const params = await searchParams;
  const invalidCredentials = params.error === "invalid";
  return (
    <main className="login-page">
      <section className="login-brand">
        <div className="brand-mark large">SC</div>
        <div>
          <div className="eyebrow">Security operations</div>
          <h1>SM_CYBER SENTINEL</h1>
          <p>
            Central monitoring, security events, and operational visibility
            for your VPS and application ecosystem.
          </p>
        </div>
        <div className="login-proof">
          <span className="status-dot" />
          Protected dashboard access
        </div>
      </section>
      <section className="login-panel">
        <div className="login-card">
          <div className="eyebrow">Authorized access</div>
          <h2>Welcome back</h2>
          <p>Sign in to continue to the SENTINEL operations dashboard.</p>
          {invalidCredentials ? (
            <div className="login-error">
              Username or password is invalid.
            </div>
          ) : null}
          <form action={login}>
            <label>
              Username
              <input
                name="username"
                placeholder="Enter your username"
                autoComplete="username"
                required
              />
            </label>
            <label>
              Password
              <input
                name="password"
                type="password"
                placeholder="Enter your password"
                autoComplete="current-password"
                required
              />
            </label>
            <button type="submit">Sign in to dashboard</button>
          </form>
          <div className="login-security">
            Signed session · Strict cookie · Role-based access
          </div>
        </div>
      </section>
    </main>
  );
}
