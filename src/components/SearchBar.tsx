interface Props {
  value: string;
  onChange: (value: string) => void;
  connected: boolean;
  backendMissing?: boolean;
}

export function SearchBar({ value, onChange, connected, backendMissing }: Props) {
  const statusLabel = backendMissing
    ? "Backend offline"
    : connected
      ? "Live"
      : "Connecting...";

  return (
    <div className="search-bar">
      <div className="search-input-wrap">
        <span className="search-icon">🔍</span>
        <input
          type="search"
          placeholder="Search processes, hosts, IPs..."
          value={value}
          onChange={(e) => onChange(e.target.value)}
          aria-label="Search graph"
        />
      </div>
      <div
        className="status-pill"
        data-connected={connected && !backendMissing}
        data-warning={backendMissing}
      >
        <span className="status-dot" />
        {statusLabel}
      </div>
    </div>
  );
}
