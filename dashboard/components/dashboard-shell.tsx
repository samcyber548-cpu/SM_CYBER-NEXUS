import type { ReactNode } from "react";
import { Sidebar } from "@/components/sidebar";
import type { Role } from "@/lib/auth";

type DashboardShellProps = {
  role: Role;
  username: string;
  title: string;
  description?: string;
  children: ReactNode;
};

export function DashboardShell({
  role,
  username,
  title,
  description,
  children,
}: DashboardShellProps) {
  return (
    <main className="dashboard-shell">
      <Sidebar role={role} />
      <section className="dashboard-main">
        <header className="topbar">
          <div>
            <div className="eyebrow">SM_CYBER SENTINEL</div>
            <h1>{title}</h1>
            {description ? <p>{description}</p> : null}
          </div>
          <div className="account-actions">
            <div className="account">
              <span className="account-avatar">
                {username.slice(0, 1).toUpperCase()}
              </span>
              <span>
                <strong>{username}</strong>
                <small>{role}</small>
              </span>
            </div>
            <form action="/api/logout" method="post">
              <button className="button-ghost" type="submit">
                Logout
              </button>
            </form>
          </div>
        </header>
        <div className="dashboard-content">{children}</div>
      </section>
    </main>
  );
}
