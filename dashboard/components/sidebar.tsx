"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import type { Role } from "@/lib/auth";

const sections = [
  ["overview", "Overview"],
  ["server", "Server Monitoring"],
  ["server-activity", "Server Activity"],
  ["website", "Website Monitoring"],
  ["visitors", "Visitor Analytics"],
  ["security", "Security Center"],
  ["ip-intelligence", "IP Intelligence"],
  ["api", "API Monitoring"],
  ["ai", "AI Monitoring"],
  ["chatbot", "Chatbot Monitoring"],
  ["database", "Database Monitoring"],
  ["cloudpanel", "CloudPanel Monitoring"],
  ["events", "Event Explorer"],
  ["incidents", "Incident Management"],
  ["telegram", "Telegram Management"],
  ["audit", "Audit Trail"],
  ["backup", "Backup Center"],
  ["users", "User Management"],
  ["settings", "Settings"],
] as const;

export function Sidebar({ role }: { role: Role }) {
  const pathname = usePathname();
  const adminOnly = new Set(["telegram", "audit", "backup", "users", "settings"]);
  return (
    <aside className="sidebar">
      <div className="brand">
        <span className="brand-mark">SC</span>
        <span>
          <strong>SMCYBER</strong>
          <small>AI CONTROL CENTER</small>
        </span>
      </div>
      <div className="sidebar-label">Operations</div>
      <nav className="nav">
        {sections.map(([section, label]) => {
          if (role !== "admin" && adminOnly.has(section)) return null;
          const href = section === "overview" ? "/dashboard" : `/dashboard/${section}`;
          const active =
            section === "overview"
              ? pathname === "/dashboard"
              : pathname === href;
          return (
            <Link
              key={section}
              href={href}
              className={active ? "nav-active" : undefined}
            >
              <span className="nav-icon">{label.slice(0, 2).toUpperCase()}</span>
              <span>{label}</span>
            </Link>
          );
        })}
      </nav>
      <div className="sidebar-footer">
        <span className="status-dot" />
        Collector operational
      </div>
    </aside>
  );
}
