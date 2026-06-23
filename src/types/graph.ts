export interface GeoInfo {
  country: string;
  country_code: string;
  region: string;
  city: string;
}

export type NodeIcon = "browser" | "ide" | "music" | "chat" | "unknown";
export type NodeType = "PROCESS" | "REMOTE_HOST";
export type ThreatLevel = "low" | "medium" | "high";
export type Protocol = "TCP" | "UDP";

export interface GraphNode {
  id: string;
  label: string;
  node_type: NodeType;
  icon: NodeIcon;
  connection_count: number;
  threat_level?: ThreatLevel;
  geo?: GeoInfo;
}

export interface ConnectionDetail {
  process_name: string;
  pid: number;
  protocol: Protocol;
  local_address: string;
  remote_address: string;
  port: number;
  hostname: string;
  bytes_sent: number;
  bytes_received: number;
  state: string;
}

export interface GraphEdge {
  id: string;
  source: string;
  target: string;
  label: string;
  connection_count: number;
  connections: ConnectionDetail[];
  suspicious: boolean;
  threat_reasons: string[];
  animated: boolean;
}

export interface TopTalker {
  process_name: string;
  connection_count: number;
}

export interface ThreatWarning {
  id: string;
  level: ThreatLevel;
  message: string;
  process_name?: string;
  remote_host?: string;
}

export interface GraphStats {
  total_connections: number;
  total_processes: number;
  total_remote_hosts: number;
  top_talkers: TopTalker[];
  threats: ThreatWarning[];
  timestamp: string;
}

export interface GraphPayload {
  nodes: GraphNode[];
  edges: GraphEdge[];
  stats: GraphStats;
}

export interface GraphSnapshot {
  id: string;
  timestamp: string;
  payload: GraphPayload;
}

export const EMPTY_GRAPH: GraphPayload = {
  nodes: [],
  edges: [],
  stats: {
    total_connections: 0,
    total_processes: 0,
    total_remote_hosts: 0,
    top_talkers: [],
    threats: [],
    timestamp: new Date().toISOString(),
  },
};
