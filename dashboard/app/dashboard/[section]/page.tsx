import { redirect } from "next/navigation";
import { DashboardShell } from "@/components/dashboard-shell";
import { getSession } from "@/lib/auth";

const titles: Record<string, string> = {
  server: "Server Monitoring",
  "server-activity": "Server Activity",
  website: "Website Monitoring",
  visitors: "Visitor Analytics",
  security: "Security Center",
  "ip-intelligence": "IP Intelligence",
  api: "API Monitoring",
  ai: "AI Monitoring",
  chatbot: "Chatbot Monitoring",
  database: "Database Monitoring",
  cloudpanel: "CloudPanel Monitoring",
  events: "Event Explorer",
  incidents: "Incident Management",
  telegram: "Telegram Management",
  audit: "Audit Trail",
  backup: "Backup Center",
  users: "User Management",
  settings: "Settings",
};

export default async function Section({
  params,
}: {
  params: Promise<{ section: string }>;
}) {
  const session = await getSession();
  if (!session) redirect("/login");
  const { section } = await params;
  const title = titles[section];
  if (!title) redirect("/dashboard");
  const adminOnly = new Set(["telegram", "audit", "backup", "users", "settings"]);
  if (session.role !== "admin" && adminOnly.has(section)) {
    redirect("/dashboard");
  }
  return (
    <DashboardShell
      role={session.role}
      username={session.username}
      title={title}
      description="SENTINEL module workspace"
    >
      <div className="module-grid">
        <article className="module-card">
          <span className="module-kicker">Module ready</span>
          <h2>{title}</h2>
          <p>
            This workspace is connected to the normalized SENTINEL event
            schema. Add a component-specific collector or query to populate
            module data.
          </p>
          <div className="module-status">
            <span className="status-dot" />
            Event schema connected
          </div>
        </article>
      </div>
    </DashboardShell>
  );
}
