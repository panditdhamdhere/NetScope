import type { GraphEdge } from "../types/graph";

interface Props {
  edge: GraphEdge | null;
}

function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${(n / (1024 * 1024)).toFixed(1)} MB`;
}

export function ConnectionDetails({ edge }: Props) {
  if (!edge) {
    return (
      <div className="panel details-panel">
        <h3>Connection Details</h3>
        <p className="empty-state">Click an edge to inspect connection details</p>
      </div>
    );
  }

  const primary = edge.connections[0];

  return (
    <div className="panel details-panel">
      <h3>Connection Details</h3>
      {edge.suspicious && (
        <div className="threat-alert">
          <strong>⚠ Suspicious Connection</strong>
          <ul>
            {edge.threat_reasons.map((r) => (
              <li key={r}>{r}</li>
            ))}
          </ul>
        </div>
      )}
      <dl className="detail-grid">
        <dt>Process</dt>
        <dd>{primary?.process_name ?? "—"}</dd>
        <dt>PID</dt>
        <dd>{primary?.pid ?? "—"}</dd>
        <dt>Protocol</dt>
        <dd>{primary?.protocol ?? "—"}</dd>
        <dt>Local Address</dt>
        <dd>{primary?.local_address ?? "—"}</dd>
        <dt>Remote Address</dt>
        <dd>{primary?.remote_address ?? "—"}</dd>
        <dt>Port</dt>
        <dd>{primary?.port ?? "—"}</dd>
        <dt>Hostname</dt>
        <dd>{primary?.hostname ?? "—"}</dd>
        <dt>Bytes Sent</dt>
        <dd>{formatBytes(edge.connections.reduce((s, c) => s + c.bytes_sent, 0))}</dd>
        <dt>Bytes Received</dt>
        <dd>{formatBytes(edge.connections.reduce((s, c) => s + c.bytes_received, 0))}</dd>
        <dt>Connections</dt>
        <dd>{edge.connection_count}</dd>
      </dl>
      {edge.connections.length > 1 && (
        <details className="conn-list">
          <summary>{edge.connections.length} aggregated connections</summary>
          <ul>
            {edge.connections.map((c, i) => (
              <li key={`${c.local_address}-${i}`}>
                {c.local_address} → {c.remote_address} ({c.state})
              </li>
            ))}
          </ul>
        </details>
      )}
    </div>
  );
}
