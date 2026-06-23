import { useCallback, useRef, useState } from "react";
import { toPng } from "html-to-image";
import { useNetScopeGraph } from "./hooks/useNetScopeGraph";
import { SearchBar } from "./components/SearchBar";
import { NetworkGraph } from "./components/NetworkGraph";
import { TopTalkers } from "./components/TopTalkers";
import { ConnectionDetails } from "./components/ConnectionDetails";
import { TimelineReplay } from "./components/TimelineReplay";
import type { GraphEdge } from "./types/graph";
import "./App.css";

function App() {
  const {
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
  } = useNetScopeGraph();

  const [searchQuery, setSearchQuery] = useState("");
  const [selectedEdge, setSelectedEdge] = useState<GraphEdge | null>(null);
  const flowRef = useRef<HTMLDivElement>(null);

  const handleExportJson = useCallback(async () => {
    const json = await exportJson();
    const blob = new Blob([json], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `netscope-export-${Date.now()}.json`;
    a.click();
    URL.revokeObjectURL(url);
  }, [exportJson]);

  const handleExportPng = useCallback(async () => {
    if (!flowRef.current) return;
    const dataUrl = await toPng(flowRef.current, { backgroundColor: "#0d1117" });
    const a = document.createElement("a");
    a.href = dataUrl;
    a.download = `netscope-graph-${Date.now()}.png`;
    a.click();
  }, []);

  const handleSaveSnapshot = useCallback(async () => {
    await refreshSnapshots();
  }, [refreshSnapshots]);

  return (
    <div className="app">
      <header className="app-header">
        <div className="brand">
          <span className="brand-icon">◉</span>
          <div>
            <h1>NetScope</h1>
            <p>Real-time network connection visualizer</p>
          </div>
        </div>
        <div className="header-stats">
          <span>{graph.stats.total_connections} connections</span>
          <span>{graph.stats.total_processes} processes</span>
          <span>{graph.stats.total_remote_hosts} hosts</span>
          {graph.stats.threats.length > 0 && (
            <span className="threat-count">⚠ {graph.stats.threats.length} alerts</span>
          )}
        </div>
        <div className="header-actions">
          <button type="button" onClick={handleExportJson}>
            Export JSON
          </button>
          <button type="button" onClick={handleExportPng}>
            Export PNG
          </button>
          <button type="button" onClick={handleSaveSnapshot}>
            Save Snapshot
          </button>
        </div>
      </header>

      <SearchBar
        value={searchQuery}
        onChange={setSearchQuery}
        connected={connected}
        backendMissing={backendMissing}
      />

      {backendMissing && (
        <div className="backend-banner">
          Backend not running. Start the desktop app with{" "}
          <code>npm run tauri dev</code> — opening <code>localhost:1420</code> in a
          browser alone will not discover network connections.
        </div>
      )}

      <div className="graph-area">
        <NetworkGraph
          graph={graph}
          searchQuery={searchQuery}
          selectedEdgeId={selectedEdge?.id ?? null}
          onSelectEdge={setSelectedEdge}
          flowRef={flowRef}
        />
      </div>

      <footer className="bottom-panel">
        <TopTalkers talkers={graph.stats.top_talkers} />
        <ConnectionDetails edge={selectedEdge} />
      </footer>

      <TimelineReplay
        snapshotCount={snapshots.length}
        replayIndex={replayIndex}
        onStart={startReplay}
        onStop={stopReplay}
        onStep={stepReplay}
      />
    </div>
  );
}

export default App;
