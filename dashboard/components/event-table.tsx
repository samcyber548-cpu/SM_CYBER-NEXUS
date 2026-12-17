import type { SentinelEvent } from "@/lib/events";

export function EventTable({ events }: { events: SentinelEvent[] }) {
  return (
    <div className="table-panel">
      <div className="panel-heading">
        <div>
          <h2>Latest events</h2>
          <p>Normalized activity from collector sources</p>
        </div>
        <span className="live-badge">
          <span className="live-dot" />
          Live
        </span>
      </div>
      <div className="table-scroll">
        <table>
          <thead>
            <tr>
              <th>Time</th>
              <th>Severity</th>
              <th>Source</th>
              <th>Category</th>
              <th>Action</th>
              <th>Result</th>
            </tr>
          </thead>
          <tbody>
            {events.length === 0 ? (
              <tr>
                <td colSpan={6} className="empty-state">
                  No events have been recorded yet.
                </td>
              </tr>
            ) : (
              events.map((event) => (
                <tr key={event.event_id}>
                  <td>{new Date(event.timestamp).toLocaleString()}</td>
                  <td>
                    <span className={`severity severity-${event.severity}`}>
                      {event.severity}
                    </span>
                  </td>
                  <td>{event.source}</td>
                  <td>{event.category}</td>
                  <td>{event.action}</td>
                  <td>{event.result}</td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
