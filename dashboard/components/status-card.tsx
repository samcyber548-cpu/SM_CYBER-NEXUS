type StatusCardProps = {
  label: string;
  value: string | number;
  detail: string;
  tone?: "cyan" | "green" | "amber" | "violet";
};

export function StatusCard({
  label,
  value,
  detail,
  tone = "cyan",
}: StatusCardProps) {
  return (
    <article className={`status-card status-${tone}`}>
      <div className="status-card-label">{label}</div>
      <div className="status-card-value">{value}</div>
      <div className="status-card-detail">{detail}</div>
    </article>
  );
}
