import { redirect } from "next/navigation";
import { DashboardShell } from "@/components/dashboard-shell";
import { EventTable } from "@/components/event-table";
import { StatusCard } from "@/components/status-card";
import { getSession } from "@/lib/auth";
import { fetchEvents } from "@/lib/events";

export default async function Dashboard() {
  const session = await getSession();
  if (!session) redirect("/login");
  const events = await fetchEvents(20);
  const highSeverity = events.filter((event) =>
    ["warning", "high", "critical"].includes(event.severity),
  ).length;
  return (
    <DashboardShell
      role={session.role}
      username={session.username}
      title="Operational overview"
      description="Real-time visibility across SENTINEL event sources."
    >
      <div className="status-grid">
        <StatusCard
          label="Recent events"
          value={events.length}
          detail="Normalized events in the latest window"
          tone="cyan"
        />
        <StatusCard
          label="Attention required"
          value={highSeverity}
          detail="Warning, high, and critical events"
          tone={highSeverity > 0 ? "amber" : "green"}
        />
        <StatusCard
          label="Event storage"
          value={process.env.DATABASE_URL ? "PostgreSQL" : "JSONL"}
          detail="Active collector event backend"
          tone="violet"
        />
        <StatusCard
          label="Access model"
          value="RBAC"
          detail="Admin and viewer authorization"
          tone="green"
        />
      </div>
      <EventTable events={events} />
    </DashboardShell>
  );
}
