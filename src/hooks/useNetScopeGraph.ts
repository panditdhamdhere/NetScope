import { useCallback, useEffect, useRef, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { GraphPayload, GraphSnapshot } from "../types/graph";
import { EMPTY_GRAPH } from "../types/graph";

const WS_URL = "ws://127.0.0.1:9876/ws";
const POLL_INTERVAL_MS = 2000;

export function useNetScopeGraph() {
  const [graph, setGraph] = useState<GraphPayload>(EMPTY_GRAPH);
  const [connected, setConnected] = useState(false);
  const [backendMissing, setBackendMissing] = useState(false);
  const [snapshots, setSnapshots] = useState<GraphSnapshot[]>([]);
  const [replayIndex, setReplayIndex] = useState<number | null>(null);
  const wsRef = useRef<WebSocket | null>(null);
  const reconnectRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const replayIndexRef = useRef(replayIndex);

  replayIndexRef.current = replayIndex;

  const applyGraph = useCallback((payload: GraphPayload) => {
    if (replayIndexRef.current === null) {
      setGraph(payload);
    }
    setConnected(true);
    setBackendMissing(false);
  }, []);

  const fetchLatest = useCallback(async () => {
    try {
      const latest = await invoke<GraphPayload | null>("get_latest_graph");
      if (latest) {
        applyGraph(latest);
      } else {
        setConnected(true);
        setBackendMissing(false);
      }
      return true;
    } catch {
      return false;
    }
  }, [applyGraph]);

  const connectWebSocket = useCallback(() => {
    if (wsRef.current?.readyState === WebSocket.OPEN) return;

    const ws = new WebSocket(WS_URL);
    wsRef.current = ws;

    ws.onopen = () => {
      setConnected(true);
      setBackendMissing(false);
    };

    ws.onclose = () => {
      setConnected(false);
      reconnectRef.current = setTimeout(connectWebSocket, 2000);
    };

    ws.onerror = () => ws.close();

    ws.onmessage = (event) => {
      try {
        applyGraph(JSON.parse(event.data) as GraphPayload);
      } catch {
        // ignore malformed messages
      }
    };
  }, [applyGraph]);

  useEffect(() => {
    let disposed = false;
    let pollTimer: ReturnType<typeof setInterval> | undefined;
    let unlistenGraph: (() => void) | undefined;

    const setup = async () => {
      if (isTauri()) {
        unlistenGraph = await listen<GraphPayload>("graph-update", (event) => {
          if (!disposed) applyGraph(event.payload);
        });

        const ok = await fetchLatest();
        if (!ok && !disposed) {
          setBackendMissing(true);
        }

        pollTimer = setInterval(() => {
          void fetchLatest();
        }, POLL_INTERVAL_MS);

        // WebSocket remains available for external tooling.
        connectWebSocket();
        return;
      }

      // Browser-only dev: backend is not running unless started separately.
      connectWebSocket();
      const timeout = setTimeout(() => {
        if (!disposed && !wsRef.current) {
          setBackendMissing(true);
        }
      }, 3000);

      return () => clearTimeout(timeout);
    };

    void setup();

    return () => {
      disposed = true;
      if (pollTimer) clearInterval(pollTimer);
      if (reconnectRef.current) clearTimeout(reconnectRef.current);
      unlistenGraph?.();
      wsRef.current?.close();
    };
  }, [applyGraph, connectWebSocket, fetchLatest]);

  useEffect(() => {
    if (!connected && !isTauri()) {
      setBackendMissing(true);
    }
  }, [connected]);

  const refreshSnapshots = useCallback(async () => {
    const data = await invoke<GraphSnapshot[]>("get_snapshots");
    setSnapshots(data);
    return data;
  }, []);

  const exportJson = useCallback(async () => {
    return invoke<string>("export_graph_json");
  }, []);

  const startReplay = useCallback(async () => {
    const data = await refreshSnapshots();
    if (data.length > 0) {
      setReplayIndex(0);
      setGraph(data[0].payload);
    }
  }, [refreshSnapshots]);

  const stopReplay = useCallback(() => {
    setReplayIndex(null);
  }, []);

  const stepReplay = useCallback(
    (index: number) => {
      if (index >= 0 && index < snapshots.length) {
        setReplayIndex(index);
        setGraph(snapshots[index].payload);
      }
    },
    [snapshots]
  );

  return {
    graph,
    connected,
    backendMissing,
    snapshots,
    replayIndex,
    exportJson,
    refreshSnapshots,
    startReplay,
    stopReplay,
    stepReplay,
  };
}
