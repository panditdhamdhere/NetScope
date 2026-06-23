interface Props {
  snapshotCount: number;
  replayIndex: number | null;
  onStart: () => void;
  onStop: () => void;
  onStep: (index: number) => void;
}

export function TimelineReplay({
  snapshotCount,
  replayIndex,
  onStart,
  onStop,
  onStep,
}: Props) {
  const isReplaying = replayIndex !== null;

  return (
    <div className="timeline-controls">
      <button type="button" onClick={onStart} disabled={snapshotCount === 0 || isReplaying}>
        ▶ Replay
      </button>
      <button type="button" onClick={onStop} disabled={!isReplaying}>
        ⏹ Stop
      </button>
      {isReplaying && (
        <input
          type="range"
          min={0}
          max={Math.max(0, snapshotCount - 1)}
          value={replayIndex ?? 0}
          onChange={(e) => onStep(Number(e.target.value))}
          aria-label="Timeline scrubber"
        />
      )}
      <span className="timeline-label">
        {snapshotCount} snapshots
        {isReplaying && ` · frame ${(replayIndex ?? 0) + 1}/${snapshotCount}`}
      </span>
    </div>
  );
}
