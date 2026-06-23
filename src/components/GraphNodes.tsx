import { memo } from "react";
import type { NodeIcon, NodeType, ThreatLevel, GeoInfo } from "../types/graph";

const ICONS: Record<NodeIcon, string> = {
  browser: "🌐",
  ide: "💻",
  music: "🎵",
  chat: "💬",
  unknown: "⚙️",
};

const FLAGS: Record<string, string> = {
  US: "🇺🇸",
  GB: "🇬🇧",
  DE: "🇩🇪",
  JP: "🇯🇵",
  IN: "🇮🇳",
  FR: "🇫🇷",
};

interface Props {
  label: string;
  nodeType: NodeType;
  icon: NodeIcon;
  connectionCount: number;
  threatLevel?: ThreatLevel;
  geo?: GeoInfo;
  highlighted?: boolean;
}

function threatClass(level?: ThreatLevel): string {
  if (level === "high") return "node-threat-high";
  if (level === "medium") return "node-threat-medium";
  return "";
}

export const ProcessNode = memo(function ProcessNode({
  label,
  icon,
  connectionCount,
  threatLevel,
  highlighted,
}: Props) {
  return (
    <div className={`graph-node process-node ${threatClass(threatLevel)} ${highlighted ? "highlighted" : ""}`}>
      <span className="node-icon">{ICONS[icon]}</span>
      <div className="node-body">
        <strong>{label}</strong>
        <span className="node-meta">{connectionCount} connections</span>
      </div>
      {threatLevel && <span className="threat-badge">!</span>}
    </div>
  );
});

export const HostNode = memo(function HostNode({
  label,
  connectionCount,
  threatLevel,
  geo,
  highlighted,
}: Props) {
  const flag = geo ? FLAGS[geo.country_code] ?? "🌍" : null;
  return (
    <div className={`graph-node host-node ${threatClass(threatLevel)} ${highlighted ? "highlighted" : ""}`}>
      {flag && <span className="node-flag">{flag}</span>}
      <div className="node-body">
        <strong>{label}</strong>
        <span className="node-meta">
          {geo ? `${geo.city}, ${geo.country_code}` : `${connectionCount} connections`}
        </span>
      </div>
      {threatLevel && <span className="threat-badge">!</span>}
    </div>
  );
});

export function nodeIconForType(nodeType: NodeType): "process" | "host" {
  return nodeType === "PROCESS" ? "process" : "host";
}
