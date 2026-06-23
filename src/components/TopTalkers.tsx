import type { TopTalker } from "../types/graph";

interface Props {
  talkers: TopTalker[];
}

export function TopTalkers({ talkers }: Props) {
  const max = talkers[0]?.connection_count ?? 1;

  return (
    <div className="panel top-talkers">
      <h3>Top Talkers</h3>
      {talkers.length === 0 ? (
        <p className="empty-state">No active connections</p>
      ) : (
        <ul className="talker-list">
          {talkers.map((t) => (
            <li key={t.process_name}>
              <div className="talker-row">
                <span className="talker-name">{t.process_name}</span>
                <span className="talker-count">{t.connection_count}</span>
              </div>
              <div className="talker-bar">
                <div
                  className="talker-bar-fill"
                  style={{ width: `${(t.connection_count / max) * 100}%` }}
                />
              </div>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
