import { useEffect, useMemo, useState } from "react";
import { api } from "../lib/api";
import type { PaletteCommand } from "../lib/api";

interface Props {
  onClose: () => void;
  onRun: (id: string) => void;
}

export function CommandPalette({ onClose, onRun }: Props) {
  const [query, setQuery] = useState("");
  const [commands, setCommands] = useState<PaletteCommand[]>([]);
  const [index, setIndex] = useState(0);

  useEffect(() => {
    let cancelled = false;
    api
      .listPaletteCommands(query)
      .then((list) => {
        if (cancelled) return;
        setCommands(list);
        setIndex(0);
      })
      .catch(() => {
        if (!cancelled) setCommands([]);
      });
    return () => {
      cancelled = true;
    };
  }, [query]);

  const hint = useMemo(
    () => (commands.length === 0 ? "Brak pasujących komend" : `${commands.length} komend`),
    [commands.length],
  );

  return (
    <div className="palette-backdrop" onClick={onClose}>
      <div className="palette" onClick={(e) => e.stopPropagation()}>
        <input
          className="palette-input"
          autoFocus
          placeholder="Wpisz nazwę komendy..."
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Escape") onClose();
            if (e.key === "ArrowDown") {
              e.preventDefault();
              setIndex((i) => Math.min(i + 1, commands.length - 1));
            }
            if (e.key === "ArrowUp") {
              e.preventDefault();
              setIndex((i) => Math.max(i - 1, 0));
            }
            if (e.key === "Enter" && commands[index]) {
              onRun(commands[index].id);
              onClose();
            }
          }}
        />
        <div className="palette-hint muted">{hint}</div>
        <div className="palette-list">
          {commands.map((c, i) => (
            <button
              key={c.id}
              className={`palette-item${i === index ? " active" : ""}`}
              onMouseEnter={() => setIndex(i)}
              onClick={() => {
                onRun(c.id);
                onClose();
              }}
            >
              <span>{c.label}</span>
              {c.hint && <span className="muted">{c.hint}</span>}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
