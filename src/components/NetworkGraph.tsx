import { useCallback, useEffect, useMemo, useRef } from "react";
import {
  ReactFlow,
  Background,
  Controls,
  MiniMap,
  useNodesState,
  useEdgesState,
  MarkerType,
  type Node,
  type Edge,
  type NodeTypes,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import {
  forceSimulation,
  forceLink,
  forceManyBody,
  forceCenter,
  forceCollide,
  type SimulationNodeDatum,
  type SimulationLinkDatum,
} from "d3-force";
import type { GraphPayload, GraphEdge, GraphNode as BaseGraphNode } from "../types/graph";
import { ProcessNode, HostNode } from "./GraphNodes";

type GraphNodeData = BaseGraphNode & { highlighted?: boolean } & Record<string, unknown>;

interface FlowNode extends SimulationNodeDatum {
  id: string;
  data: GraphNodeData;
}

interface Props {
  graph: GraphPayload;
  searchQuery: string;
  selectedEdgeId: string | null;
  onSelectEdge: (edge: GraphEdge | null) => void;
  flowRef: React.RefObject<HTMLDivElement | null>;
}

const nodeTypes: NodeTypes = {
  process: ({ data }) => (
    <ProcessNode
      label={data.label}
      nodeType={data.node_type}
      icon={data.icon}
      connectionCount={data.connection_count}
      threatLevel={data.threat_level}
      highlighted={data.highlighted}
    />
  ),
  host: ({ data }) => (
    <HostNode
      label={data.label}
      nodeType={data.node_type}
      icon={data.icon}
      connectionCount={data.connection_count}
      threatLevel={data.threat_level}
      geo={data.geo}
      highlighted={data.highlighted}
    />
  ),
};

function buildFlowElements(
  graph: GraphPayload,
  searchQuery: string,
  selectedEdgeId: string | null
): { nodes: Node[]; edges: Edge[] } {
  const q = searchQuery.toLowerCase();
  const matchedIds = new Set<string>();

  if (q) {
    for (const node of graph.nodes) {
      if (node.label.toLowerCase().includes(q)) matchedIds.add(node.id);
    }
    for (const edge of graph.edges) {
      if (edge.suspicious || edge.connections.some((c) => c.hostname.toLowerCase().includes(q))) {
        matchedIds.add(edge.source);
        matchedIds.add(edge.target);
      }
    }
  }

  const simNodes: FlowNode[] = graph.nodes.map((n) => ({
    id: n.id,
    data: {
      ...n,
      highlighted: q ? matchedIds.has(n.id) : false,
    },
    x: Math.random() * 800,
    y: Math.random() * 600,
  }));

  const simLinks: SimulationLinkDatum<FlowNode>[] = graph.edges.map((e) => ({
    source: e.source,
    target: e.target,
  }));

  const simulation = forceSimulation(simNodes)
    .force(
      "link",
      forceLink<FlowNode, SimulationLinkDatum<FlowNode>>(simLinks)
        .id((d) => d.id)
        .distance(180)
    )
    .force("charge", forceManyBody().strength(-400))
    .force("center", forceCenter(500, 350))
    .force("collide", forceCollide(60))
    .stop();

  for (let i = 0; i < 120; i += 1) simulation.tick();

  const nodes: Node[] = simNodes.map((n) => ({
    id: n.id,
    type: n.data.node_type === "PROCESS" ? "process" : "host",
    position: { x: n.x ?? 0, y: n.y ?? 0 },
    data: n.data,
  }));

  const edges: Edge[] = graph.edges.map((e) => ({
    id: e.id,
    source: e.source,
    target: e.target,
    label: e.label,
    animated: e.animated,
    style: {
      stroke: e.suspicious ? "#f85149" : e.id === selectedEdgeId ? "#58a6ff" : "#484f58",
      strokeWidth: e.id === selectedEdgeId ? 3 : 2,
    },
    markerEnd: { type: MarkerType.ArrowClosed, color: e.suspicious ? "#f85149" : "#484f58" },
    className: e.suspicious ? "edge-suspicious" : undefined,
  }));

  return { nodes, edges };
}

export function NetworkGraph({ graph, searchQuery, selectedEdgeId, onSelectEdge, flowRef }: Props) {
  const [nodes, setNodes, onNodesChange] = useNodesState<Node>([]);
  const [edges, setEdges, onEdgesChange] = useEdgesState<Edge>([]);
  const graphRef = useRef(graph);

  graphRef.current = graph;

  const elements = useMemo(
    () => buildFlowElements(graph, searchQuery, selectedEdgeId),
    [graph, searchQuery, selectedEdgeId]
  );

  useEffect(() => {
    setNodes(elements.nodes);
    setEdges(elements.edges);
  }, [elements, setNodes, setEdges]);

  const onEdgeClick = useCallback(
    (_: React.MouseEvent, edge: Edge) => {
      const found = graphRef.current.edges.find((e) => e.id === edge.id) ?? null;
      onSelectEdge(found);
    },
    [onSelectEdge]
  );

  return (
    <div className="graph-container" ref={flowRef}>
      <ReactFlow
        nodes={nodes}
        edges={edges}
        onNodesChange={onNodesChange}
        onEdgesChange={onEdgesChange}
        onEdgeClick={onEdgeClick}
        onPaneClick={() => onSelectEdge(null)}
        nodeTypes={nodeTypes}
        fitView
        minZoom={0.2}
        maxZoom={2}
        proOptions={{ hideAttribution: true }}
      >
        <Background color="#21262d" gap={20} />
        <Controls />
        <MiniMap
          nodeColor={(n) => (n.type === "process" ? "#238636" : "#1f6feb")}
          maskColor="rgba(13, 17, 23, 0.8)"
        />
      </ReactFlow>
    </div>
  );
}
